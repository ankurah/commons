//! Envelopes, in which programs built on Ankurah move an entity's components between them or keep
//! them, so that a receiver takes the components it understands and passes the rest on as they
//! came, and whoever vouches for them can sign them.
//!
//! An envelope holds components of one entity, each keyed by the entity id of its definition and
//! each of its properties by the entity id of its definition. It may name the
//! entity, and carries zero or more signatures over its body. A sender builds one from a tuple of
//! components; a receiver decodes it, which checks only the form of its bytes, and reads it by
//! tuple, which is where the receiver honors what the sender flagged as must-understand.
//!
//! ```
//! use ankurah_commons_envelope::{Envelope, EnvelopeComponent, Limits, PropertyReader, PropertyWriter, ReadError, EncodeError};
//! use ankurah_core_types::EntityId;
//!
//! /// A label, as `#[derive(EnvelopeComponent)]` would implement it for a model.
//! struct Label {
//!     name: String,
//! }
//!
//! impl EnvelopeComponent for Label {
//!     fn id() -> EntityId { EntityId::from_bytes([7; 32]) }
//!     const MUST_UNDERSTAND: bool = false;
//!     fn write_properties(&self, properties: &mut PropertyWriter) -> Result<(), EncodeError> { properties.write(EntityId::from_bytes([8; 32]), &self.name) }
//!     fn read_properties(properties: &PropertyReader<'_>) -> Result<Self, ReadError> { Ok(Label { name: properties.read(EntityId::from_bytes([8; 32]))? }) }
//! }
//!
//! let sent = Envelope::new(Label { name: "Pack bench 3".into() })?;
//! let received = Envelope::decode(sent.bytes().clone(), &Limits::default())?;
//! assert_eq!(received.bytes(), sent.bytes());
//! let label: Label = received.get()?;
//! assert_eq!(label.name, "Pack bench 3");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Beside the envelope: [`EntityRows`], the value a property holds when it carries many entities,
//! [`ContentRef`], the property that names bytes kept apart from what refers to them, and
//! [`message`], which carries one envelope and at most one attachment on a stream.

mod component;
mod component_tuple;
mod content_ref;
mod encoding;
mod envelope;
pub mod message;
mod rows;
#[cfg(test)]
mod test_components;

pub use component::{EncodeError, EnvelopeComponent, PropertyReader, PropertyWriter, ReadError};
pub use component_tuple::ComponentTuple;
pub use content_ref::ContentRef;
pub use encoding::{DecodeError, Limits, ValueProblem};
pub use envelope::{Envelope, EnvelopeSignature, Identity, Signature, SignatureMismatch};
pub use rows::{DecodedRows, EntityRow, EntityRows, EntityRowsBuilder};

/// What the code `#[derive(EnvelopeComponent)]` generates names, so that it names nothing the
/// envelope's users see.
#[doc(hidden)]
pub mod __private {
    pub use ankurah_core::model::Model;
    pub use ankurah_core::property::Property;
    pub use ankurah_core_types::EntityId;

    /// The Component derive validates these IDs when it compiles the declared mint.
    pub fn component_id<M: Model>() -> EntityId {
        EntityId::from_base64(M::descriptor().explicit_id.expect("a minted component has a definition ID"))
            .expect("the Component derive validated the minted definition ID")
    }

    pub fn property_id<M: Model>(field: &str) -> EntityId {
        let property = M::descriptor()
            .properties
            .iter()
            .find(|property| property.field == field)
            .expect("the Component derive includes every non-ephemeral field");
        EntityId::from_base64(property.explicit_id.expect("a minted field has a property ID"))
            .expect("the Component derive validated the minted property ID")
    }

    /// Fails to compile, where a property is declared, when its value type has no form in an
    /// envelope.
    pub const fn check_value_type(name: &str) {
        let _ = crate::encoding::value::value_type(name);
    }
}
