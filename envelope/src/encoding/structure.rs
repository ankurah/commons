//! The one pass that checks every item of received bytes before anything is read from them, the
//! items of components the receiver does not know among them, so that bytes one reader accepts no
//! other refuses for their form: the items `cbor` reads, with no map that holds a key twice and no
//! map key that is an array or a map, within the receiver's limits. Keys may come in any order, and
//! heads and floats may be longer than they need to be. Each item takes at least one byte of what
//! remains and is counted, so a declared length or count sets no memory aside.
//!
//! The envelope and the value that carries many entities lay their items out each in its own way;
//! each walks its layout with the steps here.

use std::ops::Range;

use ankurah_core_types::EntityId;

use super::cbor::{Item, Reader};

#[cfg(test)]
mod tests;

/// How much a receiver reads before it refuses what it was sent, against a sender that would make
/// it spend memory, stack or time. Whatever carries the bytes bounds their length before they are
/// read; these bound what that length holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// How deeply items may nest, the outermost array counting as the first level. An envelope's
    /// body takes four levels down to a property's value, so a value nests within what remains. The
    /// check takes one frame of the stack per level, so this bounds the stack too.
    pub max_depth: usize,
    /// How many items may be read in all, every key, value and element counting as one. A row of
    /// entity rows counts as well each component of the shape it names, which a reader of the row
    /// looks through.
    pub max_items: usize,
    /// How many signatures an envelope may carry. Asking whether a key signed an envelope verifies
    /// its body once for each signature that claims the key until one holds, so this bounds that
    /// work; decoding refuses an envelope that carries more before it reads any of them.
    pub max_signatures: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits { max_depth: 32, max_items: 65_536, max_signatures: 16 }
    }
}

/// Why bytes do not hold what a receiver takes, found before anything is read from them. Every
/// error says at which byte the trouble lies.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DecodeError {
    #[error("the bytes end inside the item that begins at byte {at}")]
    Truncated { at: usize },
    #[error("bytes follow the end, at byte {at}")]
    TrailingBytes { at: usize },
    #[error("the item at byte {at} is {found}, where {expected} stands")]
    WrongItem { at: usize, expected: &'static str, found: &'static str },
    #[error("the item at byte {at} is {what}, which no envelope holds")]
    Excluded { at: usize, what: &'static str },
    #[error("the text string at byte {at} is not UTF-8")]
    NotUtf8 { at: usize },
    #[error("the item at byte {at} nests deeper than {limit} levels")]
    TooDeep { at: usize, limit: usize },
    #[error("the item at byte {at} takes the count past the {limit} items a receiver reads")]
    TooManyItems { at: usize, limit: usize },
    #[error("the array at byte {at} holds {count} signatures, more than the {limit} a receiver checks")]
    TooManySignatures { at: usize, count: u64, limit: usize },
    #[error("component {component} is held twice, the second time at byte {at}")]
    DuplicateComponent { component: EntityId, at: usize },
    #[error("component {component} holds property {property} twice, the second time at byte {at}")]
    DuplicateProperty { component: EntityId, property: EntityId, at: usize },
    #[error("a map holds a key twice, the second time at byte {at}")]
    DuplicateKey { at: usize },
    #[error("the row at byte {at} names shape {shape}, and there is no such shape")]
    NoSuchShape { at: usize, shape: u64 },
    #[error("the row at byte {at} holds {found} values, where its shape names {expected} properties")]
    WrongValueCount { at: usize, expected: usize, found: u64 },
}

/// What stands where the layouts of an envelope's body and of entity rows put the same kind of item,
/// named in an error that finds something else there.
pub(crate) const COMPONENT_ID: &str = "a component's id: a byte string of 32 bytes";
pub(crate) const MUST_UNDERSTAND: &str = "whether a receiver must understand the component: true or false";
pub(crate) const PROPERTY_ID: &str = "a property's id: a byte string of 32 bytes";
pub(crate) const ENTITY_ID: &str = "an entity id, a byte string of 32 bytes, or null";

/// The steps of the one pass over received bytes: each reads one item at a depth, counts it
/// against the limits, and refuses an item other than the one the layout puts there, naming what
/// stands there.
pub(crate) struct Walk<'b> {
    reader: Reader<'b>,
    limits: Limits,
    items: usize,
}

impl<'b> Walk<'b> {
    pub(crate) fn new(bytes: &'b [u8], limits: &Limits) -> Self {
        Walk { reader: Reader::new(bytes), limits: *limits, items: 0 }
    }

    /// Walks the CBOR that `range` of `bytes` holds, as the content of a byte string, counting on
    /// from the `counted` items an earlier walk read, so that the limits bound both together.
    pub(crate) fn within(bytes: &'b [u8], range: Range<usize>, limits: &Limits, counted: usize) -> Self {
        Walk { reader: Reader::within(bytes, range), limits: *limits, items: counted }
    }

    /// How many items have been read.
    pub(crate) fn counted(&self) -> usize {
        self.items
    }

    /// Refuses bytes left over once the layout is read.
    pub(crate) fn finish(&self) -> Result<(), DecodeError> {
        match self.reader.at_end() {
            true => Ok(()),
            false => Err(DecodeError::TrailingBytes { at: self.reader.position() }),
        }
    }

    /// Counts `items` more against the limits, for what begins at `at`: an item read, or a row of
    /// entity rows, which holds each component of the shape it names.
    pub(crate) fn count_as_read(&mut self, items: usize, at: usize) -> Result<(), DecodeError> {
        self.items = self.items.saturating_add(items);
        if self.items > self.limits.max_items {
            return Err(DecodeError::TooManyItems { at, limit: self.limits.max_items });
        }
        Ok(())
    }

    /// Reads the next item, at `depth`, and counts it against the limits.
    fn next(&mut self, depth: usize) -> Result<(usize, Item<'b>), DecodeError> {
        let at = self.reader.position();
        if depth > self.limits.max_depth {
            return Err(DecodeError::TooDeep { at, limit: self.limits.max_depth });
        }
        self.count_as_read(1, at)?;
        Ok((at, self.reader.item()?))
    }

    /// Reads the head of an array the layout puts here, of `len` elements when it says, and gives
    /// its length with where it begins.
    pub(crate) fn array(&mut self, depth: usize, expected: &'static str, len: Option<u64>) -> Result<(u64, usize), DecodeError> {
        match self.next(depth)? {
            (at, Item::Array(found)) if len.is_some_and(|len| len != found) => {
                Err(DecodeError::WrongItem { at, expected, found: "an array of another length" })
            }
            (at, Item::Array(found)) => Ok((found, at)),
            (at, other) => Err(DecodeError::WrongItem { at, expected, found: other.kind() }),
        }
    }

    pub(crate) fn map(&mut self, depth: usize, expected: &'static str) -> Result<u64, DecodeError> {
        match self.next(depth)? {
            (_, Item::Map(pairs)) => Ok(pairs),
            (at, other) => Err(DecodeError::WrongItem { at, expected, found: other.kind() }),
        }
    }

    /// Reads a component's id, a byte string of 32 bytes, and gives it with where it begins.
    pub(crate) fn id(&mut self, depth: usize, expected: &'static str) -> Result<(EntityId, usize), DecodeError> {
        match self.next(depth)? {
            (at, Item::Bytes(bytes, _)) => match <[u8; 32]>::try_from(bytes) {
                Ok(id) => Ok((EntityId::from_bytes(id), at)),
                Err(_) => Err(DecodeError::WrongItem { at, expected, found: "a byte string of another length" }),
            },
            (at, other) => Err(DecodeError::WrongItem { at, expected, found: other.kind() }),
        }
    }

    /// Reads an entity's id, or the null of a sender that names none.
    pub(crate) fn entity(&mut self, depth: usize, expected: &'static str) -> Result<Option<EntityId>, DecodeError> {
        match self.next(depth)? {
            (_, Item::Null) => Ok(None),
            (at, Item::Bytes(bytes, _)) => match <[u8; 32]>::try_from(bytes) {
                Ok(id) => Ok(Some(EntityId::from_bytes(id))),
                Err(_) => Err(DecodeError::WrongItem { at, expected, found: "a byte string of another length" }),
            },
            (at, other) => Err(DecodeError::WrongItem { at, expected, found: other.kind() }),
        }
    }

    /// Reads an unsigned integer, and gives it with where it begins.
    pub(crate) fn unsigned(&mut self, depth: usize, expected: &'static str) -> Result<(u64, usize), DecodeError> {
        match self.next(depth)? {
            (at, Item::Integer(number)) => match u64::try_from(number) {
                Ok(number) => Ok((number, at)),
                Err(_) => Err(DecodeError::WrongItem { at, expected, found: "a negative integer" }),
            },
            (at, other) => Err(DecodeError::WrongItem { at, expected, found: other.kind() }),
        }
    }

    pub(crate) fn flag(&mut self, depth: usize, expected: &'static str) -> Result<bool, DecodeError> {
        match self.next(depth)? {
            (_, Item::Bool(flag)) => Ok(flag),
            (at, other) => Err(DecodeError::WrongItem { at, expected, found: other.kind() }),
        }
    }

    /// Reads a byte string, and gives where its content lies.
    pub(crate) fn byte_string(&mut self, depth: usize, expected: &'static str) -> Result<Range<usize>, DecodeError> {
        match self.next(depth)? {
            (_, Item::Bytes(_, content)) => Ok(content),
            (at, other) => Err(DecodeError::WrongItem { at, expected, found: other.kind() }),
        }
    }

    /// Walks one value at `depth`, and every item it holds, and gives where it lies.
    pub(crate) fn value(&mut self, depth: usize) -> Result<Range<usize>, DecodeError> {
        let start = self.reader.position();
        self.walk_value(depth)?;
        Ok(start..self.reader.position())
    }

    fn walk_value(&mut self, depth: usize) -> Result<(), DecodeError> {
        match self.next(depth)?.1 {
            Item::Array(len) => {
                for _ in 0..len {
                    self.walk_value(depth + 1)?;
                }
            }
            Item::Map(pairs) => {
                let mut keys = Vec::new();
                for _ in 0..pairs {
                    let (at, key) = self.next(depth + 1)?;
                    let key = match key {
                        Item::Integer(number) => Key::Integer(number),
                        Item::Float(number) => Key::Float(number.to_bits()),
                        Item::Bytes(bytes, _) => Key::Bytes(bytes),
                        Item::Text(text) => Key::Text(text),
                        Item::Bool(truth) => Key::Bool(truth),
                        Item::Null => Key::Null,
                        Item::Array(_) | Item::Map(_) => {
                            return Err(DecodeError::Excluded { at, what: "a map key that is an array or a map" })
                        }
                    };
                    keys.push((key, at));
                    self.walk_value(depth + 1)?;
                }
                if let Some((_, at)) = twice(&mut keys, |&key| key) {
                    return Err(DecodeError::DuplicateKey { at });
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// A map key, compared for a key held twice by the value it names rather than the bytes it takes:
/// an integer in a longer head, or a float in a wider one, is the same key.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Key<'b> {
    Integer(i128),
    Float(u64),
    Bytes(&'b [u8]),
    Text(&'b str),
    Bool(bool),
    Null,
}

/// Sorts `entries` by their keys, each given with where the entry begins by `keyed`, and gives a
/// key two entries share, with where the later one begins.
pub(crate) fn twice<T, K: Ord + Copy>(entries: &mut [T], keyed: impl Fn(&T) -> (K, usize)) -> Option<(K, usize)> {
    entries.sort_by_key(&keyed);
    entries.windows(2).map(|pair| (keyed(&pair[0]).0, keyed(&pair[1]))).find(|(first, second)| *first == second.0).map(|(_, second)| second)
}
