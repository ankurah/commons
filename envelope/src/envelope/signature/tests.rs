//! Who signed an envelope: a signature counts for exactly the key that made it, over the body as
//! it came, by the strict rule of Ankurah's byte specification; any other signature counts as
//! absent, and every signature is kept and passed on.

use ed25519_dalek::{Signer, SigningKey};

use super::*;
use crate::test_components::{Deadline, Label};
use crate::{Envelope, Limits};

fn key(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}

fn identity(key: &SigningKey) -> Identity {
    Identity::Ed25519(key.verifying_key().to_bytes())
}

/// Signs `envelope` with `key`, as a signer that holds the key does: over the bytes it asks to be
/// signed.
fn sign(envelope: &mut Envelope, key: &SigningKey) {
    let signer = identity(key);
    let signature = Signature::Ed25519(key.sign(&envelope.signed_bytes(&signer)).to_bytes());
    envelope.add_signature(&signer, &signature).unwrap();
}

fn label() -> Label {
    Label { name: "Order 1001".into(), asked_by: None }
}

fn decoded(bytes: impl Into<Bytes>) -> Envelope {
    Envelope::decode(bytes.into(), &Limits::default()).unwrap()
}

// The identity in the byte specification's own layout: the Ed25519 variant's index, 0, as four
// bytes, least significant first, then the key's 32 bytes.
#[test]
fn the_signed_bytes_are_the_tag_then_the_identity_as_the_byte_specification_writes_it_then_the_body() {
    let signer = Identity::Ed25519([7; 32]);
    let expected = [
        hex::decode("13616e6b757261682e656e76656c6f70652e7631").unwrap(),
        hex::decode("00000000").unwrap(),
        vec![7; 32],
        b"the body".to_vec(),
    ]
    .concat();
    assert_eq!(signed_bytes(&signer, b"the body"), expected);
    assert_eq!(usize::from(ENVELOPE_TAG[0]), ENVELOPE_TAG.len() - 1, "the tag's first byte counts the rest");
}

#[test]
fn a_signature_counts_for_the_key_that_made_it_and_for_no_other() {
    let mut envelope = Envelope::new(label()).unwrap();
    assert!(!envelope.is_signed_by(&identity(&key(1))), "an unsigned envelope is signed by no one");
    sign(&mut envelope, &key(1));
    let received = decoded(envelope.bytes().clone());
    assert!(received.is_signed_by(&identity(&key(1))));
    assert!(!received.is_signed_by(&identity(&key(2))));
}

#[test]
fn a_signature_over_a_body_changed_in_transit_counts_as_absent() {
    let mut envelope = Envelope::new(label()).unwrap();
    sign(&mut envelope, &key(1));
    let mut bytes = envelope.bytes().to_vec();
    let at = bytes.windows(4).position(|window| window == b"1001").unwrap();
    bytes[at] = b'2';
    let tampered = decoded(bytes);
    assert_eq!(tampered.get::<Label>().unwrap().name, "Order 2001", "the tampered body is still a well-formed envelope");
    assert!(!tampered.is_signed_by(&identity(&key(1))));
}

// Another sender writes the body with a property ID byte string in its longest length head. Its signature covers
// that body, and the same components written in the shortest form are other bytes, which it does
// not cover.
#[test]
fn a_signature_is_checked_against_the_body_as_received_never_as_written_anew() {
    let mut body = vec![0x82, 0xf6, 0x81, 0x83, 0x58, 0x20];
    body.extend([0x11; 32]);
    body.extend([0xf4, 0xa1, 0x5b, 0, 0, 0, 0, 0, 0, 0, 32]);
    body.extend([0; 32]);
    body.extend([0x61, b'x']);
    let (bytes, _) = super::super::frame(&body, &[]);
    let mut received = decoded(bytes);
    assert_eq!(received.get::<Label>().unwrap().name, "x");
    sign(&mut received, &key(1));
    let passed_on = decoded(received.bytes().clone());
    assert_eq!(passed_on.body()[..], body[..]);
    assert!(passed_on.is_signed_by(&identity(&key(1))));

    let written_anew = Envelope::new(Label { name: "x".into(), asked_by: None }).unwrap();
    assert_ne!(written_anew.body(), passed_on.body());
    let (moved, _) = super::super::frame(written_anew.body(), passed_on.signatures());
    assert!(!decoded(moved).is_signed_by(&identity(&key(1))));
}

#[test]
fn a_signature_in_a_scheme_this_build_does_not_know_is_kept_passed_on_and_counts_as_absent() {
    let mut envelope = Envelope::new(label()).unwrap();
    sign(&mut envelope, &key(1));
    let known = envelope.signatures()[0].clone();
    // The same key and signature under scheme 7, which this build does not know.
    let unknown = EnvelopeSignature::new(7, known.key().clone(), known.signature().clone());
    let (bytes, _) = super::super::frame(envelope.body(), std::slice::from_ref(&unknown));

    let received = decoded(bytes.clone());
    assert_eq!(received.signatures(), std::slice::from_ref(&unknown));
    assert_eq!(received.bytes(), &bytes, "it travels on as it came");
    assert!(!received.is_signed_by(&identity(&key(1))), "only the scheme says how to read a key and a signature");

    let (both, _) = super::super::frame(envelope.body(), &[unknown, known]);
    assert!(decoded(both).is_signed_by(&identity(&key(1))), "the signature this build knows still counts");
}

#[test]
fn an_ed25519_signature_of_another_length_counts_as_absent_and_is_kept() {
    let envelope = Envelope::new(label()).unwrap();
    let signer = identity(&key(1));
    let short = EnvelopeSignature::new(ED25519, Bytes::copy_from_slice(&key(1).verifying_key().to_bytes()), Bytes::from(vec![0; 63]));
    let (bytes, _) = super::super::frame(envelope.body(), std::slice::from_ref(&short));
    let received = decoded(bytes);
    assert_eq!(received.signatures(), [short]);
    assert!(!received.is_signed_by(&signer));
}

#[test]
fn signatures_are_independent_so_adding_or_removing_one_disturbs_no_other() {
    let mut envelope = Envelope::new((label(), Deadline { until: 7 })).unwrap();
    sign(&mut envelope, &key(1));
    let body = envelope.body().clone();
    sign(&mut envelope, &key(2));
    assert_eq!(envelope.body(), &body);
    let received = decoded(envelope.bytes().clone());
    assert!(received.is_signed_by(&identity(&key(1))) && received.is_signed_by(&identity(&key(2))));

    let (without_the_first, _) = super::super::frame(received.body(), &received.signatures()[1..]);
    let received = decoded(without_the_first);
    assert!(!received.is_signed_by(&identity(&key(1))));
    assert!(received.is_signed_by(&identity(&key(2))));
}

#[test]
fn a_signer_is_found_past_a_signature_that_claims_its_key_and_fails() {
    let mut envelope = Envelope::new(label()).unwrap();
    sign(&mut envelope, &key(1));
    let signer = identity(&key(1));
    let good = envelope.signatures()[0].clone();
    let bad = EnvelopeSignature::by(&signer, &Signature::Ed25519(key(1).sign(b"something else").to_bytes()));
    let (bad_first, _) = super::super::frame(envelope.body(), &[bad.clone(), good]);
    assert!(decoded(bad_first).is_signed_by(&signer));
    let (bad_alone, _) = super::super::frame(envelope.body(), &[bad]);
    assert!(!decoded(bad_alone).is_signed_by(&signer));
}

// Checking a signer verifies the body once for each signature that claims it, so a receiver bounds
// how many an envelope carries, and decoding refuses more before it reads any of them.
#[test]
fn an_envelope_that_carries_more_signatures_than_the_receiver_takes_is_refused() {
    let mut envelope = Envelope::new(label()).unwrap();
    for seed in 1..=3 {
        sign(&mut envelope, &key(seed));
    }
    assert!(Envelope::decode(envelope.bytes().clone(), &Limits { max_signatures: 3, ..Limits::default() }).is_ok());
    let refused = Envelope::decode(envelope.bytes().clone(), &Limits { max_signatures: 2, ..Limits::default() }).unwrap_err();
    let (_, body_at) = super::super::frame(envelope.body(), &[]);
    assert_eq!(refused, crate::DecodeError::TooManySignatures { at: body_at + envelope.body().len(), count: 3, limit: 2 });
}

#[test]
fn a_signature_that_does_not_verify_is_not_added() {
    let mut envelope = Envelope::new(label()).unwrap();
    let signer = identity(&key(1));
    let over_something_else = Signature::Ed25519(key(1).sign(b"something else").to_bytes());
    assert_eq!(envelope.add_signature(&signer, &over_something_else), Err(crate::SignatureMismatch { signer }));
    let by_another = Signature::Ed25519(key(2).sign(&envelope.signed_bytes(&signer)).to_bytes());
    assert!(envelope.add_signature(&signer, &by_another).is_err());
    assert!(envelope.signatures().is_empty());
}

/// The Ed25519 vectors of Ankurah's byte specification, over the message `message`: one signature
/// the strict rule accepts, then one for each rule that refuses a signature on its own.
#[test]
fn verify_follows_the_rule_and_the_vectors_of_the_byte_specification() {
    let base_point = "5866666666666666666666666666666666666666666666666666666666666666";
    for (key, signature, verifies, case) in [
        (
            base_point,
            "5866666666666666666666666666666666666666666666666666666666666666f4a5bddca212b9849c7b53f96034edaf51addd8a2dc7cd06e20c117e5546b204",
            true,
            "R = B and S = 1 + k",
        ),
        (
            "0100000000000000000000000000000000000000000000000000000000000000",
            "58666666666666666666666666666666666666666666666666666666666666660100000000000000000000000000000000000000000000000000000000000000",
            false,
            "a key of small order",
        ),
        (
            base_point,
            "0100000000000000000000000000000000000000000000000000000000000000ce3838e9daae0d280fb00ea0aaeb78b58b6deadcfff78187974fedb20ac4d80f",
            false,
            "an R of small order",
        ),
        (
            base_point,
            "5866666666666666666666666666666666666666666666666666666666666666e179b339bd75cbdc72184b9c3f2eccc451addd8a2dc7cd06e20c117e5546b214",
            false,
            "an S not below the group order",
        ),
        (
            base_point,
            "98519eadf35b995233b51b5cd23e9cc5a28b639b5a4af0ec903cb960d81b78192827bea5c0e0ad7153f2599106042da3a250ea9c45bacdca959d700a7d53f30b",
            false,
            "a signature valid only under the cofactored equation",
        ),
    ] {
        let key = Identity::Ed25519(hex::decode(key).unwrap().try_into().unwrap());
        let signature = Signature::Ed25519(hex::decode(signature).unwrap().try_into().unwrap());
        assert_eq!(key.verify(b"message", &signature), verifies, "{case}");
    }
}

/// ed25519-dalek's `VerifyingKey::from_bytes` takes both keys below; this build refuses each before it verifies.
#[test]
fn a_key_of_small_order_or_not_in_its_points_own_encoding_is_refused() {
    // The identity point, under which the signature R = B, S = 1 holds the equation for any message.
    let mut identity_point = [0u8; 32];
    identity_point[0] = 1;
    assert!(ed25519_dalek::VerifyingKey::from_bytes(&identity_point).is_ok());
    assert!(strict_ed25519_key(&identity_point).is_none());

    // 3 + p, a second encoding of the point whose y is 3.
    let mut non_canonical = [0xff; 32];
    non_canonical[0] = 0xf0;
    non_canonical[31] = 0x7f;
    let accepted = ed25519_dalek::VerifyingKey::from_bytes(&non_canonical).unwrap();
    assert!(!accepted.is_weak());
    assert_ne!(accepted.to_edwards().compress().to_bytes(), non_canonical);
    assert!(strict_ed25519_key(&non_canonical).is_none());
}

/// ed25519-dalek's `legacy_compatibility` feature lets its own check pass an `S` of the group order
/// or more, so this build refuses one before calling the library.
#[test]
fn a_signature_whose_scalar_is_not_below_the_group_order_is_refused_by_this_builds_own_check() {
    let point = "5866666666666666666666666666666666666666666666666666666666666666";
    let with_scalar = |scalar: &str| -> [u8; 64] { hex::decode(format!("{point}{scalar}")).unwrap().try_into().unwrap() };
    for (scalar, below, case) in [
        ("e179b339bd75cbdc72184b9c3f2eccc451addd8a2dc7cd06e20c117e5546b214", false, "the vectors' S plus L"),
        ("edd3f55c1a631258d69cf7a2def9de1400000000000000000000000000000010", false, "L"),
        ("ecd3f55c1a631258d69cf7a2def9de1400000000000000000000000000000010", true, "L minus 1"),
        ("f4a5bddca212b9849c7b53f96034edaf51addd8a2dc7cd06e20c117e5546b204", true, "the vectors' accepted S"),
    ] {
        assert_eq!(ed25519_scalar_below_group_order(&with_scalar(scalar)), below, "{case}");
    }
}
