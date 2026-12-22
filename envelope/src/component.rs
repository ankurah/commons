//! What a component is to an envelope: the id of its definition, whether a receiver that does not
//! understand it must refuse what holds it, and its properties, each under its entity id.

use std::ops::Range;

use ankurah_core::property::{Property, PropertyError};
use ankurah_core_types::{EntityId, ValueType};
use bytes::Bytes;

use crate::encoding::value::{self, JsonWithoutForm, ValueWithoutForm};
use crate::ValueProblem;

#[cfg(test)]
mod tests;

/// A component that travels in an envelope: a model whose struct declares the entity id of its
/// definition and the entity id of each of its properties. `#[derive(EnvelopeComponent)]`
/// implements it beside `#[derive(Component)]`.
///
/// Each property travels in the form of its value type, converted through the type's `Property`
/// impl as a stored entity's property is, so that a value the type refuses in an entity it refuses
/// in an envelope. An optional property that holds nothing is left out, and reads back as `None`.
pub trait EnvelopeComponent: Sized {
    /// The entity id of the component's definition.
    fn id() -> EntityId;

    /// Whether a receiver that does not understand this component must refuse what holds it,
    /// rather than act without it: a restriction that a receiver which ignored it would
    /// overstep, for instance. The flag travels with the component, so that a receiver that does
    /// not know the component still sees it.
    const MUST_UNDERSTAND: bool;

    /// Writes each property that holds a value under its entity id.
    fn write_properties(&self, properties: &mut PropertyWriter) -> Result<(), EncodeError>;

    /// Reads the component from its properties, ignoring any its struct does not declare.
    fn read_properties(properties: &PropertyReader<'_>) -> Result<Self, ReadError>;
}

/// Why components were not put in an envelope or a row.
#[derive(Debug, thiserror::Error)]
pub enum EncodeError {
    #[error("component {component} was given twice")]
    DuplicateComponent { component: EntityId },
    #[error("component {component} writes property {property} twice")]
    DuplicateProperty { component: EntityId, property: EntityId },
    /// The property's type did not convert it to a value, through its `Property` impl.
    #[error("property {property} of component {component} did not convert to a value: {error}")]
    Conversion { component: EntityId, property: EntityId, error: Box<PropertyError> },
    /// The property's type gave a value of another type than the one it declares.
    #[error("property {property} of component {component} declares {declared:?} values and gave a {produced:?}")]
    WrongValueType { component: EntityId, property: EntityId, declared: ValueType, produced: ValueType },
    #[error("property {property} of component {component} holds JSON with parts, an object or an array within an array, which no envelope carries")]
    JsonWithParts { component: EntityId, property: EntityId },
    /// An arbitrary-precision integer literal cannot be represented exactly, or a floating form
    /// overflows or underflows. Decimal/exponent forms otherwise keep binary-double rounding.
    #[error("property {property} of component {component} holds a JSON number whose integer form loses precision or whose floating form overflows or underflows")]
    JsonNumberOutOfRange { component: EntityId, property: EntityId },
    /// An envelope carries a reference as the id of the entity it names. An anonymous entity has
    /// none, and its slot names it only within the stream that holds it.
    #[error("property {property} of component {component} holds a reference to an anonymous entity, by its slot in a stream, which no envelope carries")]
    AnonymousReference { component: EntityId, property: EntityId },
}

/// Why components a reader asked for did not read.
#[derive(Debug, thiserror::Error)]
pub enum ReadError {
    /// The sender flagged components as ones a receiver must understand, and the reader did not
    /// name them, named all at once so that a sender learns in one answer everything a receiver
    /// refused.
    #[error("the sender flagged as must-understand components this reader does not name: {}", listed(components))]
    NotUnderstood { components: Vec<EntityId> },
    #[error("component {component} is absent, and the reader requires it")]
    MissingComponent { component: EntityId },
    #[error("component {component} lacks property {property}, which it requires")]
    MissingProperty { component: EntityId, property: EntityId },
    #[error("property {property} of component {component} does not read: {problem}")]
    MalformedValue { component: EntityId, property: EntityId, problem: ValueProblem },
}

fn listed(components: &[EntityId]) -> String {
    components.iter().map(EntityId::to_string).collect::<Vec<_>>().join(", ")
}

/// Where `#[derive(EnvelopeComponent)]` writes a component's properties, each under its entity id.
#[derive(Debug)]
pub struct PropertyWriter {
    component: EntityId,
    properties: Vec<(EntityId, Vec<u8>)>,
}

impl PropertyWriter {
    /// Writes `value` under `property`, converted through its type's `Property` impl as a stored
    /// entity's property is: a value that converts to none, as an optional property's `None` does,
    /// leaves the property out.
    pub fn write<T: Property>(&mut self, property: EntityId, value: &T) -> Result<(), EncodeError> {
        let declared = const { value::value_type(T::VALUE_TYPE) };
        let component = self.component;
        let converted = value.into_value().map_err(|error| EncodeError::Conversion { component, property, error: Box::new(error) })?;
        let Some(value) = converted else { return Ok(()) };
        let produced = value.value_type();
        if produced != declared {
            return Err(EncodeError::WrongValueType { component, property, declared, produced });
        }
        let mut bytes = Vec::new();
        value::encode(&value, &mut bytes).map_err(|without_form| match without_form {
            ValueWithoutForm::Json(JsonWithoutForm::WithParts) => EncodeError::JsonWithParts { component, property },
            ValueWithoutForm::Json(JsonWithoutForm::NumberOutOfRange) => EncodeError::JsonNumberOutOfRange { component, property },
            ValueWithoutForm::AnonymousReference => EncodeError::AnonymousReference { component, property },
        })?;
        self.properties.push((property, bytes));
        Ok(())
    }
}

/// One component's properties as an envelope or a row holds them, from which
/// `#[derive(EnvelopeComponent)]` reads each property its struct declares.
#[derive(Debug)]
pub struct PropertyReader<'e> {
    component: EntityId,
    values: PropertyValues<'e>,
}

/// Where one component's property values lie, still encoded.
#[derive(Debug, Clone, Copy)]
enum PropertyValues<'e> {
    /// Each beside its entity id, as an envelope holds them.
    Identified(&'e [EncodedProperty]),
    /// A row's own values, windows onto `bytes`, in the order of the ids its shape gives them.
    InShapeOrder { ids: &'e [EntityId], values: &'e [Range<usize>], bytes: &'e [u8] },
}

impl<'e> PropertyReader<'e> {
    /// The properties of an envelope's component, each beside its entity id.
    pub(crate) fn identified(component: EntityId, properties: &'e [EncodedProperty]) -> Self {
        PropertyReader { component, values: PropertyValues::Identified(properties) }
    }

    /// The properties of a row's component: `values`, the row's own windows onto `bytes`, in the
    /// order of `ids`, which the row's shape gives.
    pub(crate) fn in_shape_order(component: EntityId, ids: &'e [EntityId], values: &'e [Range<usize>], bytes: &'e [u8]) -> Self {
        PropertyReader { component, values: PropertyValues::InShapeOrder { ids, values, bytes } }
    }

    /// Reads property `property` as a `T`, converted through its type's `Property` impl as a stored
    /// entity's property is: an absent property reads as `None` for an `Option`, and is missing for
    /// any other type.
    pub fn read<T: Property>(&self, property: EntityId) -> Result<T, ReadError> {
        let value_type = const { value::value_type(T::VALUE_TYPE) };
        let component = self.component;
        let malformed = |problem| ReadError::MalformedValue { component, property, problem };
        let value = match self.encoded(property) {
            Some(encoded) => Some(value::decode(encoded, value_type).map_err(malformed)?),
            None => None,
        };
        let present = value.is_some();
        T::from_value(value).map_err(|error| match error {
            PropertyError::Missing if !present => ReadError::MissingProperty { component, property },
            error => malformed(ValueProblem::Refused(Box::new(error))),
        })
    }

    /// Property `property`'s value, still encoded, if the component holds it.
    fn encoded(&self, property: EntityId) -> Option<&'e [u8]> {
        match self.values {
            PropertyValues::Identified(properties) => {
                properties.iter().find(|entry| entry.property == property).map(|entry| &entry.value[..])
            }
            PropertyValues::InShapeOrder { ids, values, bytes } => {
                ids.iter().position(|&identified| identified == property).map(|at| &bytes[values[at].clone()])
            }
        }
    }
}

/// The components of one entity, as an envelope or a row of entity rows holds them, from which a
/// reader takes those a tuple names.
// Public in name only, so that the sealed trait behind `ComponentTuple` can take it: nothing
// outside the crate can name it.
pub trait HeldComponents {
    /// Each component held, by the entity id of its definition, with whether the sender flagged it
    /// as one a receiver must understand.
    fn components(&self) -> impl Iterator<Item = (EntityId, bool)> + '_;

    /// The properties of component `id`, if it is held.
    fn properties(&self, id: EntityId) -> Option<PropertyReader<'_>>;
}

/// One component as an envelope holds it, the components a receiver does not know among them.
// Public in name only, as `HeldComponents` is.
#[derive(Debug, Clone)]
pub struct EncodedComponent {
    /// The entity id of the component's definition.
    pub(crate) id: EntityId,
    /// Whether a receiver that does not understand it must refuse what holds it.
    pub(crate) must_understand: bool,
    pub(crate) properties: Vec<EncodedProperty>,
}

/// An envelope's components, each holding its own properties.
impl HeldComponents for [EncodedComponent] {
    fn components(&self) -> impl Iterator<Item = (EntityId, bool)> + '_ {
        self.iter().map(|component| (component.id, component.must_understand))
    }

    fn properties(&self, id: EntityId) -> Option<PropertyReader<'_>> {
        self.iter().find(|component| component.id == id).map(|component| PropertyReader::identified(component.id, &component.properties))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct EncodedProperty {
    /// The property's entity id, the identity of its definition.
    pub(crate) property: EntityId,
    /// Its value, still encoded: a window onto the bytes that hold it.
    pub(crate) value: Bytes,
}

/// A component written for an envelope or a row, before it is laid out: its properties encoded, in
/// the order of their entity ids.
// Public in name only, as `EncodedComponent` is.
#[derive(Debug)]
pub struct WrittenComponent {
    pub(crate) id: EntityId,
    pub(crate) must_understand: bool,
    pub(crate) properties: Vec<(EntityId, Vec<u8>)>,
}

impl WrittenComponent {
    pub(crate) fn of<C: EnvelopeComponent>(component: &C) -> Result<Self, EncodeError> {
        let mut writer = PropertyWriter { component: C::id(), properties: Vec::new() };
        component.write_properties(&mut writer)?;
        let mut properties = writer.properties;
        properties.sort_by_key(|&(property, _)| property);
        if let Some(pair) = properties.windows(2).find(|pair| pair[0].0 == pair[1].0) {
            return Err(EncodeError::DuplicateProperty { component: C::id(), property: pair[0].0 });
        }
        Ok(WrittenComponent { id: C::id(), must_understand: C::MUST_UNDERSTAND, properties })
    }
}
