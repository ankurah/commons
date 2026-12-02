//! The envelope: one entity's components as bytes, with the signatures of whoever vouches for them.
//!
//! ```text
//! envelope  = [ body, [ signature, ... ] ]
//! body      = [ entity id or null, [ component, ... ] ]     carried as one byte string
//! component = [ id, must-understand, { property id: value } ]
//! signature = [ scheme, key, signature ]
//! ```
//!
//! A component's id is the 32-byte entity id of its definition, and each of its properties is
//! keyed by the entity id of its definition. A key of any other form is refused, so that
//! it stays free for a later form. A value is one item, in the form its property's value type gives
//! it (`encoding::value`).
//!
//! Building writes the shortest heads, the components in the order of their ids and each one's
//! properties in the order of their ids, so that the same components make the same bytes
//! whoever sends them. Decoding takes keys in any order and heads and floats longer than they need
//! to be, and never writes the bytes anew.

mod signature;
#[cfg(test)]
mod tests;

use std::ops::Range;

use ankurah_core_types::EntityId;
use bytes::Bytes;

pub use signature::{EnvelopeSignature, Identity, Signature};

use crate::component::{EncodedComponent, EncodedProperty, WrittenComponent};
use crate::component_tuple::{self, ComponentTuple};
use crate::encoding::cbor;
use crate::encoding::structure::{twice, Walk, COMPONENT_ID, ENTITY_ID, MUST_UNDERSTAND, PROPERTY_ID};
use crate::{DecodeError, EncodeError, EnvelopeComponent, Limits, ReadError};

/// One entity's components as bytes, with every signature that came with them.
///
/// A receiver takes the components it understands with [`Envelope::get`], by tuple, as a typed
/// query takes views of an entity, and the rest stay in the envelope as they came. Decoding only
/// checks the form of the bytes: it never looks at a must-understand flag, never verifies a
/// signature, and never changes what [`Envelope::bytes`] gives back.
#[derive(Clone)]
pub struct Envelope {
    /// The envelope's bytes, exactly as built or received. Kept beside the body, which they hold,
    /// because decoding accepts heads written longer than they need to be, which writing the
    /// envelope anew around its body would not give back.
    bytes: Bytes,
    /// The body exactly as built or received. Signatures cover these bytes, and each property's
    /// value below is a window onto them, not a copy.
    body: Bytes,
    /// The entity these components are of, if the sender names one. It does not claim they are
    /// all of that entity's components. A message has none.
    entity_id: Option<EntityId>,
    /// The components, at most one of each kind, in the order they came.
    components: Vec<EncodedComponent>,
    /// Every signature that came with the body, checked or not.
    signatures: Vec<EnvelopeSignature>,
}

// Property values can contain credentials or other private payloads, including in unknown components.
impl std::fmt::Debug for Envelope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Envelope")
            .field("entity_id", &self.entity_id)
            .field("component_count", &self.components.len())
            .field("signature_count", &self.signatures.len())
            .finish()
    }
}

/// Why a signature was not added to an envelope.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the signature is not {signer}'s over this envelope's body")]
pub struct SignatureMismatch {
    pub signer: Identity,
}

const ENVELOPE: &str = "an envelope: an array of two, the body and then the signatures";
const BODY: &str = "the body: a byte string";
const SIGNATURES: &str = "an array of signatures";
const SIGNATURE: &str = "a signature: an array of three, the scheme, the key and the signature";
const SCHEME: &str = "a signature scheme: an unsigned integer";
const KEY: &str = "a signer's key: a byte string";
const SIGNATURE_BYTES: &str = "a signature: a byte string";
const BODY_ITEMS: &str = "a body: an array of two, the entity id or null, then the components";
const COMPONENTS: &str = "an array of components";
const COMPONENT: &str = "a component: an array of three, its id, whether a receiver must understand it, and its properties";
const PROPERTIES: &str = "a map from property id to value";

impl Envelope {
    /// An envelope of `components`, which names no entity, as a message's does.
    pub fn new<C: ComponentTuple>(components: C) -> Result<Self, EncodeError> {
        Self::build(None, &components)
    }

    /// An envelope of `components` of the entity `entity_id`, which need not be all its components.
    pub fn of<C: ComponentTuple>(entity_id: EntityId, components: C) -> Result<Self, EncodeError> {
        Self::build(Some(entity_id), &components)
    }

    fn build<C: ComponentTuple>(entity_id: Option<EntityId>, components: &C) -> Result<Self, EncodeError> {
        let written = component_tuple::written(components)?;
        let mut body = Vec::new();
        let values = write_body(&mut body, entity_id, &written);
        let (bytes, at) = frame(&body, &[]);
        let components = written
            .into_iter()
            .zip(values)
            .map(|(component, values)| EncodedComponent {
                id: component.id,
                must_understand: component.must_understand,
                properties: component
                    .properties
                    .iter()
                    .zip(values)
                    .map(|(&(property, _), value)| EncodedProperty { property, value: bytes.slice(at + value.start..at + value.end) })
                    .collect(),
            })
            .collect();
        Ok(Envelope { body: bytes.slice(at..at + body.len()), bytes, entity_id, components, signatures: Vec::new() })
    }

    /// Checks every item of `bytes` within `limits`, and reads the envelope they hold. Nothing is
    /// read from a component yet: one the receiver does not know is checked, then kept as it came.
    pub fn decode(bytes: Bytes, limits: &Limits) -> Result<Self, DecodeError> {
        let mut walk = Walk::new(&bytes, limits);
        walk.array(1, ENVELOPE, Some(2))?;
        let body = walk.byte_string(2, BODY)?;
        let (count, at) = walk.array(2, SIGNATURES, None)?;
        if count > limits.max_signatures as u64 {
            return Err(DecodeError::TooManySignatures { at, count, limit: limits.max_signatures });
        }
        // No list is sized by a count it was sent: each element read takes at least one byte.
        let mut signatures = Vec::new();
        for _ in 0..count {
            walk.array(3, SIGNATURE, Some(3))?;
            let (scheme, _) = walk.unsigned(4, SCHEME)?;
            let key = walk.byte_string(4, KEY)?;
            let signature = walk.byte_string(4, SIGNATURE_BYTES)?;
            signatures.push(EnvelopeSignature::new(scheme, bytes.slice(key), bytes.slice(signature)));
        }
        walk.finish()?;

        let mut walk = Walk::within(&bytes, body.clone(), limits, walk.counted());
        let (entity_id, components) = read_body(&mut walk, &bytes)?;
        walk.finish()?;
        Ok(Envelope { body: bytes.slice(body), bytes, entity_id, components, signatures })
    }

    /// The envelope's bytes, exactly as built or received, its signatures among them.
    pub fn bytes(&self) -> &Bytes {
        &self.bytes
    }

    /// The body's bytes, exactly as built or received: what every signature covers.
    pub fn body(&self) -> &Bytes {
        &self.body
    }

    /// The entity these components are of, if the sender names one.
    pub fn entity_id(&self) -> Option<EntityId> {
        self.entity_id
    }

    /// Reads what `C` names: one component, or a tuple of them, each required as `A` or optional as
    /// `Option<A>`, such as `(A, (B, C), Option<D>)`.
    ///
    /// This is where a reader honors must-understand. It refuses, naming every one of them, the
    /// components the sender flagged as must-understand that `C` does not name, and it refuses a
    /// component `C` requires that is absent.
    pub fn get<C: ComponentTuple>(&self) -> Result<C, ReadError> {
        component_tuple::read(self.components.as_slice())
    }

    /// Reads what `C` names as [`Envelope::get`] does, but leaves the sender's must-understand
    /// flags to the caller: beside what it read, it gives every component the sender flagged as
    /// must-understand that `C` does not name. A receiver that refuses the envelope for those
    /// components reads with this what it needs to answer, the request it refuses for instance, and
    /// names them in its refusal; a receiver that acts on the envelope reads it with `get`.
    pub fn get_and_not_understood<C: ComponentTuple>(&self) -> Result<(C, Vec<EntityId>), ReadError> {
        component_tuple::read_and_not_understood(self.components.as_slice())
    }

    /// Whether the envelope holds component `C`, which reads nothing and claims nothing about the
    /// components the reader understands.
    pub fn has<C: EnvelopeComponent>(&self) -> bool {
        component_tuple::holds::<C>(self.components.as_slice())
    }

    /// Every signature that came with the body, checked or not, in the order they came.
    pub fn signatures(&self) -> &[EnvelopeSignature] {
        &self.signatures
    }

    /// Whether `signer` signed this envelope's body. A signature that fails, or whose scheme this
    /// build does not know, counts as absent, and the signatures after it are still checked. A
    /// received envelope carries no more signatures than the receiver's
    /// [`Limits::max_signatures`], which bounds how many times this verifies the body.
    pub fn is_signed_by(&self, signer: &Identity) -> bool {
        // The signed bytes copy the body, so they are made only when some signature claims the signer.
        if !self.signatures.iter().any(|signature| signature.claims(signer)) {
            return false;
        }
        let signed = signature::signed_bytes(signer, &self.body);
        self.signatures.iter().any(|signature| signature.verifies(signer, &signed))
    }

    /// The bytes `signer` signs to vouch for this envelope's body.
    pub fn signed_bytes(&self, signer: &Identity) -> Vec<u8> {
        signature::signed_bytes(signer, &self.body)
    }

    /// Adds `signer`'s signature over the body, after the signatures the envelope holds, and writes
    /// the envelope's bytes anew around the same body. A signature that does not verify is refused.
    pub fn add_signature(&mut self, signer: &Identity, signature: &Signature) -> Result<(), SignatureMismatch> {
        if !signer.verify(&self.signed_bytes(signer), signature) {
            return Err(SignatureMismatch { signer: *signer });
        }
        self.signatures.push(EnvelopeSignature::by(signer, signature));
        self.bytes = frame(&self.body, &self.signatures).0;
        Ok(())
    }
}

/// The envelope's bytes around `body` and `signatures`, with where the body begins in them.
fn frame(body: &[u8], signatures: &[EnvelopeSignature]) -> (Bytes, usize) {
    let mut out = Vec::with_capacity(1 + 9 + body.len() + 9 + signatures.len() * (1 + 9 + 2 * 9 + 32 + 64));
    cbor::write_head(&mut out, cbor::ARRAY, 2);
    cbor::write_head(&mut out, cbor::BYTES, body.len() as u64);
    let at = out.len();
    out.extend_from_slice(body);
    cbor::write_head(&mut out, cbor::ARRAY, signatures.len() as u64);
    for signature in signatures {
        signature.write(&mut out);
    }
    (Bytes::from(out), at)
}

/// Appends the body of `written`, of the entity `entity_id`, and gives where each component's
/// property values lie in it.
fn write_body(out: &mut Vec<u8>, entity_id: Option<EntityId>, written: &[WrittenComponent]) -> Vec<Vec<Range<usize>>> {
    cbor::write_head(out, cbor::ARRAY, 2);
    match entity_id {
        Some(entity_id) => cbor::write_bytes(out, &entity_id.to_bytes()),
        None => out.push(cbor::NULL),
    }
    cbor::write_head(out, cbor::ARRAY, written.len() as u64);
    written
        .iter()
        .map(|component| {
            cbor::write_head(out, cbor::ARRAY, 3);
            cbor::write_bytes(out, &component.id.to_bytes());
            out.push(if component.must_understand { cbor::TRUE } else { cbor::FALSE });
            cbor::write_head(out, cbor::MAP, component.properties.len() as u64);
            component
                .properties
                .iter()
                .map(|(property, value)| {
                    cbor::write_bytes(out, &property.to_bytes());
                    let start = out.len();
                    out.extend_from_slice(value);
                    start..out.len()
                })
                .collect()
        })
        .collect()
}

/// Reads a body's entity id and components, each value a window onto `source`, the bytes `walk`
/// reads.
fn read_body(walk: &mut Walk<'_>, source: &Bytes) -> Result<(Option<EntityId>, Vec<EncodedComponent>), DecodeError> {
    walk.array(1, BODY_ITEMS, Some(2))?;
    let entity_id = walk.entity(2, ENTITY_ID)?;
    let (count, _) = walk.array(2, COMPONENTS, None)?;
    let mut components = Vec::new();
    let mut ids = Vec::new();
    for _ in 0..count {
        walk.array(3, COMPONENT, Some(3))?;
        let (id, at) = walk.id(4, COMPONENT_ID)?;
        let must_understand = walk.flag(4, MUST_UNDERSTAND)?;
        let mut properties = Vec::new();
        let mut property_ids = Vec::new();
        for _ in 0..walk.map(4, PROPERTIES)? {
            let (property, at) = walk.id(5, PROPERTY_ID)?;
            let value = walk.value(5)?;
            property_ids.push((property, at));
            properties.push(EncodedProperty { property, value: source.slice(value) });
        }
        if let Some((property, at)) = twice(&mut property_ids, |&identified| identified) {
            return Err(DecodeError::DuplicateProperty { component: id, property, at });
        }
        ids.push((id, at));
        components.push(EncodedComponent { id, must_understand, properties });
    }
    if let Some((component, at)) = twice(&mut ids, |&identified| identified) {
        return Err(DecodeError::DuplicateComponent { component, at });
    }
    Ok((entity_id, components))
}
