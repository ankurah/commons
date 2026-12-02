//! Many entities as shapes and rows: rows of one shape share it, each row reads as an envelope's
//! components read, and rows that do not fit their shapes, or would cost a reader more than its
//! limits, are refused where they stand.

use super::*;
use crate::test_components::{property, Deadline, Label, Listing, Size};
use crate::Envelope;

fn label(name: &str) -> Label {
    Label { name: name.into(), asked_by: None }
}

fn entity(byte: u8) -> EntityId {
    EntityId::from_bytes([byte; 32])
}

fn decoded(rows: &EntityRows) -> DecodedRows {
    rows.decode(&Limits::default()).unwrap()
}

fn refusal(bytes: Vec<u8>) -> DecodeError {
    EntityRows { bytes: Bytes::from(bytes) }.decode(&Limits::default()).unwrap_err()
}

/// Rows of one shape of `components`, each with no properties, the shape followed by `rows` rows
/// that name no entity, written here apart from the builder.
fn rows_of_components_without_properties(components: &[[u8; 32]], rows: usize) -> EntityRows {
    let mut bytes = vec![0x82, 0x81];
    cbor::write_head(&mut bytes, cbor::ARRAY, components.len() as u64);
    for id in components {
        bytes.push(0x83);
        cbor::write_bytes(&mut bytes, id);
        bytes.extend([0xf4, 0x80]);
    }
    cbor::write_head(&mut bytes, cbor::ARRAY, rows as u64);
    for _ in 0..rows {
        bytes.extend([0x83, 0x00, 0xf6, 0x80]);
    }
    EntityRows { bytes: Bytes::from(bytes) }
}

/// `count` component ids, the first of them `Label`'s.
fn component_ids(count: u32) -> Vec<[u8; 32]> {
    let mut ids: Vec<[u8; 32]> = (0..count)
        .map(|index| {
            let mut id = [0; 32];
            id[..4].copy_from_slice(&index.to_be_bytes());
            id
        })
        .collect();
    ids[0] = Label::id().to_bytes();
    ids
}

#[test]
fn rows_read_back_in_order_each_with_its_entity_and_components() {
    let mut builder = EntityRows::builder();
    builder.push(Some(entity(1)), (label("bench 1"), Size { width: 101.6, height: 152.4 })).unwrap();
    builder.push(None, (label("bench 2"), None::<Size>)).unwrap();
    builder.push(Some(entity(3)), (label("bench 3"), Size { width: 50.8, height: 25.4 })).unwrap();
    let rows = decoded(&builder.build());

    let entities: Vec<Option<EntityId>> = rows.iter().map(|row| row.entity_id()).collect();
    assert_eq!(entities, [Some(entity(1)), None, Some(entity(3))]);
    let read: Vec<(Label, Option<Size>)> = rows.iter().map(|row| row.get::<(Label, Option<Size>)>().unwrap()).collect();
    assert_eq!(read[0], (label("bench 1"), Some(Size { width: 101.6, height: 152.4 })));
    assert_eq!(read[1], (label("bench 2"), None));
    assert!(!rows.iter().nth(1).unwrap().has::<Size>());
    assert_eq!(read[2].1, Some(Size { width: 50.8, height: 25.4 }));
}

// What two rows naming one entity mean is the reader's to decide, so both come back as built.
#[test]
fn two_rows_may_name_one_entity_and_each_reads_back_as_it_was_built() {
    let mut builder = EntityRows::builder();
    builder.push(Some(entity(1)), label("first")).unwrap();
    builder.push(Some(entity(1)), (label("second"), Size { width: 1.0, height: 2.0 })).unwrap();
    let rows = decoded(&builder.build());
    let read: Vec<(Option<EntityId>, Label)> = rows.iter().map(|row| (row.entity_id(), row.get::<Label>().unwrap())).collect();
    assert_eq!(read, [(Some(entity(1)), label("first")), (Some(entity(1)), label("second"))]);
}

// A thousand rows of one shape name its components and their property ids once: each row
// after the first adds only its shape's number, its entity and its values.
#[test]
fn rows_of_one_shape_share_it() {
    let mut builder = EntityRows::builder();
    builder.push(Some(entity(1)), label("a")).unwrap();
    builder.push(Some(entity(2)), label("b")).unwrap();
    builder.push(Some(entity(3)), (label("c"), Size { width: 1.0, height: 2.0 })).unwrap();
    let rows = builder.build();
    let ids = rows.bytes().windows(32).filter(|window| *window == Label::id().to_bytes()).count();
    assert_eq!(ids, 2, "one shape of a label alone, and one of a label and a size");
    assert_eq!(builder.shapes.len(), 2);
    assert_eq!(builder.rows.iter().map(|row| row.shape).collect::<Vec<_>>(), [0, 0, 1]);
}

// Decoding keeps each shape once, and each row its shape's number and its own values, so what
// rows cost a reader grows with their items, never with their shapes' components over again.
#[test]
fn decoded_rows_keep_each_shape_once_and_each_row_only_its_own_values() {
    let mut builder = EntityRows::builder();
    builder.push(Some(entity(1)), label("a")).unwrap();
    builder.push(Some(entity(2)), label("b")).unwrap();
    builder.push(Some(entity(3)), (label("c"), Size { width: 1.0, height: 2.0 })).unwrap();
    let rows = decoded(&builder.build());
    assert_eq!(rows.shapes.len(), 2);
    assert_eq!(rows.rows.iter().map(|row| (row.shape, row.values.len())).collect::<Vec<_>>(), [(0, 1), (0, 1), (1, 3)]);
    assert_eq!(rows.values.len(), 5);
}

#[test]
fn a_rows_must_understand_flags_are_honored_by_get_on_that_row() {
    let mut builder = EntityRows::builder();
    builder.push(Some(entity(1)), label("a")).unwrap();
    builder.push(Some(entity(2)), (label("b"), Deadline { until: 7 })).unwrap();
    let built = decoded(&builder.build());
    let mut rows = built.iter();
    let (first, second) = (rows.next().unwrap(), rows.next().unwrap());
    assert_eq!(first.get::<Label>().unwrap(), label("a"));
    assert!(matches!(second.get::<Label>(), Err(ReadError::NotUnderstood { components }) if components == [Deadline::id()]));
    assert_eq!(second.get::<(Label, Deadline)>().unwrap().1, Deadline { until: 7 });
}

// Rows are a binary value: the envelope that holds them checks no more than a byte string, so a
// flagged component in a row is the row's reader's to honor, and the rows read back from the
// component exactly as they were built.
#[test]
fn rows_travel_in_an_envelope_as_a_propertys_binary_value() {
    let mut builder = EntityRows::builder();
    builder.push(Some(entity(1)), (label("a"), Deadline { until: 7 })).unwrap();
    let rows = builder.build();
    let sent = Envelope::new(Listing { entries: rows.clone() }).unwrap();
    let received = Envelope::decode(sent.bytes().clone(), &Limits::default()).unwrap();
    let carried = received.get::<Listing>().expect("the envelope does not look inside the rows").entries;
    assert_eq!(carried, rows);
    assert_eq!(decoded(&carried).iter().next().unwrap().get::<(Label, Deadline)>().unwrap().0, label("a"));
    let stored = rows.into_value().unwrap();
    assert_eq!(EntityRows::from_value(stored).unwrap(), carried, "a stored entity keeps the rows as they are");
}

#[test]
fn a_row_that_names_no_shape_or_holds_another_count_of_values_is_refused() {
    // [[[ [component_id, false, [property_id]] ]], [ row ]]
    let shape =
        [vec![0x81, 0x81, 0x83, 0x58, 0x20], [0x11; 32].to_vec(), vec![0xf4, 0x81, 0x58, 0x20], property(0).to_bytes().to_vec()].concat();
    let no_such = [vec![0x82], shape.clone(), vec![0x81, 0x83, 0x01, 0xf6, 0x81, 0x61, b'a']].concat();
    assert_eq!(refusal(no_such), DecodeError::NoSuchShape { at: 1 + shape.len() + 1, shape: 1 });
    let too_many = [vec![0x82], shape.clone(), vec![0x81, 0x83, 0x00, 0xf6, 0x82, 0x61, b'a', 0x61, b'b']].concat();
    assert_eq!(refusal(too_many), DecodeError::WrongValueCount { at: 1 + shape.len() + 1, expected: 1, found: 2 });
}

#[test]
fn a_shape_that_holds_a_component_or_a_property_twice_is_refused() {
    let component = |ids: &[u8]| {
        [
            vec![0x83, 0x58, 0x20],
            [0x11; 32].to_vec(),
            vec![0xf4, 0x80 | ids.len() as u8],
            ids.iter().flat_map(|&id| [vec![0x58, 0x20], property(id).to_bytes().to_vec()].concat()).collect(),
        ]
        .concat()
    };
    let twice = [vec![0x82, 0x81, 0x82], component(&[0]), component(&[1]), vec![0x80]].concat();
    let at = 3 + component(&[0]).len() + 1;
    assert_eq!(refusal(twice), DecodeError::DuplicateComponent { component: Label::id(), at });
    let numbered_twice = [vec![0x82, 0x81, 0x81], component(&[0, 1, 0]), vec![0x80]].concat();
    assert_eq!(
        refusal(numbered_twice),
        DecodeError::DuplicateProperty { component: Label::id(), property: property(0), at: 3 + 37 + 2 * 34 }
    );
}

#[test]
fn rows_are_read_within_the_readers_limits() {
    let mut builder = EntityRows::builder();
    for byte in 0..10 {
        builder.push(Some(entity(byte)), label("a")).unwrap();
    }
    let rows = builder.build();
    let refused = rows.decode(&Limits { max_items: 20, ..Limits::default() }).unwrap_err();
    assert!(matches!(refused, DecodeError::TooManyItems { limit: 20, .. }), "{refused}");
}

// A reader that takes a row looks through every component of its shape. Fifty rows of a shape of a
// hundred components take 604 items, the shape's among them, and cost a reader as much as 5,000
// components sent whole.
#[test]
fn each_row_counts_against_the_readers_limits_as_holding_its_shapes_components() {
    let rows = rows_of_components_without_properties(&component_ids(100), 50);
    let items = 3 + 1 + 100 * 4 + 50 * 4;
    let decoded = rows.decode(&Limits { max_items: items + 50 * 100, ..Limits::default() }).unwrap();
    assert_eq!(decoded.len(), 50);
    assert!(decoded.iter().all(|row| row.has::<Label>()), "every row holds every component of its shape");
    let refused = rows.decode(&Limits { max_items: items + 50 * 100 - 1, ..Limits::default() }).unwrap_err();
    assert!(matches!(refused, DecodeError::TooManyItems { .. }), "{refused}");
}

// The default limits admit some 49,000 items: a shape of 4,096 components without properties, and
// 8,192 rows of it. A reader that gave each row its own copy of the shape's components would hold
// 33 million of them.
#[test]
fn many_rows_of_components_without_properties_are_refused_within_the_default_limits() {
    let rows = rows_of_components_without_properties(&component_ids(4_096), 8_192);
    let refused = rows.decode(&Limits::default()).unwrap_err();
    assert!(matches!(refused, DecodeError::TooManyItems { limit: 65_536, .. }), "{refused}");
}

#[test]
fn bytes_after_the_rows_are_refused() {
    let mut bytes = EntityRows::builder().build().bytes().to_vec();
    bytes.push(0x00);
    assert_eq!(refusal(bytes), DecodeError::TrailingBytes { at: 3 });
}
