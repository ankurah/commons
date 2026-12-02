//! Envelopes built, decoded, read and passed on: the bytes stay as they came, a reader takes what it
//! understands and refuses what it must understand and does not, and bytes of any other layout are
//! refused where they stand.

use ankurah_core::property::Json;
use serde_json::json;

use super::*;
use crate::test_components::{property, Deadline, Enclosed, Label, LabelWithColor, Refusal, Size};

/// The head of an item of major type `major`, in its shortest form, written here apart from the
/// envelope's own writer.
fn head(major: u8, argument: u64) -> Vec<u8> {
    let major = major << 5;
    match argument {
        0..=23 => vec![major | argument as u8],
        24..=0xff => vec![major | 24, argument as u8],
        0x100..=0xffff => [vec![major | 25], (argument as u16).to_be_bytes().to_vec()].concat(),
        0x1_0000..=0xffff_ffff => [vec![major | 26], (argument as u32).to_be_bytes().to_vec()].concat(),
        _ => [vec![major | 27], argument.to_be_bytes().to_vec()].concat(),
    }
}

/// The head of an item of major type `major`, in its longest form.
fn long(major: u8, argument: u64) -> Vec<u8> {
    [vec![major << 5 | 27], argument.to_be_bytes().to_vec()].concat()
}

fn id(bytes: [u8; 32]) -> Vec<u8> {
    [head(2, 32), bytes.to_vec()].concat()
}

fn key(byte: u8) -> Vec<u8> {
    id(property(byte).to_bytes())
}

fn long_key(byte: u8) -> Vec<u8> {
    [long(2, 32), property(byte).to_bytes().to_vec()].concat()
}

fn text(text: &str) -> Vec<u8> {
    [head(3, text.len() as u64), text.as_bytes().to_vec()].concat()
}

/// A component as a body holds it, its properties in the order given, each value already encoded.
fn component(component: [u8; 32], must_understand: bool, properties: &[(Vec<u8>, Vec<u8>)]) -> Vec<u8> {
    let mut out = [vec![0x83], id(component), vec![if must_understand { 0xf5 } else { 0xf4 }], head(5, properties.len() as u64)].concat();
    for (number, value) in properties {
        out.extend(number);
        out.extend(value);
    }
    out
}

fn body(entity: Option<[u8; 32]>, components: &[Vec<u8>]) -> Vec<u8> {
    [vec![0x82], entity.map_or(vec![0xf6], id), head(4, components.len() as u64), components.concat()].concat()
}

/// An envelope of `body`, with no signatures.
fn envelope(body: &[u8]) -> Vec<u8> {
    [vec![0x82], head(2, body.len() as u64), body.to_vec(), vec![0x80]].concat()
}

fn decoded(bytes: Vec<u8>) -> Result<Envelope, DecodeError> {
    Envelope::decode(Bytes::from(bytes), &Limits::default())
}

fn label() -> Label {
    Label { name: "Order 1001".into(), asked_by: Some("dock".into()) }
}

const UNKNOWN: [u8; 32] = [0x99; 32];
const ANOTHER_UNKNOWN: [u8; 32] = [0x98; 32];

#[test]
fn an_envelope_is_laid_out_as_the_format_states() {
    let built = Envelope::new(Deadline { until: 1 }).unwrap();
    let expected_body = body(None, &[component([0x33; 32], true, &[(key(0), head(0, 1))])]);
    assert_eq!(built.body()[..], expected_body[..]);
    assert_eq!(built.bytes()[..], envelope(&expected_body)[..]);
}

#[test]
fn building_writes_one_form_whatever_order_the_components_come_in() {
    let size = Size { width: 101.6, height: 152.4 };
    let one = Envelope::new((label(), size.clone())).unwrap();
    let other = Envelope::new((size, label())).unwrap();
    assert_eq!(one.bytes(), other.bytes());
}

#[test]
fn a_built_envelope_decodes_to_the_same_bytes_and_components() {
    let entity = EntityId::from_bytes([5; 32]);
    let built = Envelope::of(entity, (label(), Size { width: 101.6, height: 152.4 })).unwrap();
    let received = Envelope::decode(built.bytes().clone(), &Limits::default()).unwrap();
    assert_eq!(received.bytes(), built.bytes());
    assert_eq!(received.body(), built.body());
    assert_eq!(received.entity_id(), Some(entity));
    let (read_label, size) = received.get::<(Label, Size)>().unwrap();
    assert_eq!(read_label, label());
    assert_eq!(size, Size { width: 101.6, height: 152.4 });
}

// Written by another sender: the envelope's array and a property ID byte string in their longest heads,
// the components out of the order of their ids and a component's properties out of the order of
// their ids.
#[test]
fn a_received_envelope_gives_back_its_bytes_exactly_as_they_came() {
    let size = component([0x22; 32], false, &[(key(1), vec![0xf9, 0x44, 0x00]), (long_key(0), vec![0xf9, 0x42, 0x00])]);
    let label = component([0x11; 32], false, &[(key(0), text("Order 1001"))]);
    let body = body(None, &[size, label]);
    let bytes = [long(4, 2), head(2, body.len() as u64), body.clone(), vec![0x80]].concat();

    let received = decoded(bytes.clone()).unwrap();
    assert_eq!(received.bytes()[..], bytes[..]);
    assert_eq!(received.body()[..], body[..]);
    let (read_label, size) = received.get::<(Label, Size)>().unwrap();
    assert_eq!(read_label, Label { name: "Order 1001".into(), asked_by: None });
    assert_eq!(size, Size { width: 3.0, height: 4.0 });
    let passed_on = Envelope::decode(received.bytes().clone(), &Limits::default()).unwrap();
    assert_eq!(passed_on.bytes()[..], bytes[..], "a reader that passes the envelope on passes on what it received");
}

// A later version of `Label` holds a property an earlier one does not declare, and the sender adds
// a component the first reader does not know.
#[test]
fn a_component_and_a_property_the_reader_does_not_know_are_kept_and_passed_on() {
    let newer = LabelWithColor { name: "Order 1001".into(), asked_by: None, color: "red".into() };
    let sent = Envelope::new((newer.clone(), Size { width: 1.0, height: 2.0 })).unwrap();

    let first = Envelope::decode(sent.bytes().clone(), &Limits::default()).unwrap();
    assert_eq!(first.get::<Label>().unwrap(), Label { name: "Order 1001".into(), asked_by: None });
    assert!(first.has::<Size>());

    let second = Envelope::decode(first.bytes().clone(), &Limits::default()).unwrap();
    assert_eq!(second.bytes(), sent.bytes());
    let (label, size) = second.get::<(LabelWithColor, Size)>().unwrap();
    assert_eq!(label, newer);
    assert_eq!(size, Size { width: 1.0, height: 2.0 });
}

#[test]
fn decoding_accepts_a_flagged_component_and_get_refuses_it_unless_the_reader_names_it() {
    let sent = Envelope::new((label(), Deadline { until: 7 })).unwrap();
    let received = Envelope::decode(sent.bytes().clone(), &Limits::default()).expect("decoding never looks at a flag");
    assert!(received.has::<Deadline>(), "looking claims nothing");
    match received.get::<Label>() {
        Err(ReadError::NotUnderstood { components }) => assert_eq!(components, [Deadline::id()]),
        other => panic!("{other:?}"),
    }
    assert_eq!(received.get::<(Label, Deadline)>().unwrap().1, Deadline { until: 7 });
    assert_eq!(received.get::<(Label, Option<Deadline>)>().unwrap().1, Some(Deadline { until: 7 }));
    assert_eq!(
        received.get::<((Label, Option<Size>), Deadline)>().unwrap().1,
        Deadline { until: 7 },
        "a tuple names what its members name"
    );
}

#[test]
fn get_names_every_flagged_component_the_reader_does_not_name_at_once() {
    let body = body(
        None,
        &[component(ANOTHER_UNKNOWN, true, &[]), component(UNKNOWN, true, &[]), component([0x11; 32], false, &[(key(0), text("x"))])],
    );
    let received = decoded(envelope(&body)).unwrap();
    match received.get::<Label>() {
        Err(ReadError::NotUnderstood { components }) => {
            assert_eq!(components, [EntityId::from_bytes(ANOTHER_UNKNOWN), EntityId::from_bytes(UNKNOWN)])
        }
        other => panic!("{other:?}"),
    }
}

// A receiver that refuses a job for a component it does not understand still answers it: it
// reads the job's name, which `get` refuses to give it, and names that component in its refusal.
#[test]
fn a_receiver_that_refuses_for_what_it_does_not_understand_reads_what_it_needs_to_answer() {
    let body = body(None, &[component(UNKNOWN, true, &[]), component([0x11; 32], false, &[(key(0), text("Order 1001"))])]);
    let received = decoded(envelope(&body)).unwrap();
    assert!(matches!(received.get::<Label>(), Err(ReadError::NotUnderstood { .. })));

    let (job, not_understood) = received.get_and_not_understood::<Label>().unwrap();
    assert_eq!(not_understood, [EntityId::from_bytes(UNKNOWN)]);
    let named: Vec<String> = not_understood.iter().map(EntityId::to_base64).collect();
    let refusal = Envelope::new(Refusal { answering: job.name, not_understood: Json(json!(named)) }).unwrap();

    let answer = Envelope::decode(refusal.bytes().clone(), &Limits::default()).unwrap().get::<Refusal>().unwrap();
    assert_eq!(
        answer,
        Refusal { answering: "Order 1001".into(), not_understood: Json(json!([EntityId::from_bytes(UNKNOWN).to_base64()])) }
    );
}

#[test]
fn get_and_not_understood_reads_what_it_names_as_get_does_and_leaves_the_flags_to_the_reader() {
    let received = Envelope::new((label(), Deadline { until: 7 })).unwrap();
    assert!(matches!(
        received.get_and_not_understood::<(Label, Size)>(),
        Err(ReadError::MissingComponent { component }) if component == Size::id()
    ));
    assert_eq!(received.get_and_not_understood::<(Label, Deadline)>().unwrap(), ((label(), Deadline { until: 7 }), vec![]));
    assert_eq!(received.get_and_not_understood::<Option<Size>>().unwrap(), (None, vec![Deadline::id()]));
}

#[test]
fn an_unflagged_component_the_reader_does_not_name_is_ignored() {
    let body = body(None, &[component(UNKNOWN, false, &[(key(9), vec![0x01])]), component([0x11; 32], false, &[(key(0), text("x"))])]);
    assert_eq!(decoded(envelope(&body)).unwrap().get::<Label>().unwrap().name, "x");
}

#[test]
fn get_refuses_a_required_component_that_is_absent_and_reads_an_optional_one_as_none() {
    let received = Envelope::new(label()).unwrap();
    assert!(matches!(received.get::<(Label, Size)>(), Err(ReadError::MissingComponent { component }) if component == Size::id()));
    assert_eq!(received.get::<(Label, Option<Size>)>().unwrap().1, None);
    assert!(!received.has::<Size>());
}

#[test]
fn a_present_component_that_does_not_read_is_an_error_even_where_it_is_optional() {
    let missing = body(None, &[component([0x22; 32], false, &[(key(0), vec![0x01])])]);
    let received = decoded(envelope(&missing)).unwrap();
    assert!(matches!(
        received.get::<Option<Size>>(),
        Err(ReadError::MissingProperty { component, property: id }) if component == Size::id() && id == property(1)
    ));
    let malformed = body(None, &[component([0x22; 32], false, &[(key(0), text("wide")), (key(1), vec![0x01])])]);
    let received = decoded(envelope(&malformed)).unwrap();
    assert!(matches!(
        received.get::<Option<Size>>(),
        Err(ReadError::MalformedValue { property: id, problem: crate::ValueProblem::UnexpectedType { .. }, .. }) if id == property(0)
    ));
}

#[test]
fn an_envelope_names_its_entity_or_none() {
    let entity = EntityId::from_bytes([5; 32]);
    assert_eq!(Envelope::of(entity, label()).unwrap().entity_id(), Some(entity));
    assert_eq!(Envelope::new(label()).unwrap().entity_id(), None);
    assert_eq!(Envelope::new(label()).unwrap().body()[1], 0xf6, "a message names no entity: its body holds null");
}

#[test]
fn an_envelope_held_as_a_propertys_value_travels_as_its_exact_bytes() {
    let inner = Envelope::of(EntityId::from_bytes([5; 32]), (label(), Deadline { until: 7 })).unwrap();
    let outer = Envelope::new(Enclosed { envelope: inner.bytes().to_vec() }).unwrap();
    let received = Envelope::decode(outer.bytes().clone(), &Limits::default()).unwrap();
    let enclosed = received.get::<Enclosed>().expect("the outer envelope never looks inside the inner one, flags and all");
    assert_eq!(enclosed.envelope[..], inner.bytes()[..]);
    let opened = Envelope::decode(Bytes::from(enclosed.envelope), &Limits::default()).unwrap();
    assert_eq!(opened.get::<(Label, Deadline)>().unwrap(), (label(), Deadline { until: 7 }));
}

#[test]
fn a_component_or_a_property_given_twice_is_refused() {
    assert!(matches!(Envelope::new((label(), label())), Err(EncodeError::DuplicateComponent { component }) if component == Label::id()));
    let twice = body(None, &[component(UNKNOWN, false, &[]), component([0x22; 32], false, &[]), component(UNKNOWN, false, &[])]);
    // The third component is the last 37 bytes before the empty signatures; its id follows its head.
    let at = envelope(&twice).len() - 1 - 37 + 1;
    assert_eq!(decoded(envelope(&twice)).unwrap_err(), DecodeError::DuplicateComponent { component: EntityId::from_bytes(UNKNOWN), at });
    let twice = body(None, &[component(UNKNOWN, false, &[(key(4), vec![0x01]), (key(2), vec![0x02]), (long_key(4), vec![0x03])])]);
    let at = envelope(&twice).len() - 1 - 1 - long_key(4).len();
    assert_eq!(
        decoded(envelope(&twice)).unwrap_err(),
        DecodeError::DuplicateProperty { component: EntityId::from_bytes(UNKNOWN), property: property(4), at },
        "an ID byte string with a longer length head is the same ID"
    );
}

#[test]
fn a_key_of_any_other_form_is_refused_and_stays_reserved() {
    let short_id = [vec![0x83], head(2, 31), vec![0; 31], vec![0xf4, 0xa0]].concat();
    let refused = decoded(envelope(&body(None, &[short_id]))).unwrap_err();
    assert!(matches!(refused, DecodeError::WrongItem { found: "a byte string of another length", .. }), "{refused}");
    for key in [text("name"), vec![0x20], head(0, 1), [head(2, 31), vec![1; 31]].concat()] {
        let refused = decoded(envelope(&body(None, &[component(UNKNOWN, false, &[(key.clone(), vec![0x01])])]))).unwrap_err();
        assert!(matches!(refused, DecodeError::WrongItem { expected: PROPERTY_ID, .. }), "{key:02x?}: {refused}");
    }
}

#[test]
fn an_envelope_of_another_layout_is_refused_naming_what_stands_there() {
    let empty = body(None, &[]);
    let cases: Vec<(Vec<u8>, &str)> = vec![
        (vec![0x81, 0x40], ENVELOPE),
        (vec![0xa0], ENVELOPE),
        ([vec![0x82], text("body"), vec![0x80]].concat(), BODY),
        ([vec![0x82], head(2, empty.len() as u64), empty.clone(), vec![0xa0]].concat(), SIGNATURES),
        ([vec![0x82], head(2, empty.len() as u64), empty.clone(), vec![0x81, 0x82, 0x00, 0x40]].concat(), SIGNATURE),
        ([vec![0x82], head(2, empty.len() as u64), empty.clone(), vec![0x81, 0x83, 0x20, 0x40, 0x40]].concat(), SCHEME),
        (envelope(&[0x83, 0xf6, 0x80, 0x80]), BODY_ITEMS),
        (envelope(&[0x82, 0x41, 0x00, 0x80]), ENTITY_ID),
        (envelope(&[0x82, 0xf6, 0xa0]), COMPONENTS),
        (envelope(&body(None, &[vec![0x82, 0x40, 0xf4]])), COMPONENT),
        (envelope(&body(None, &[[vec![0x83], id(UNKNOWN), vec![0x01, 0xa0]].concat()])), MUST_UNDERSTAND),
        (envelope(&body(None, &[[vec![0x83], id(UNKNOWN), vec![0xf4, 0x80]].concat()])), PROPERTIES),
    ];
    for (bytes, expected) in cases {
        let refused = decoded(bytes.clone()).unwrap_err();
        assert!(matches!(refused, DecodeError::WrongItem { expected: e, .. } if e == expected), "{bytes:02x?}: {refused}");
    }
}

#[test]
fn bytes_after_the_envelope_or_after_its_body_are_refused() {
    let mut after = Envelope::new(label()).unwrap().bytes().to_vec();
    let end = after.len();
    after.push(0x00);
    assert_eq!(decoded(after).unwrap_err(), DecodeError::TrailingBytes { at: end });
    let body = [body(None, &[]), vec![0x00]].concat();
    assert_eq!(decoded(envelope(&body)).unwrap_err(), DecodeError::TrailingBytes { at: 2 + body.len() - 1 });
}

#[test]
fn every_envelope_cut_short_is_refused_as_truncated() {
    let bytes = Envelope::of(EntityId::from_bytes([5; 32]), (label(), Deadline { until: 7 })).unwrap().bytes().to_vec();
    for len in 0..bytes.len() {
        let refused = decoded(bytes[..len].to_vec()).unwrap_err();
        assert!(matches!(refused, DecodeError::Truncated { .. }), "{len} of {}: {refused}", bytes.len());
    }
}

// The envelope's frame and its body count against one limit, so a body cannot spend what the
// frame was allowed.
#[test]
fn the_limits_bound_the_frame_and_the_body_together() {
    let bytes = Envelope::new(label()).unwrap().bytes().clone();
    // The frame's array, the body, the signatures' array; the body's array, null, the components'
    // array, the component's array, its id, its flag, its map, and each property's id and value.
    let items = 3 + 4 + 3 + 2 * 2;
    assert!(Envelope::decode(bytes.clone(), &Limits { max_items: items, ..Limits::default() }).is_ok());
    let refused = Envelope::decode(bytes.clone(), &Limits { max_items: items - 1, ..Limits::default() }).unwrap_err();
    assert!(matches!(refused, DecodeError::TooManyItems { .. }), "{refused}");

    let deep = [vec![0x81; 4], vec![0x80]].concat();
    let body = body(None, &[component(UNKNOWN, false, &[(key(0), deep)])]);
    assert!(decoded(envelope(&body)).is_ok());
    let refused = Envelope::decode(Bytes::from(envelope(&body)), &Limits { max_depth: 8, ..Limits::default() }).unwrap_err();
    assert!(matches!(refused, DecodeError::TooDeep { limit: 8, .. }), "a value's fifth level stands at the body's ninth: {refused}");
}
