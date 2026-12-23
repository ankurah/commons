#![cfg(feature = "requests")]

use ankurah::{BaseComponent, Component, EntityId};
use ankurah_commons::{
    property::{RefList, Ulid},
    requests::{AuthToken, NotUnderstood, Refusal, Request, Response},
    stream::{ComponentTuple, Error, Graph, Reader, SigningKey, Writer},
};

fn signer() -> SigningKey {
    SigningKey::from_bytes(&[42; 32])
}

/// A ULID no two of whose bytes are equal, so that one read back in another order would differ.
fn ulid(first: u8) -> Ulid {
    Ulid::from_bytes(std::array::from_fn(|at| first + at as u8))
}

/// The bytes of a stream whose entry point holds `components`.
async fn encode<C: ComponentTuple>(components: C) -> Vec<u8> {
    let stream = Writer::in_memory(&signer());
    stream.insert_entry_point(components).await.unwrap();
    stream.finish().await.unwrap()
}

/// Reads the stream in `bytes`, which must end there and bear the sender's signature over all of it.
async fn decode(bytes: &[u8]) -> Graph {
    let (graph, rest) = Reader::new(bytes).read_all().await.unwrap();
    assert!(rest.is_empty());
    graph.require_final_signature(&signer().verifying_key().to_bytes()).unwrap();
    graph
}

#[tokio::test]
async fn a_request_with_a_credential_round_trips_and_is_not_read_without_it() {
    let request = Request { request_id: ulid(7) };
    let token = AuthToken { format: EntityId::from_bytes([9; 32]), credential: b"secret credential".to_vec() };
    let received = decode(&encode((request.clone(), token.clone())).await).await.entry_point().unwrap();
    assert_eq!(received.get::<(Request, AuthToken)>().unwrap(), (request, token));
    assert!(matches!(received.get::<Request>(), Err(Error::NotUnderstood(components))
        if components == [AuthToken::descriptor().explicit_id.unwrap()]));
}

#[tokio::test]
async fn a_response_can_explain_refusal_and_unknown_components() {
    let response = Response { request_id: ulid(3) };
    let refusal = Refusal { code: "not_understood".into(), message: "Unknown operation".into() };
    let unknown = NotUnderstood { components: RefList(vec![EntityId::from_bytes([8; 32])]) };
    let received = decode(&encode((response.clone(), refusal.clone(), unknown.clone())).await).await.entry_point().unwrap();
    assert_eq!(received.get::<(Response, Refusal, NotUnderstood)>().unwrap(), (response, refusal, unknown));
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
    assert_eq!(decode(&reordered).await.entry_point().unwrap().get::<AuthToken>().unwrap().format, format);
}

#[tokio::test]
async fn credential_contents_never_appear_in_typed_or_graph_debug() {
    let token = AuthToken { format: EntityId::from_bytes([9; 32]), credential: b"secret credential".to_vec() };
    let other = AuthToken { credential: vec![241; token.credential.len()], ..token.clone() };
    let decoded = decode(&encode((token.clone(),)).await).await;
    let other_decoded = decode(&encode((other.clone(),)).await).await;

    // Changing only credential bytes must not affect Debug, regardless of whether a
    // formatter would render them as text, escaped bytes, hex, or decimal numbers.
    for (left, right) in [
        (&token as &dyn std::fmt::Debug, &other as &dyn std::fmt::Debug),
        (&decoded, &other_decoded),
        (&decoded.entry_point().unwrap(), &other_decoded.entry_point().unwrap()),
    ] {
        assert_eq!(format!("{left:?}"), format!("{right:?}"));
        assert_eq!(format!("{left:#?}"), format!("{right:#?}"));
    }
}

#[cfg(feature = "records")]
#[tokio::test]
async fn a_request_can_carry_the_entity_one_of_its_components_refers_to() {
    use ankurah_commons::{
        identity::{Principal, PrincipalKind},
        property::Timestamp,
        records::Created,
    };

    let request = Request { request_id: ulid(6) };
    let scheduler = Principal { kind: PrincipalKind::Application, handle: "scheduler".into(), display_name: "Scheduler".into() };
    let stream = Writer::in_memory(&signer());
    let by = stream.insert(scheduler).await.unwrap().r();
    let created = Created { created: Timestamp::from_unix_millis(2_000_000_000_000), by };
    stream.insert_entry_point((request.clone(), created)).await.unwrap();
    let received = decode(&stream.finish().await.unwrap()).await.entry_point().unwrap();

    // The principal has no entity ID: only this stream holds it, and the reference is followed there.
    let by = received.cast::<Created>().unwrap().by().unwrap();
    assert!(by.id().is_err());
    let principal = by.await.unwrap();
    assert_eq!((principal.kind().unwrap(), principal.handle().unwrap()), (PrincipalKind::Application, "scheduler".to_owned()));
    assert_eq!(received.get::<Request>().unwrap(), request);
}
