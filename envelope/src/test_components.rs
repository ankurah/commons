//! Small components the tests send and read, each implementing `EnvelopeComponent` by hand as
//! `#[derive(EnvelopeComponent)]` implements it for a model.

use ankurah_core::property::Json;
use ankurah_core_types::EntityId;

use crate::{EncodeError, EntityRows, EnvelopeComponent, PropertyReader, PropertyWriter, ReadError};

pub fn property(byte: u8) -> EntityId {
    EntityId::from_bytes([byte; 32])
}

/// What a sender called a job, and who asked for it, if the sender says.
#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub name: String,
    pub asked_by: Option<String>,
}

impl EnvelopeComponent for Label {
    fn id() -> EntityId {
        EntityId::from_bytes([0x11; 32])
    }
    const MUST_UNDERSTAND: bool = false;
    fn write_properties(&self, properties: &mut PropertyWriter) -> Result<(), EncodeError> {
        properties.write(property(0), &self.name)?;
        properties.write(property(1), &self.asked_by)
    }
    fn read_properties(properties: &PropertyReader<'_>) -> Result<Self, ReadError> {
        Ok(Label { name: properties.read(property(0))?, asked_by: properties.read(property(1))? })
    }
}

/// `Label` as a later version declares it, with a property an earlier reader does not know.
#[derive(Debug, Clone, PartialEq)]
pub struct LabelWithColor {
    pub name: String,
    pub asked_by: Option<String>,
    pub color: String,
}

impl EnvelopeComponent for LabelWithColor {
    fn id() -> EntityId {
        Label::id()
    }
    const MUST_UNDERSTAND: bool = false;
    fn write_properties(&self, properties: &mut PropertyWriter) -> Result<(), EncodeError> {
        properties.write(property(0), &self.name)?;
        properties.write(property(1), &self.asked_by)?;
        properties.write(property(2), &self.color)
    }
    fn read_properties(properties: &PropertyReader<'_>) -> Result<Self, ReadError> {
        Ok(LabelWithColor {
            name: properties.read(property(0))?,
            asked_by: properties.read(property(1))?,
            color: properties.read(property(2))?,
        })
    }
}

/// The size of a label stock, in millimetres.
#[derive(Debug, Clone, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

impl EnvelopeComponent for Size {
    fn id() -> EntityId {
        EntityId::from_bytes([0x22; 32])
    }
    const MUST_UNDERSTAND: bool = false;
    fn write_properties(&self, properties: &mut PropertyWriter) -> Result<(), EncodeError> {
        properties.write(property(0), &self.width)?;
        properties.write(property(1), &self.height)
    }
    fn read_properties(properties: &PropertyReader<'_>) -> Result<Self, ReadError> {
        Ok(Size { width: properties.read(property(0))?, height: properties.read(property(1))? })
    }
}

/// A moment after which a receiver must not act, which a receiver that ignored it would overstep:
/// a component a receiver must understand.
#[derive(Debug, Clone, PartialEq)]
pub struct Deadline {
    pub until: i64,
}

impl EnvelopeComponent for Deadline {
    fn id() -> EntityId {
        EntityId::from_bytes([0x33; 32])
    }
    const MUST_UNDERSTAND: bool = true;
    fn write_properties(&self, properties: &mut PropertyWriter) -> Result<(), EncodeError> {
        properties.write(property(0), &self.until)
    }
    fn read_properties(properties: &PropertyReader<'_>) -> Result<Self, ReadError> {
        Ok(Deadline { until: properties.read(property(0))? })
    }
}

/// Another envelope, carried as its exact bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct Enclosed {
    pub envelope: Vec<u8>,
}

impl EnvelopeComponent for Enclosed {
    fn id() -> EntityId {
        EntityId::from_bytes([0x44; 32])
    }
    const MUST_UNDERSTAND: bool = false;
    fn write_properties(&self, properties: &mut PropertyWriter) -> Result<(), EncodeError> {
        properties.write(property(0), &self.envelope)
    }
    fn read_properties(properties: &PropertyReader<'_>) -> Result<Self, ReadError> {
        Ok(Enclosed { envelope: properties.read(property(0))? })
    }
}

/// A receiver's answer that it refused what it was sent: the job it answers, by the name its
/// sender gave it, and the components it did not understand, each by its id's text.
#[derive(Debug, Clone, PartialEq)]
pub struct Refusal {
    pub answering: String,
    pub not_understood: Json,
}

impl EnvelopeComponent for Refusal {
    fn id() -> EntityId {
        EntityId::from_bytes([0x77; 32])
    }
    const MUST_UNDERSTAND: bool = false;
    fn write_properties(&self, properties: &mut PropertyWriter) -> Result<(), EncodeError> {
        properties.write(property(0), &self.answering)?;
        properties.write(property(1), &self.not_understood)
    }
    fn read_properties(properties: &PropertyReader<'_>) -> Result<Self, ReadError> {
        Ok(Refusal { answering: properties.read(property(0))?, not_understood: properties.read(property(1))? })
    }
}

/// Many entities, as a listing carries them.
#[derive(Debug, Clone, PartialEq)]
pub struct Listing {
    pub entries: EntityRows,
}

impl EnvelopeComponent for Listing {
    fn id() -> EntityId {
        EntityId::from_bytes([0x55; 32])
    }
    const MUST_UNDERSTAND: bool = false;
    fn write_properties(&self, properties: &mut PropertyWriter) -> Result<(), EncodeError> {
        properties.write(property(0), &self.entries)
    }
    fn read_properties(properties: &PropertyReader<'_>) -> Result<Self, ReadError> {
        Ok(Listing { entries: properties.read(property(0))? })
    }
}
