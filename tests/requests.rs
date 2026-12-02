#![cfg(feature = "requests")]

use ankurah::{Component, EntityId, Model};
use ankurah_commons::{
    envelope::{Envelope, EnvelopeComponent, Limits, ReadError},
    property::{RefList, Ulid},
    requests::{AuthToken, NotUnderstood, Refusal, Request, Response},
};

#[test]
fn requests_and_credentials_round_trip_with_minted_property_ids() {
    let request = Request { request_id: Ulid::from_bytes([7; 16]) };
    let token = AuthToken { format: EntityId::from_bytes([9; 32]), credential: b"secret credential".to_vec() };
    let sent = Envelope::new((request.clone(), token.clone())).unwrap();
    let received = Envelope::decode(sent.bytes().clone(), &Limits::default()).unwrap();
    assert_eq!(received.get::<(Request, AuthToken)>().unwrap(), (request, token.clone()));
    assert!(matches!(received.get::<Request>(), Err(ReadError::NotUnderstood { components }) if components == [AuthToken::id()]));
    let property = EntityId::from_base64(Request::descriptor().properties[0].explicit_id.unwrap()).unwrap();
    assert!(sent.body().windows(32).any(|bytes| bytes == property.to_bytes()));
}

#[test]
fn a_response_can_explain_refusal_and_unknown_components() {
    let response = Response { request_id: Ulid::from_bytes([3; 16]) };
    let refusal = Refusal { code: "not_understood".into(), message: "Unknown operation".into() };
    let unknown = NotUnderstood { components: RefList(vec![EntityId::from_bytes([8; 32])]) };
    let sent = Envelope::new((response.clone(), refusal.clone(), unknown.clone())).unwrap();
    let received = Envelope::decode(sent.bytes().clone(), &Limits::default()).unwrap();
    assert_eq!(received.get::<(Response, Refusal, NotUnderstood)>().unwrap(), (response, refusal, unknown));
}

// The same definition declared in a different Rust field order must keep its wire identity.
#[derive(Component, EnvelopeComponent)]
#[component(mint = "../src/component/requests/auth_token.evpack")]
#[component(no_ffi)]
#[envelope(must_understand)]
pub struct ReorderedToken {
    #[active_type(LWW)]
    credential: Vec<u8>,
    #[active_type(LWW)]
    format: EntityId,
}

#[test]
fn rust_field_order_does_not_change_property_identity_or_bytes() {
    let format = EntityId::from_bytes([5; 32]);
    let credential = vec![1, 2, 3];
    let original = Envelope::new(AuthToken { format, credential: credential.clone() }).unwrap();
    let reordered = Envelope::new(ReorderedToken { credential, format }).unwrap();
    assert_eq!(original.bytes(), reordered.bytes());
    assert_eq!(reordered.get::<AuthToken>().unwrap().format, format);
}

#[test]
fn credential_contents_never_appear_in_typed_or_envelope_debug() {
    let token = AuthToken { format: EntityId::from_bytes([9; 32]), credential: b"secret credential".to_vec() };
    let other = AuthToken { credential: vec![241; token.credential.len()], ..token.clone() };
    let sent = Envelope::new(token.clone()).unwrap();
    let other_sent = Envelope::new(other.clone()).unwrap();
    let decoded = Envelope::decode(sent.bytes().clone(), &Limits::default()).unwrap();
    let other_decoded = Envelope::decode(other_sent.bytes().clone(), &Limits::default()).unwrap();

    // Changing only credential bytes must not affect Debug, regardless of whether a
    // formatter would render them as text, escaped bytes, hex, or decimal numbers.
    for (left, right) in
        [(&token as &dyn std::fmt::Debug, &other as &dyn std::fmt::Debug), (&sent, &other_sent), (&decoded, &other_decoded)]
    {
        assert_eq!(format!("{left:?}"), format!("{right:?}"));
        assert_eq!(format!("{left:#?}"), format!("{right:#?}"));
    }
}
