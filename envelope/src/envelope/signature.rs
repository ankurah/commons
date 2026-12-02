//! Signatures over an envelope's body: who vouches for its components. Each signature is
//! independent of the others, over the same body, so adding or removing one never disturbs
//! another, and nothing takes meaning from a signature's absence.
//!
//! A signer signs the domain tag `ankurah.envelope.v1`, written as one length byte and then its
//! ASCII bytes, as Ankurah's byte specification writes every domain tag; then its identity, as
//! that specification writes an identity: the index of its scheme's variant as four bytes, least
//! significant first, then its key, whose length the variant fixes; then the body's bytes.
//!
//! The scheme decides the algorithm. Scheme 0 is Ed25519, verified strictly: the rule of Ankurah's
//! byte specification, which `ed25519-dalek`'s `verify_strict` checks, with the key's own encoding
//! checked as well.
//!
//! `Identity` and `Signature` follow the types of the same names, and their rule of verification,
//! that Ankurah's node identity work brings to `ankurah-proto`.
// TODO: when Ankurah's node identity lands, its `Identity` and `Signature` replace these, and what
// the envelope needs of them stays in the functions here.

use std::fmt;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use bytes::Bytes;

use crate::encoding::cbor;

#[cfg(test)]
mod tests;

/// The domain tag that opens the bytes a signer signs, as one length byte and then its ASCII.
const ENVELOPE_TAG: &[u8] = b"\x13ankurah.envelope.v1";

/// The number by which an envelope names the Ed25519 scheme.
const ED25519: u64 = 0;

/// The index of the Ed25519 variant of an identity, as Ankurah's byte specification writes one.
const IDENTITY_ED25519: u32 = 0;

/// A public verifying key, of the signature scheme its variant names: whoever vouches for an
/// envelope by signing it.
#[derive(PartialEq, Eq, Hash, Clone, Copy, Ord, PartialOrd)]
pub enum Identity {
    /// An Ed25519 verifying key in its 32-byte compressed encoding.
    Ed25519([u8; 32]),
}

/// A signature by an [`Identity`], in the identity's scheme.
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Signature {
    /// A 64-byte Ed25519 signature.
    Ed25519([u8; 64]),
}

impl Identity {
    /// Whether `signature` is this identity's signature over `message`, by the rule of Ankurah's
    /// byte specification for verifying a signature.
    pub fn verify(&self, message: &[u8], signature: &Signature) -> bool {
        match (self, signature) {
            (Self::Ed25519(key), Signature::Ed25519(signature)) => {
                // Any crate in a build can enable ed25519-dalek's `legacy_compatibility`, which weakens the library's own check of S.
                ed25519_scalar_below_group_order(signature)
                    && strict_ed25519_key(key)
                        .is_some_and(|key| key.verify_strict(message, &ed25519_dalek::Signature::from_bytes(signature)).is_ok())
            }
        }
    }
}

/// The number by which an envelope names `signer`'s scheme, and `signer`'s key, as an envelope
/// carries them.
fn scheme_and_key(signer: &Identity) -> (u64, &[u8]) {
    match signer {
        Identity::Ed25519(key) => (ED25519, key),
    }
}

/// The bytes `signer` signs to vouch for `body`.
pub(crate) fn signed_bytes(signer: &Identity, body: &[u8]) -> Vec<u8> {
    let mut signed = Vec::with_capacity(ENVELOPE_TAG.len() + 4 + 32 + body.len());
    signed.extend_from_slice(ENVELOPE_TAG);
    match signer {
        Identity::Ed25519(key) => {
            signed.extend_from_slice(&IDENTITY_ED25519.to_le_bytes());
            signed.extend_from_slice(key);
        }
    }
    signed.extend_from_slice(body);
    signed
}

/// One signature an envelope carries, checked or not: its scheme, by number, the signer's key and
/// the signature, each as it came. One whose scheme this build does not know is kept and passed
/// on, and counts as absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvelopeSignature {
    /// The signature scheme, by number. One this build does not know is kept and passed on.
    scheme: u64,
    key: Bytes,
    signature: Bytes,
}

impl EnvelopeSignature {
    pub(crate) fn new(scheme: u64, key: Bytes, signature: Bytes) -> Self {
        EnvelopeSignature { scheme, key, signature }
    }

    pub(crate) fn by(signer: &Identity, signature: &Signature) -> Self {
        let (scheme, key) = scheme_and_key(signer);
        let signature = match signature {
            Signature::Ed25519(signature) => Bytes::copy_from_slice(signature),
        };
        EnvelopeSignature { scheme, key: Bytes::copy_from_slice(key), signature }
    }

    /// The signature scheme, by number.
    pub fn scheme(&self) -> u64 {
        self.scheme
    }

    /// The signer's key, as it came.
    pub fn key(&self) -> &Bytes {
        &self.key
    }

    /// The signature, as it came.
    pub fn signature(&self) -> &Bytes {
        &self.signature
    }

    /// Whether this claims to be `signer`'s signature, which says nothing about whether it is.
    pub(crate) fn claims(&self, signer: &Identity) -> bool {
        (self.scheme, self.key.as_ref()) == scheme_and_key(signer)
    }

    /// Whether this is `signer`'s signature over `signed`, the bytes `signer` signs. A signature
    /// in a scheme this build does not know, or whose bytes are no signature of its scheme, is
    /// none.
    pub(crate) fn verifies(&self, signer: &Identity, signed: &[u8]) -> bool {
        let signature = match self.scheme {
            ED25519 => <[u8; 64]>::try_from(self.signature.as_ref()).ok().map(Signature::Ed25519),
            _ => None,
        };
        self.claims(signer) && signature.is_some_and(|signature| signer.verify(signed, &signature))
    }

    /// Appends the signature as an envelope carries it: `[scheme, key, signature]`.
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        cbor::write_head(out, cbor::ARRAY, 3);
        cbor::write_head(out, cbor::UNSIGNED, self.scheme);
        cbor::write_bytes(out, &self.key);
        cbor::write_bytes(out, &self.signature);
    }
}

/// The order of the Ed25519 group, L = 2^252 + 27742317777372353535851937790883648493, little-endian.
const ED25519_GROUP_ORDER: [u8; 32] = [
    0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde, 0x14, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10,
];

/// Whether an Ed25519 signature's `S`, its last 32 bytes read as a little-endian integer, is below the group order.
fn ed25519_scalar_below_group_order(signature: &[u8; 64]) -> bool {
    signature[32..].iter().rev().cmp(ED25519_GROUP_ORDER.iter().rev()).is_lt()
}

/// The Ed25519 key `bytes` encode, if they are its canonical encoding and it is not weak.
fn strict_ed25519_key(bytes: &[u8; 32]) -> Option<ed25519_dalek::VerifyingKey> {
    let key = ed25519_dalek::VerifyingKey::from_bytes(bytes).ok()?;
    // `from_bytes` accepts a non-canonical encoding and keeps the input bytes, so re-encode the point.
    (key.to_edwards().compress().to_bytes() == *bytes && !key.is_weak()).then_some(key)
}

/// The text form, the scheme's name, `:`, then the key in unpadded URL-safe base64, as Ankurah's
/// node identity prints an identity.
impl fmt::Display for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ed25519(key) => write!(f, "ed25519:{}", URL_SAFE_NO_PAD.encode(key)),
        }
    }
}

impl fmt::Debug for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Display for Signature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ed25519(signature) => write!(f, "ed25519:{}", URL_SAFE_NO_PAD.encode(signature)),
        }
    }
}

impl fmt::Debug for Signature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
