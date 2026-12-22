//! A component's properties as they are written: each under its entity id, once, in the form its
//! declared value type gives it, or refused, naming the component and the property.

use ankurah_core::property::Json;
use ankurah_core_types::{LocalRefScope, Ref, RefTarget, StreamId, Value};
use serde_json::json;

use super::*;

fn component_id() -> EntityId {
    EntityId::from_bytes([0x66; 32])
}
use crate::test_components::property;

/// A component whose properties are whatever `write` writes.
struct Written<F: Fn(&mut PropertyWriter) -> Result<(), EncodeError>>(F);

impl<F: Fn(&mut PropertyWriter) -> Result<(), EncodeError>> EnvelopeComponent for Written<F> {
    fn id() -> EntityId {
        component_id()
    }
    const MUST_UNDERSTAND: bool = false;
    fn write_properties(&self, properties: &mut PropertyWriter) -> Result<(), EncodeError> {
        (self.0)(properties)
    }
    fn read_properties(_: &PropertyReader<'_>) -> Result<Self, ReadError> {
        unreachable!("these components are only written")
    }
}

/// A property type that declares one value type and gives another.
struct Misdeclared;

impl Property for Misdeclared {
    const VALUE_TYPE: &'static str = "i64";
    fn into_value(&self) -> Result<Option<Value>, PropertyError> {
        Ok(Some(Value::String("seven".into())))
    }
    fn from_value(_: Option<Value>) -> Result<Self, PropertyError> {
        Ok(Misdeclared)
    }
}

/// A property type whose own rule refuses to convert it.
struct Unconvertible;

impl Property for Unconvertible {
    const VALUE_TYPE: &'static str = "string";
    fn into_value(&self) -> Result<Option<Value>, PropertyError> {
        Err(PropertyError::InvalidValue { value: "?".into(), ty: "Unconvertible".into() })
    }
    fn from_value(_: Option<Value>) -> Result<Self, PropertyError> {
        Ok(Unconvertible)
    }
}

fn written<F: Fn(&mut PropertyWriter) -> Result<(), EncodeError>>(write: F) -> Result<WrittenComponent, EncodeError> {
    WrittenComponent::of(&Written(write))
}

#[test]
fn properties_are_written_in_the_order_of_their_ids_and_an_absent_one_is_left_out() {
    let component = written(|properties| {
        properties.write(property(9), &"last".to_owned())?;
        properties.write(property(1), &None::<String>)?;
        properties.write(property(0), &true)
    })
    .unwrap();
    assert_eq!(component.properties, [(property(0), vec![0xf5]), (property(9), vec![0x64, b'l', b'a', b's', b't'])]);
}

#[test]
fn a_component_that_writes_a_property_twice_is_refused() {
    let refused = written(|properties| {
        properties.write(property(3), &1i64)?;
        properties.write(property(3), &2i64)
    });
    assert!(
        matches!(refused, Err(EncodeError::DuplicateProperty { component, property: id }) if component == component_id() && id == property(3)),
        "{refused:?}"
    );
}

#[test]
fn a_value_of_another_type_than_its_property_declares_is_refused() {
    let refused = written(|properties| properties.write(property(4), &Misdeclared));
    assert!(matches!(
        refused,
        Err(EncodeError::WrongValueType { component, property: id, declared: ValueType::I64, produced: ValueType::String }) if component == component_id() && id == property(4)
    ));
}

#[test]
fn a_value_its_type_does_not_convert_is_refused() {
    assert!(
        matches!(written(|properties| properties.write(property(5), &Unconvertible)), Err(EncodeError::Conversion { property: id, .. }) if id == property(5))
    );
}

#[test]
fn json_with_parts_is_refused() {
    let refused = written(|properties| properties.write(property(6), &Json(json!({ "width": 4 }))));
    assert!(
        matches!(refused, Err(EncodeError::JsonWithParts { component, property: id }) if component == component_id() && id == property(6))
    );
}

/// What becomes of a component whose property refers to `target`.
fn written_with_a_reference_to(target: RefTarget) -> Result<WrittenComponent, EncodeError> {
    written(|properties| properties.write(property(14), &Ref::<()>::from_target(target)))
}

#[test]
fn a_reference_to_an_entity_by_its_id_is_written_as_the_id() {
    let named = written_with_a_reference_to(RefTarget::Entity(EntityId::from_bytes([7; 32]))).unwrap();
    assert_eq!(named.properties, [(property(14), [&[0x58, 0x20][..], &[7; 32]].concat())]);
}

#[test]
fn a_reference_to_an_anonymous_entity_of_a_local_graph_is_refused() {
    let refused = written_with_a_reference_to(RefTarget::Local { scope: LocalRefScope::new(), index: 0 });
    assert!(
        matches!(refused, Err(EncodeError::AnonymousReference { component, property: id }) if component == component_id() && id == property(14)),
        "{refused:?}"
    );
}

#[test]
fn a_reference_to_an_anonymous_entity_of_an_identified_stream_is_refused() {
    let refused = written_with_a_reference_to(RefTarget::IdentifiedStream { id: StreamId::from_bytes([3; 28]), index: 0 });
    assert!(
        matches!(refused, Err(EncodeError::AnonymousReference { component, property: id }) if component == component_id() && id == property(14)),
        "{refused:?}"
    );
}

// serde_json holds a number of any size, as text, once any crate in a build turns on its
// `arbitrary_precision` feature, and a workspace build would turn it on for every crate in the
// workspace, so this runs in a build of the envelope crate alone.
#[test]
#[ignore = "needs serde_json's arbitrary_precision: cargo test -p ankurah-commons-envelope --features serde_json/arbitrary_precision -- --ignored"]
fn a_json_number_beyond_every_range_is_refused_and_one_a_double_holds_is_written_as_a_float() {
    let parsed = |text: &str| serde_json::from_str::<serde_json::Value>(text).expect("serde_json holds a number of any size");
    for (number, text) in
        [(7, "1e400"), (8, "[1, -1e400]"), (10, "18446744073709551617"), (11, "-18446744073709551617"), (12, "1e-4000"), (13, "-1e-4000")]
    {
        let refused = written(|properties| properties.write(property(number), &Json(parsed(text))));
        assert!(
            matches!(refused, Err(EncodeError::JsonNumberOutOfRange { component, property: refused }) if component == component_id() && refused == property(number)),
            "{text}: {refused:?}"
        );
    }
    // 2^64, beyond both integer ranges, is a double exactly: the single-width float 0x5f800000.
    let beyond_the_integers = written(|properties| properties.write(property(9), &Json(parsed("18446744073709551616")))).unwrap();
    assert_eq!(beyond_the_integers.properties, [(property(9), vec![0xfa, 0x5f, 0x80, 0x00, 0x00])]);
}

#[test]
#[ignore = "needs serde_json's arbitrary_precision: cargo test -p ankurah-commons-envelope --features serde_json/arbitrary_precision -- --ignored"]
fn json_floating_forms_keep_double_rounding_but_integer_literals_must_be_exact() {
    let encoded =
        |text: &str| written(|properties| properties.write(property(9), &Json(serde_json::from_str(text).unwrap()))).unwrap().properties;
    assert_eq!(encoded("-18446744073709551616"), [(property(9), vec![0xfa, 0xdf, 0x80, 0x00, 0x00])]);
    // An exponent denotes a floating form, with the existing binary-double rounding semantics.
    assert_eq!(encoded("18446744073709551617e0"), encoded("18446744073709551616"));
    assert_eq!(encoded("0e123"), encoded("0.0"));
    assert_eq!(encoded("-0e123"), encoded("-0.0"));
}
