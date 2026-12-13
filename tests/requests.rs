#![cfg(feature = "requests")]

use ankurah::{BaseComponent, Component, EntityId};
use ankurah_commons::{
    envelope::{ComponentTuple, Error, Graph, Reader, SigningKey, Writer},
    property::{RefList, Ulid},
    requests::{AuthToken, NotUnderstood, Refusal, Request, Response},
};
use futures::io::Cursor;

fn signer() -> SigningKey {
    SigningKey::from_bytes(&[42; 32])
}

async fn encode<C: ComponentTuple>(components: C) -> Vec<u8> {
    let envelope = Writer::in_memory(&signer());
    envelope.insert_entry_point(None, components).await.unwrap();
    envelope.finish().await.unwrap()
}

async fn decode(bytes: Vec<u8>) -> Graph {
    let (graph, _) = Reader::new(Cursor::new(bytes)).read_all().await.unwrap();
    graph.require_final_signature(&signer().verifying_key().to_bytes()).unwrap();
    graph
}

#[tokio::test]
async fn requests_and_credentials_round_trip_with_minted_property_ids() {
    let request = Request { request_id: Ulid::from_bytes([7; 16]) };
    let token = AuthToken { format: EntityId::from_bytes([9; 32]), credential: b"secret credential".to_vec() };
    let sent = encode((request.clone(), token.clone())).await;
    let property = Request::declaration().properties[0].explicit_id.unwrap();
    assert!(sent.windows(32).any(|bytes| bytes == property.to_bytes()));
    let received = decode(sent).await;
    let entry = received.entry_point().unwrap();
    assert_eq!(entry.get::<(Request, AuthToken)>().unwrap(), (request, token));
    assert!(matches!(entry.get::<(Request,)>(), Err(Error::NotUnderstood(components))
        if components == [AuthToken::declaration().explicit_id.unwrap()]));
}

#[tokio::test]
async fn a_response_can_explain_refusal_and_unknown_components() {
    let response = Response { request_id: Ulid::from_bytes([3; 16]) };
    let refusal = Refusal { code: "not_understood".into(), message: "Unknown operation".into() };
    let unknown = NotUnderstood { components: RefList(vec![EntityId::from_bytes([8; 32])]) };
    let received = decode(encode((response.clone(), refusal.clone(), unknown.clone())).await).await;
    assert_eq!(received.entry_point().unwrap().get::<(Response, Refusal, NotUnderstood)>().unwrap(), (response, refusal, unknown));
}

// The same definition declared in a different Rust field order must keep its wire identity.
#[derive(Component)]
#[component(mint = "../src/component/requests/auth_token.evpack", no_ffi, must_understand)]
pub struct ReorderedToken {
    #[active_type(LWW)]
    credential: Vec<u8>,
    #[active_type(LWW)]
    format: EntityId,
}

#[tokio::test]
async fn rust_field_order_does_not_change_property_identity_or_bytes() {
    let format = EntityId::from_bytes([5; 32]);
    let credential = vec![1, 2, 3];
    let original = encode((AuthToken { format, credential: credential.clone() },)).await;
    let reordered = encode((ReorderedToken { credential, format },)).await;
    assert_eq!(original, reordered);
    assert_eq!(decode(reordered).await.entry_point().unwrap().get::<(AuthToken,)>().unwrap().0.format, format);
}

#[tokio::test]
async fn credential_contents_never_appear_in_typed_or_graph_debug() {
    let token = AuthToken { format: EntityId::from_bytes([9; 32]), credential: b"secret credential".to_vec() };
    let other = AuthToken { credential: vec![241; token.credential.len()], ..token.clone() };
    let decoded = decode(encode((token.clone(),)).await).await;
    let other_decoded = decode(encode((other.clone(),)).await).await;

    // Changing only credential bytes must not affect Debug, regardless of whether a
    // formatter would render them as text, escaped bytes, hex, or decimal numbers.
    for (left, right) in [
        (&token as &dyn std::fmt::Debug, &other as &dyn std::fmt::Debug),
        (&decoded, &other_decoded),
        (decoded.entry_point().unwrap(), other_decoded.entry_point().unwrap()),
    ] {
        assert_eq!(format!("{left:?}"), format!("{right:?}"));
        assert_eq!(format!("{left:#?}"), format!("{right:#?}"));
    }
}

#[cfg(feature = "scopes")]
#[tokio::test]
async fn shared_components_can_refer_to_anonymous_entities_and_gain_components() {
    use ankurah::Property;
    use ankurah_commons::scopes::{Scope, ScopeMember};

    let envelope = Writer::in_memory(&signer());
    let scope = envelope.insert(None, (Scope { title: "Workshop".into() },)).await.unwrap();
    let entry = envelope.insert_entry_point(None, (Request { request_id: Ulid::from_bytes([6; 16]) },)).await.unwrap();
    entry.add_components((ScopeMember { scope: (&scope).into() },)).await.unwrap();
    let graph = std::sync::Arc::new(decode(envelope.finish().await.unwrap()).await);
    let (membership,) = graph.entry_point().unwrap().get::<(ScopeMember,)>().unwrap();
    let view = graph.view::<ScopeMember>(graph.entry_point().unwrap()).unwrap();
    assert_eq!(view.materialize().unwrap().scope, membership.scope);
    assert!(view.scope().unwrap().id().is_err());
    assert_eq!(view.scope().unwrap().await.unwrap().title().unwrap(), "Workshop");
    assert!(membership.scope.id().is_err());
    assert!(membership.scope.into_value().is_err());
    assert_eq!(graph.resolve(&membership.scope).unwrap().get::<(Scope,)>().unwrap().0.title, "Workshop");
    assert!(matches!(entry.add_components((Request { request_id: Ulid::from_bytes([8; 16]) },)).await, Err(Error::Closed)));
}
