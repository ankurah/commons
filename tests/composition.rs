#![cfg(all(feature = "identity", feature = "authority", feature = "records", feature = "scopes", feature = "graph"))]

use std::sync::Arc;

use ankurah::{policy::DEFAULT_CONTEXT, BaseComponent, Context, EntityId, Node, PermissiveAgent};
use ankurah_commons::{
    authority::Grant,
    graph::{DynEdge, EDGE_KINDS},
    identity::{KeyOwnership, Principal, PrincipalKind},
    property::{Identity, RefList, Timestamp},
    records::Expiry,
    scopes::{Scope, ScopeMember},
};
use ankurah_storage_sled::SledStorageEngine;

async fn context() -> Context {
    let node = Node::new_durable(Arc::new(SledStorageEngine::new_test().unwrap()), PermissiveAgent::new());
    node.wait_ready().await.unwrap();
    node.context_async(DEFAULT_CONTEXT).await.unwrap()
}

#[tokio::test]
async fn applications_and_grants_compose_with_keys_scopes_and_expiry() {
    let context = context().await;
    let transaction = context.begin();
    let scope = transaction.create(&Scope { title: "Workshop".into() }).await.unwrap().id();
    let owner = transaction
        .create(&Principal { kind: PrincipalKind::Human, handle: "owner".into(), display_name: "Workshop owner".into() })
        .await
        .unwrap()
        .id();
    let application = transaction
        .create(&Principal { kind: PrincipalKind::Application, handle: "scheduler".into(), display_name: "Scheduler".into() })
        .await
        .unwrap();
    let key = Identity::Ed25519([7; 32]);
    application.add_components(KeyOwnership { key }).await.unwrap();
    application.add_components(ScopeMember { scope: scope.into() }).await.unwrap();
    let application_id = application.id();
    let permission = Scope::descriptor().explicit_id.unwrap();
    let grant = transaction
        .create(&Grant {
            grantor: owner.into(),
            grantee: application_id.into(),
            parent: None,
            may_delegate: true,
            permissions: RefList(vec![permission]),
            targets: RefList(vec![scope]),
        })
        .await
        .unwrap();
    let expires = Timestamp::from_unix_millis(2_000_000_000_000);
    grant.add_components(Expiry { expires }).await.unwrap();
    transaction.commit().await.unwrap();

    let applications = context.fetch::<(Principal, KeyOwnership, ScopeMember)>("kind = 'application'").await.unwrap();
    assert_eq!(applications.len(), 1);
    let (application, ownership, membership) = &applications[0];
    assert_eq!(application.id(), application_id);
    assert_eq!(ownership.key().unwrap(), key);
    assert_eq!(membership.scope().unwrap().id().unwrap(), scope);
    let grants = context.fetch::<(Grant, Expiry)>("may_delegate = true").await.unwrap();
    assert_eq!(grants.len(), 1);
    assert_eq!(grants[0].0.grantee().unwrap().id().unwrap(), application_id);
    assert_eq!(grants[0].0.targets().unwrap(), RefList(vec![scope]));
    assert_eq!(grants[0].1.expires().unwrap(), expires);
}

#[tokio::test]
async fn a_scope_can_belong_to_two_other_scopes_through_edges() {
    let context = context().await;
    let kind = EDGE_KINDS.iter().find(|kind| kind.name == "subscope_of").unwrap().id.parse::<EntityId>().unwrap();
    let transaction = context.begin();
    let child = transaction.create(&Scope { title: "Shared lab".into() }).await.unwrap().id();
    let first = transaction.create(&Scope { title: "Research".into() }).await.unwrap().id();
    let second = transaction.create(&Scope { title: "Campus".into() }).await.unwrap().id();
    for parent in [first, second] {
        transaction.create(&DynEdge { from: child, to: parent, kind: kind.into() }).await.unwrap();
    }
    transaction.commit().await.unwrap();
    let edges = context.fetch::<DynEdge>(format!("\"from\" = '{}'", child)).await.unwrap();
    let mut parents = edges.iter().map(|edge| edge.to().unwrap()).collect::<Vec<_>>();
    parents.sort();
    let mut expected = vec![first, second];
    expected.sort();
    assert_eq!(parents, expected);
    assert!(edges.iter().all(|edge| edge.kind().unwrap().id().unwrap() == kind));
}
