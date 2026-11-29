//! Seeding a node: the mints of the models an application uses, imported into a durable
//! node's store, so that those models bind to their minted definitions there rather than
//! minting their own.

use std::{error::Error, fmt, path::Path};

use ankurah::{
    error::MutationError,
    policy::PolicyAgent,
    proto::{Attested, Event},
    storage::StorageEngine,
    Node,
};

use crate::{
    akev::{self, ReadError},
    minted::Mint,
};

/// Why a node was not seeded. Each of the Commons' mints is read by its struct's own test,
/// so with those alone only the import can fail.
#[derive(Debug)]
pub enum SeedError {
    Unreadable(ReadError),
    Import(Box<MutationError>),
}

impl fmt::Display for SeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SeedError::Unreadable(source) => write!(f, "a mint does not read: {source}"),
            SeedError::Import(source) => write!(f, "the node did not import the mints: {source}"),
        }
    }
}

// Written out rather than derived, so that the source of a boxed error is the error, not its
// box, and a caller can downcast it.
impl Error for SeedError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            SeedError::Unreadable(source) => Some(source),
            SeedError::Import(source) => Some(source.as_ref()),
        }
    }
}

/// Imports `mints` into `node`: the definitions of the models they are the mints of, and
/// the records minted with them, such as the kinds of edge with `graph::EdgeKind`. Each of
/// those models then binds to its minted definitions, and registering it mints nothing.
///
/// An application passes the mint of every model it uses, `Principal::MINT` for
/// `Principal`. `node` must be durable, with its system root created or loaded. Seed it
/// before it first binds any of those models, which a fetch, a query, a get or a create does
/// as well as registration: a model declares its minted id, so binding it on a node that
/// does not hold its mint fails with `RegistrationError::ExplicitModelIdNotFound`. Importing
/// a mint the node already holds changes nothing, so a node can be seeded at every start,
/// and with more models than before.
pub async fn seed<SE, PA>(node: &Node<SE, PA>, mints: &[Mint]) -> Result<(), SeedError>
where
    SE: StorageEngine + Send + Sync + 'static,
    PA: PolicyAgent + Send + Sync + 'static,
{
    node.import_events(&events(mints)?).await.map_err(|error| SeedError::Import(Box::new(error)))
}

/// The events the mints hold, in the order given.
fn events(mints: &[Mint]) -> Result<Vec<Attested<Event>>, SeedError> {
    let files: Vec<(&Path, &str)> = mints.iter().map(|mint| (Path::new(mint.file), mint.text)).collect();
    let events = akev::read(&files).map_err(SeedError::Unreadable)?;
    Ok(events.into_iter().flatten().map(Attested::from).collect())
}

#[cfg(all(test, feature = "identity"))]
mod tests {
    use super::*;
    use crate::{
        identity::{IdentityBinding, KeyOwnership, Principal},
        minted::Minted,
    };
    use ankurah::{
        core::schema::{registration::RegistrationError, ModelStructDescriptor},
        policy::DEFAULT_CONTEXT,
        proto::EntityState,
        EntityId, Model, ModelId, PermissiveAgent, PropertyId,
    };
    use ankurah_storage_sled::SledStorageEngine;
    use ankurah_storage_sqlite::SqliteStorageEngine;
    use std::sync::Arc;

    /// A durable node with its system root, holding no mint.
    async fn unseeded<SE: StorageEngine + Send + Sync + 'static>(engine: SE) -> Node<SE, PermissiveAgent> {
        let node = Node::new_durable(Arc::new(engine), PermissiveAgent::new());
        node.system.create().await.unwrap();
        node
    }

    async fn seeded<SE: StorageEngine + Send + Sync + 'static>(engine: SE, mints: &[Mint]) -> Node<SE, PermissiveAgent> {
        let node = unseeded(engine).await;
        seed(&node, mints).await.unwrap();
        node.wait_ready().await.unwrap();
        node
    }

    /// That `descriptor`'s model resolves on `node` to the id its struct declares, and each
    /// of its properties to the id its field declares: registration binds a model through
    /// this local resolution before it would register anything, so registering it mints
    /// nothing and nothing binds by name.
    fn binds_as_declared<SE: StorageEngine + Send + Sync + 'static>(
        node: &Node<SE, PermissiveAgent>,
        descriptor: &'static ModelStructDescriptor,
    ) {
        let epoch = node.system.system_epoch().unwrap();
        let declared = |id: Option<&str>| EntityId::from_base64(id.expect("a minted model declares its ids")).unwrap();
        assert_eq!(
            descriptor.bind_local(&node.catalog, epoch).unwrap(),
            ModelId::EntityId(declared(descriptor.explicit_id)),
            "{}",
            descriptor.label
        );
        for property in descriptor.properties {
            let id = PropertyId::EntityId(declared(property.explicit_id));
            assert_eq!(property.resolved_id(epoch).unwrap(), id, "{}.{}", descriptor.label, property.field);
        }
    }

    async fn each_seeded_model_binds_as_declared<SE: StorageEngine + Send + Sync + 'static>(engine: SE) {
        let node = seeded(engine, &[IdentityBinding::MINT, KeyOwnership::MINT, Principal::MINT]).await;
        for descriptor in [IdentityBinding::descriptor(), KeyOwnership::descriptor(), Principal::descriptor()] {
            binds_as_declared(&node, descriptor);
        }
    }

    #[tokio::test]
    async fn seeding_a_fresh_node_binds_each_model_to_the_ids_it_declares() {
        each_seeded_model_binds_as_declared(SledStorageEngine::new_test().unwrap()).await;
        each_seeded_model_binds_as_declared(SqliteStorageEngine::open_in_memory().await.unwrap()).await;
    }

    /// Every event and state the store holds for each entity of `mints`, as stored.
    async fn stored<SE: StorageEngine + Send + Sync + 'static>(
        node: &Node<SE, PermissiveAgent>,
        mints: &[Mint],
    ) -> Vec<(Vec<Attested<Event>>, Attested<EntityState>)> {
        let mut stored = Vec::new();
        for event in events(mints).unwrap() {
            let id = event.payload.entity_id;
            stored.push((node.storage.dump_entity_events(id).await.unwrap(), node.storage.get_state(id).await.unwrap()));
        }
        stored
    }

    /// A node is seeded at every start, and a later build may use more models: the mints it
    /// holds stay as they were, and the new one's model binds.
    async fn seeding_again_with_more_changes_nothing_stored<SE: StorageEngine + Send + Sync + 'static>(engine: SE) {
        let first = [Principal::MINT];
        let node = seeded(engine, &first).await;
        let before = stored(&node, &first).await;
        seed(&node, &[Principal::MINT, KeyOwnership::MINT]).await.unwrap();
        assert_eq!(stored(&node, &first).await, before);
        binds_as_declared(&node, KeyOwnership::descriptor());
    }

    #[tokio::test]
    async fn seeding_a_seeded_node_again_with_more_models_changes_no_stored_event_or_state() {
        seeding_again_with_more_changes_nothing_stored(SledStorageEngine::new_test().unwrap()).await;
        seeding_again_with_more_changes_nothing_stored(SqliteStorageEngine::open_in_memory().await.unwrap()).await;
    }

    /// The kinds of edge are records minted with `EdgeKind`, so its mint brings them.
    #[cfg(feature = "graph")]
    #[tokio::test]
    async fn seeding_the_edge_kinds_model_brings_the_kinds_the_table_states() {
        use crate::graph::{EdgeKind, EdgeKindView, EDGE_KINDS};
        let node = seeded(SledStorageEngine::new_test().unwrap(), &[EdgeKind::MINT]).await;
        let context = node.context_async(DEFAULT_CONTEXT).await.unwrap();
        let kinds: Vec<EdgeKindView> = context.fetch("true").await.unwrap();
        let mut read: Vec<(String, String)> = kinds.iter().map(|kind| (kind.name().unwrap(), kind.description().unwrap())).collect();
        let mut table: Vec<(String, String)> =
            EDGE_KINDS.iter().map(|&(name, description)| (name.to_owned(), description.to_owned())).collect();
        read.sort();
        table.sort();
        assert_eq!(read, table);
    }

    /// An ephemeral node keeps no store to import into; the import's error is the seed's
    /// source.
    #[tokio::test]
    async fn seeding_an_ephemeral_node_fails_with_the_imports_error_as_its_source() {
        let node = Node::new(Arc::new(SledStorageEngine::new_test().unwrap()), PermissiveAgent::new());
        let error = seed(&node, &[Principal::MINT]).await.unwrap_err();
        let source = error.source().and_then(|source| source.downcast_ref::<MutationError>());
        assert!(matches!(source, Some(MutationError::NotDurable)), "{error}");
    }

    /// An application may pass a mint of its own, which nothing here has read.
    #[tokio::test]
    async fn a_mint_that_does_not_read_fails_naming_its_file() {
        let node = unseeded(SledStorageEngine::new_test().unwrap()).await;
        let broken = Mint { file: "broken.akev", text: "[not an id]" };
        match seed(&node, &[Principal::MINT, broken]).await.unwrap_err() {
            SeedError::Unreadable(error) => assert_eq!(error.path, Path::new("broken.akev")),
            other => panic!("{other}"),
        }
        assert_eq!(node.catalog.model_labels(), [], "nothing is imported when one mint does not read");
    }

    /// Each model declares its minted id, so on a node that was not seeded it fails to
    /// register, rather than minting definitions of its own.
    #[tokio::test]
    async fn without_the_seed_a_model_fails_to_register_with_a_typed_error() {
        let node = unseeded(SledStorageEngine::new_test().unwrap()).await;
        let context = node.context_async(DEFAULT_CONTEXT).await.unwrap();
        let declared = EntityId::from_base64(Principal::descriptor().explicit_id.unwrap()).unwrap();
        let error = context.resolve_model_id::<Principal>().await.unwrap_err();
        assert!(matches!(error, RegistrationError::ExplicitModelIdNotFound { model } if model == declared), "{error}");
        assert_eq!(node.catalog.model_labels(), []);
    }

    /// A declaration of a minted model's label that names no id, as a build that bound the
    /// model by its label declared it.
    #[derive(ankurah::Model, Debug, Clone)]
    #[model(label = "identity.principal")]
    #[model(no_ffi)]
    pub struct Unminted {
        #[active_type(LWW)]
        pub handle: String,
    }

    /// A store can hold a definition that a node minted for a model's label before it was
    /// seeded, as a build that bound the model by its label left it. The model, declaring its
    /// minted id, binds to its minted definition all the same.
    #[tokio::test]
    async fn a_model_binds_to_its_minted_definition_beside_another_of_its_label() {
        let node = unseeded(SledStorageEngine::new_test().unwrap()).await;
        let context = node.context_async(DEFAULT_CONTEXT).await.unwrap();
        let unminted = context.resolve_model_id::<Unminted>().await.unwrap();
        seed(&node, &[Principal::MINT]).await.unwrap();
        let declared = EntityId::from_base64(Principal::descriptor().explicit_id.unwrap()).unwrap();
        assert_ne!(unminted, ModelId::EntityId(declared));
        assert_eq!(context.resolve_model_id::<Principal>().await.unwrap(), ModelId::EntityId(declared));
    }
}
