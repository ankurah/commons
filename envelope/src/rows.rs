//! Many entities' components as the value of one property, laid out as shapes and rows, so that a
//! thousand rows of one shape pay for their component ids and property ids once:
//!
//! ```text
//! value  = [ shapes, rows ]                                   carried as one byte string
//! shapes = [ [ [component id, must-understand, [property ids...]], ... ], ... ]
//! rows   = [ [ shape number, entity id or null, [values...] ], ... ]
//! ```
//!
//! A shape lists exactly the components and properties its rows hold, and a row's values follow
//! the shape's order. Building writes a shape's components in the order of their ids and their
//! properties in the order of their property ids; reading takes any order. Decoding keeps each shape
//! once, and each row only its own values, read through the shape it names. A row is not an
//! envelope and cannot be signed alone: whatever is signed travels as its own envelope's bytes.

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::ops::Range;

use ankurah_core::property::{Property, PropertyError};
use ankurah_core_types::{EntityId, Value};
use bytes::Bytes;

use crate::component::{HeldComponents, PropertyReader};
use crate::component_tuple::{self, ComponentTuple};
use crate::encoding::cbor;
use crate::encoding::structure::{twice, Walk, COMPONENT_ID, ENTITY_ID, MUST_UNDERSTAND, PROPERTY_ID};
use crate::{DecodeError, EncodeError, EnvelopeComponent, Limits, ReadError};

/// Many entities' components, as the value of one property: the devices of a listing, for
/// instance. It travels as one byte string, a `binary` value, which the envelope that holds it
/// checks as no more than a byte string; a reader checks its rows when it decodes them, within
/// limits of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityRows {
    /// `[shapes, rows]`, exactly as built or received.
    bytes: Bytes,
}

/// The rows of [`EntityRows`], every item of them checked, each shape decoded once for all the rows
/// that name it, to be read one row at a time.
//
// Rows are kept as they came: two may name one entity, and what that means is the reader's to
// decide.
#[derive(Debug, Clone)]
pub struct DecodedRows {
    /// `[shapes, rows]`, which every row's values are windows onto.
    bytes: Bytes,
    shapes: Vec<Shape>,
    rows: Vec<Row>,
    /// Every row's values, one row's after another's.
    values: Vec<Range<usize>>,
}

/// One entity's components, as a row of [`DecodedRows`] holds them: its own values, read through
/// the shape it shares with other rows.
#[derive(Debug, Clone, Copy)]
pub struct EntityRow<'r> {
    entity_id: Option<EntityId>,
    shape: &'r Shape,
    /// The row's values, in the order of its shape's components and their property ids.
    values: &'r [Range<usize>],
    bytes: &'r [u8],
}

/// [`EntityRows`] being built, one row after another.
#[derive(Debug, Default)]
pub struct EntityRowsBuilder {
    /// Each shape: its components, in the order of their ids.
    shapes: Vec<Vec<ShapeComponent>>,
    /// Each shape's number, by its components.
    numbered: HashMap<Vec<ShapeComponent>, usize>,
    rows: Vec<WrittenRow>,
}

/// A shape as decoded: its components, and how many values a row of it holds.
#[derive(Debug, Clone)]
struct Shape {
    components: Vec<ShapeComponent>,
    values: usize,
}

/// One component of a shape: its id, its must-understand flag and the entity ids of the properties
/// the shape's rows hold of it, in order.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ShapeComponent {
    id: EntityId,
    must_understand: bool,
    property_ids: Vec<EntityId>,
}

/// A row as decoded: the number of the shape it names, its entity, and where its values lie among
/// the values of all the rows.
#[derive(Debug, Clone)]
struct Row {
    shape: usize,
    entity_id: Option<EntityId>,
    values: Range<usize>,
}

#[derive(Debug)]
struct WrittenRow {
    shape: usize,
    entity_id: Option<EntityId>,
    values: Vec<Vec<u8>>,
}

const VALUE: &str = "entity rows: an array of two, the shapes and then the rows";
const SHAPES: &str = "an array of shapes";
const SHAPE: &str = "a shape: an array of its components";
const SHAPE_COMPONENT: &str = "a shape's component: an array of three, its id, whether a receiver must understand it, and its property ids";
const PROPERTY_IDS: &str = "an array of property ids";
const ROWS: &str = "an array of rows";
const ROW: &str = "a row: an array of three, its shape's number, the entity id or null, and its values";
const SHAPE_NUMBER: &str = "a shape's number: an unsigned integer";
const VALUES: &str = "an array of the row's values";

impl EntityRows {
    pub fn builder() -> EntityRowsBuilder {
        EntityRowsBuilder::default()
    }

    /// The rows' bytes, exactly as built or received.
    pub fn bytes(&self) -> &Bytes {
        &self.bytes
    }

    /// Checks every item of the rows within `limits`, and decodes each shape once for the rows that
    /// name it. Nothing is read from a component yet: one the reader does not know is checked, then
    /// kept as it came.
    ///
    /// A reader that takes a row looks through every component of its shape, so each row counts
    /// against `limits.max_items` as holding them, besides its own items: rows that share a shape
    /// cost a reader no more than the same components sent whole would.
    pub fn decode(&self, limits: &Limits) -> Result<DecodedRows, DecodeError> {
        let mut walk = Walk::new(&self.bytes, limits);
        walk.array(1, VALUE, Some(2))?;
        let mut shapes = Vec::new();
        for _ in 0..walk.array(2, SHAPES, None)?.0 {
            shapes.push(read_shape(&mut walk)?);
        }
        let mut rows = Vec::new();
        let mut values = Vec::new();
        for _ in 0..walk.array(2, ROWS, None)?.0 {
            let (_, at) = walk.array(3, ROW, Some(3))?;
            let (number, _) = walk.unsigned(4, SHAPE_NUMBER)?;
            let shape =
                usize::try_from(number).ok().filter(|&shape| shape < shapes.len()).ok_or(DecodeError::NoSuchShape { at, shape: number })?;
            walk.count_as_read(shapes[shape].components.len(), at)?;
            let entity_id = walk.entity(4, ENTITY_ID)?;
            let (found, _) = walk.array(4, VALUES, None)?;
            if found != shapes[shape].values as u64 {
                return Err(DecodeError::WrongValueCount { at, expected: shapes[shape].values, found });
            }
            let first = values.len();
            for _ in 0..found {
                values.push(walk.value(5)?);
            }
            rows.push(Row { shape, entity_id, values: first..values.len() });
        }
        walk.finish()?;
        Ok(DecodedRows { bytes: self.bytes.clone(), shapes, rows, values })
    }
}

/// Reads one shape, refusing one that holds a component twice or a component that lists a
/// property id twice.
fn read_shape(walk: &mut Walk<'_>) -> Result<Shape, DecodeError> {
    let mut components = Vec::new();
    let mut ids = Vec::new();
    for _ in 0..walk.array(3, SHAPE, None)?.0 {
        walk.array(4, SHAPE_COMPONENT, Some(3))?;
        let (id, at) = walk.id(5, COMPONENT_ID)?;
        let must_understand = walk.flag(5, MUST_UNDERSTAND)?;
        let mut property_ids = Vec::new();
        let mut placed = Vec::new();
        for _ in 0..walk.array(5, PROPERTY_IDS, None)?.0 {
            let (property, at) = walk.id(6, PROPERTY_ID)?;
            property_ids.push(property);
            placed.push((property, at));
        }
        if let Some((property, at)) = twice(&mut placed, |&identified| identified) {
            return Err(DecodeError::DuplicateProperty { component: id, property, at });
        }
        ids.push((id, at));
        components.push(ShapeComponent { id, must_understand, property_ids });
    }
    if let Some((component, at)) = twice(&mut ids, |&identified| identified) {
        return Err(DecodeError::DuplicateComponent { component, at });
    }
    let values = components.iter().map(|component| component.property_ids.len()).sum();
    Ok(Shape { components, values })
}

impl DecodedRows {
    /// How many rows there are.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Each row, in the order they came.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = EntityRow<'_>> + '_ {
        self.rows.iter().map(|row| EntityRow {
            entity_id: row.entity_id,
            shape: &self.shapes[row.shape],
            values: &self.values[row.values.clone()],
            bytes: &self.bytes,
        })
    }
}

impl EntityRow<'_> {
    /// The entity these components are of, if the sender names one.
    pub fn entity_id(&self) -> Option<EntityId> {
        self.entity_id
    }

    /// Reads what `C` names, as [`Envelope::get`](crate::Envelope::get) reads an envelope,
    /// honoring the must-understand flags of the row's shape.
    pub fn get<C: ComponentTuple>(&self) -> Result<C, ReadError> {
        component_tuple::read(self)
    }

    /// Whether the row holds component `C`.
    pub fn has<C: EnvelopeComponent>(&self) -> bool {
        component_tuple::holds::<C>(self)
    }
}

/// A row's components are its shape's, and each one's values lie among the row's own in the order
/// of the shape's components.
impl HeldComponents for EntityRow<'_> {
    fn components(&self) -> impl Iterator<Item = (EntityId, bool)> + '_ {
        self.shape.components.iter().map(|component| (component.id, component.must_understand))
    }

    fn properties(&self, id: EntityId) -> Option<PropertyReader<'_>> {
        let mut start = 0;
        for component in &self.shape.components {
            let end = start + component.property_ids.len();
            if component.id == id {
                return Some(PropertyReader::in_shape_order(id, &component.property_ids, &self.values[start..end], self.bytes));
            }
            start = end;
        }
        None
    }
}

impl EntityRowsBuilder {
    /// Adds a row of `components` of the entity `entity_id`, or of no entity it names, after the
    /// rows added before it.
    pub fn push<C: ComponentTuple>(&mut self, entity_id: Option<EntityId>, components: C) -> Result<&mut Self, EncodeError> {
        let written = component_tuple::written(&components)?;
        let shape: Vec<ShapeComponent> = written
            .iter()
            .map(|component| ShapeComponent {
                id: component.id,
                must_understand: component.must_understand,
                property_ids: component.properties.iter().map(|&(id, _)| id).collect(),
            })
            .collect();
        let next = self.shapes.len();
        let number = *self.numbered.entry(shape.clone()).or_insert(next);
        if number == next {
            self.shapes.push(shape);
        }
        let values = written.into_iter().flat_map(|component| component.properties.into_iter().map(|(_, value)| value)).collect();
        self.rows.push(WrittenRow { shape: number, entity_id, values });
        Ok(self)
    }

    pub fn build(&self) -> EntityRows {
        let mut out = Vec::new();
        cbor::write_head(&mut out, cbor::ARRAY, 2);
        cbor::write_head(&mut out, cbor::ARRAY, self.shapes.len() as u64);
        for shape in &self.shapes {
            cbor::write_head(&mut out, cbor::ARRAY, shape.len() as u64);
            for component in shape {
                cbor::write_head(&mut out, cbor::ARRAY, 3);
                cbor::write_bytes(&mut out, &component.id.to_bytes());
                out.push(if component.must_understand { cbor::TRUE } else { cbor::FALSE });
                cbor::write_head(&mut out, cbor::ARRAY, component.property_ids.len() as u64);
                for property in &component.property_ids {
                    cbor::write_bytes(&mut out, &property.to_bytes());
                }
            }
        }
        cbor::write_head(&mut out, cbor::ARRAY, self.rows.len() as u64);
        for row in &self.rows {
            cbor::write_head(&mut out, cbor::ARRAY, 3);
            cbor::write_head(&mut out, cbor::UNSIGNED, row.shape as u64);
            match row.entity_id {
                Some(entity_id) => cbor::write_bytes(&mut out, &entity_id.to_bytes()),
                None => out.push(cbor::NULL),
            }
            cbor::write_head(&mut out, cbor::ARRAY, row.values.len() as u64);
            for value in &row.values {
                out.extend_from_slice(value);
            }
        }
        EntityRows { bytes: Bytes::from(out) }
    }
}

/// A `binary` value: the rows' bytes, which a stored entity keeps as they are.
impl Property for EntityRows {
    const VALUE_TYPE: &'static str = "binary";

    fn into_value(&self) -> Result<Option<Value>, PropertyError> {
        Ok(Some(Value::Binary(self.bytes.to_vec())))
    }

    fn from_value(value: Option<Value>) -> Result<Self, PropertyError> {
        match value {
            Some(Value::Binary(bytes)) => Ok(EntityRows { bytes: Bytes::from(bytes) }),
            Some(other) => Err(PropertyError::InvalidVariant { given: other, ty: "EntityRows".to_owned() }),
            None => Err(PropertyError::Missing),
        }
    }
}
