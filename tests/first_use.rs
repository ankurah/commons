//! First use of each component on a node that holds no definition. The derive checks a mint's
//! ids, field names and optionality as the struct compiles; a property's backend and value type
//! are compared only when the component is first used, where a mismatch refuses the component.
//! So each component is used once here, and what the node then holds is compared with what the
//! struct declares.
#![cfg(all(
    feature = "authority",
    feature = "cognition",
    feature = "git",
    feature = "graph",
    feature = "health",
    feature = "identity",
    feature = "messaging",
    feature = "records",
    feature = "requests",
    feature = "scopes",
    feature = "text",
    feature = "work"
))]

use std::{path::Path, sync::Arc};

use ankurah::{policy::DEFAULT_CONTEXT, Component, ComponentId, Context, Node, PermissiveAgent};
use ankurah_commons::{
    authority::Grant,
    cognition::{Claim, Decision, Expectation, Intention, Intuition, Perspective},
    git::{CheckoutState, FileAnchor, Repository, WorkLocation},
    graph::{DynEdge, EdgeKind},
    health::{ActivityInterval, Distance, HeartRate, HeartRateSummary, PhysicalActivity, Workout},
    identity::{IdentityBinding, KeyOwnership, Principal},
    messaging::{Mention, Message},
    records::{
        Acceptance, AcceptanceCriteria, Assignment, Attribution, Checked, Closed, Created, Deferred, Description, Edited, Expiry,
        FractionalPosition, Labels, Note, Ownership, Priority, Reason, Title, Via,
    },
    requests::{AuthToken, NotUnderstood, Refusal, Request, Response},
    scopes::{Scope, ScopeMember},
    text::{Fragment, Quotation},
    work::{Submission, Task},
};
use ankurah_storage_sled::SledStorageEngine;

type TestNode = Node<SledStorageEngine, PermissiveAgent>;

/// Uses `C` for the first time on `node`, and fails unless the node then holds the definitions
/// `C` declares, under the ids its mint states.
async fn first_use<C: Component>(node: &TestNode, context: &Context) {
    let descriptor = C::descriptor();
    let label = descriptor.label;
    let model = descriptor.explicit_id.unwrap_or_else(|| panic!("{label} takes no id from a mint"));
    assert!(node.catalog.model_by_id(&model).unwrap().is_none(), "{label} is held before its first use");

    let resolved = context.resolve_model_id::<C>().await.unwrap_or_else(|refused| panic!("{label} is refused: {refused}"));
    assert_eq!(resolved, ComponentId::EntityId(model), "{label}");
    let held = node.catalog.model_by_id(&model).unwrap().unwrap_or_else(|| panic!("{label}: its definition is not installed"));
    assert_eq!((held.label.as_str(), held.name.as_str()), (label, descriptor.name));
    for declared in descriptor.properties {
        let name = declared.name;
        let (id, property) = node
            .catalog
            .property_by_name(&model, name)
            .unwrap()
            .unwrap_or_else(|| panic!("{label}.{name}: its definition is not installed"));
        assert_eq!(Some(id), declared.explicit_id, "{label}.{name}");
        assert_eq!((property.backend.as_str(), property.value_type.as_str()), (declared.backend, declared.value_type), "{label}.{name}");
        let (_, link) =
            node.catalog.membership(&model, &id).unwrap().unwrap_or_else(|| panic!("{label}.{name}: the model is not given it"));
        assert_eq!(link.optional, declared.optional, "{label}.{name}");
    }
}

/// How many `.evpack` files stand under `directory`.
fn mints(directory: &Path) -> usize {
    let entries = std::fs::read_dir(directory).unwrap_or_else(|error| panic!("{}: {error}", directory.display()));
    let count = |path: &Path| match path.is_dir() {
        true => mints(path),
        false => usize::from(path.extension().is_some_and(|extension| extension == "evpack")),
    };
    entries.map(|entry| count(&entry.unwrap().path())).sum()
}

#[tokio::test]
async fn first_use_installs_each_components_definitions_as_its_struct_declares_them() {
    let node = Node::new_durable(Arc::new(SledStorageEngine::new_test().unwrap()), PermissiveAgent::new());
    let context = node.context_async(DEFAULT_CONTEXT).await.unwrap();
    let mut used = 0;
    macro_rules! first_uses {
        ($($component:ty),+ $(,)?) => {
            $(
                first_use::<$component>(&node, &context).await;
                used += 1;
            )+
        };
    }
    // One line for each namespace, and for each group within `records`.
    first_uses![Grant];
    first_uses![Claim, Decision, Expectation, Intention, Intuition, Perspective];
    first_uses![CheckoutState, FileAnchor, Repository, WorkLocation];
    first_uses![DynEdge, EdgeKind];
    first_uses![ActivityInterval, Distance, HeartRate, HeartRateSummary, PhysicalActivity, Workout];
    first_uses![IdentityBinding, KeyOwnership, Principal];
    first_uses![Mention, Message];
    first_uses![Labels, Note];
    first_uses![Acceptance, Checked, Closed, Created, Deferred, Edited, Expiry];
    first_uses![FractionalPosition, Priority];
    first_uses![Attribution, Via];
    first_uses![AcceptanceCriteria, Reason];
    first_uses![Assignment, Ownership];
    first_uses![Description, Title];
    first_uses![AuthToken, NotUnderstood, Refusal, Request, Response];
    first_uses![Scope, ScopeMember];
    first_uses![Fragment, Quotation];
    first_uses![Submission, Task];

    // A component added without being used above shows here.
    let components = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/component");
    assert_eq!(used, mints(&components));
    assert_eq!(node.catalog.model_labels().len(), used);
}
