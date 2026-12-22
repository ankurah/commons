//! A stand-in for the `Identity` of Ankurah's node-identity work, which the Ankurah release
//! this crate builds against lacks.

use std::{fmt, str::FromStr};

use ankurah::{property::PropertyError, value::Value, Property};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A public verifying key, of the signature scheme its variant names, so that a record
/// which names a key does not fix one scheme for good.
///
/// It is stored as Ankurah's byte specification encodes an identity: the variant's
/// number in four little-endian bytes, then the key. In text and in JSON it is the
/// scheme's name, a colon, and the key in unpadded URL-safe base64, such as `ed25519:`
/// and 43 characters. Both forms are those of Ankurah's own `Identity`, which takes
/// this type's place once it has landed.
///
/// It holds the key's bytes as given. Whether they are a usable key shows when a
/// signature is checked against it, which this crate does not do.
// TODO: Ankurah's `Identity`, once the node-identity work has landed.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Identity {
    /// An ed25519 verifying key in its 32-byte compressed encoding.
    Ed25519([u8; 32]),
}

/// The scheme an ed25519 key names in its text form.
const ED25519: &str = "ed25519";
/// The number of the `Ed25519` variant in the stored form.
const ED25519_VARIANT: u32 = 0;

/// Why text or stored bytes are no identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvalidIdentity {
    /// The text names no scheme before a `:`.
    MissingScheme,
    /// The scheme, or the stored variant's number, is none this build knows.
    UnknownScheme(String),
    /// The key is not unpadded URL-safe base64.
    InvalidBase64,
    /// The stored bytes are too few to hold a variant's number, or the key is not of
    /// its scheme's length.
    InvalidLength,
}

impl fmt::Display for InvalidIdentity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InvalidIdentity::MissingScheme => f.write_str("an identity names its scheme before a `:`"),
            InvalidIdentity::UnknownScheme(scheme) => write!(f, "unknown identity scheme `{scheme}`"),
            InvalidIdentity::InvalidBase64 => f.write_str("an identity's key is unpadded URL-safe base64"),
            InvalidIdentity::InvalidLength => f.write_str("an identity's key is not of its scheme's length"),
        }
    }
}

impl std::error::Error for InvalidIdentity {}

impl Identity {
    /// The stored form: the variant's number, then the key.
    fn to_stored(self) -> Vec<u8> {
        match self {
            Identity::Ed25519(key) => [ED25519_VARIANT.to_le_bytes().as_slice(), key.as_slice()].concat(),
        }
    }

    fn from_stored(bytes: &[u8]) -> Result<Self, InvalidIdentity> {
        let (variant, key) = bytes.split_first_chunk::<4>().ok_or(InvalidIdentity::InvalidLength)?;
        match u32::from_le_bytes(*variant) {
            ED25519_VARIANT => Ok(Identity::Ed25519(key.try_into().map_err(|_| InvalidIdentity::InvalidLength)?)),
            unknown => Err(InvalidIdentity::UnknownScheme(unknown.to_string())),
        }
    }
}

impl fmt::Display for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Identity::Ed25519(key) => write!(f, "{ED25519}:{}", URL_SAFE_NO_PAD.encode(key)),
        }
    }
}

// As its text, which is how a person tells one key from another.
impl fmt::Debug for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl FromStr for Identity {
    type Err = InvalidIdentity;

    fn from_str(text: &str) -> Result<Self, InvalidIdentity> {
        match text.split_once(':').ok_or(InvalidIdentity::MissingScheme)? {
            (ED25519, key) => {
                let key = URL_SAFE_NO_PAD.decode(key).map_err(|_| InvalidIdentity::InvalidBase64)?;
                Ok(Identity::Ed25519(key.try_into().map_err(|_| InvalidIdentity::InvalidLength)?))
            }
            (scheme, _) => Err(InvalidIdentity::UnknownScheme(scheme.to_owned())),
        }
    }
}

/// The form a serializer that is not for people writes: the enum as it stands, which
/// bincode writes as the stored form.
#[derive(Serialize, Deserialize)]
enum IdentityBinary {
    Ed25519([u8; 32]),
}

impl Serialize for Identity {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            serializer.collect_str(self)
        } else {
            match *self {
                Identity::Ed25519(key) => IdentityBinary::Ed25519(key).serialize(serializer),
            }
        }
    }
}

impl<'de> Deserialize<'de> for Identity {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if deserializer.is_human_readable() {
            String::deserialize(deserializer)?.parse().map_err(serde::de::Error::custom)
        } else {
            match IdentityBinary::deserialize(deserializer)? {
                IdentityBinary::Ed25519(key) => Ok(Identity::Ed25519(key)),
            }
        }
    }
}

impl Property for Identity {
    const VALUE_TYPE: &'static str = "binary";

    fn into_value(&self) -> Result<Option<Value>, PropertyError> {
        Ok(Some(Value::Binary(self.to_stored())))
    }

    fn from_value(value: Option<Value>) -> Result<Self, PropertyError> {
        match value {
            Some(Value::Binary(bytes)) => Identity::from_stored(&bytes)
                .map_err(|error| PropertyError::InvalidValue { value: error.to_string(), ty: "Identity".to_owned() }),
            Some(other) => Err(PropertyError::InvalidVariant { given: other, ty: "Identity".to_owned() }),
            None => Err(PropertyError::Missing),
        }
    }
}

#[cfg(feature = "envelope")]
impl From<Identity> for crate::envelope::Identity {
    fn from(identity: Identity) -> Self {
        match identity {
            Identity::Ed25519(key) => Self::Ed25519(key),
        }
    }
}

#[cfg(feature = "envelope")]
impl From<crate::envelope::Identity> for Identity {
    fn from(identity: crate::envelope::Identity) -> Self {
        match identity {
            crate::envelope::Identity::Ed25519(key) => Self::Ed25519(key),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const KEY: [u8; 32] = [7; 32];

    // The bytes are Ankurah's own for an identity, so that a record written with this
    // type reads with Ankurah's once it has landed.
    #[test]
    fn an_identity_is_stored_as_its_variants_number_and_its_key() {
        let identity = Identity::Ed25519(KEY);
        let stored = [[0, 0, 0, 0].as_slice(), KEY.as_slice()].concat();
        assert_eq!(identity.into_value().unwrap(), Some(Value::Binary(stored.clone())));
        assert_eq!(Identity::from_value(Some(Value::Binary(stored))).unwrap(), identity);
    }

    #[test]
    fn an_identity_is_its_scheme_and_key_in_text_and_in_json() {
        let identity = Identity::Ed25519(KEY);
        let text = format!("ed25519:{}", URL_SAFE_NO_PAD.encode(KEY));
        assert_eq!(identity.to_string(), text);
        assert_eq!(text.parse::<Identity>().unwrap(), identity);
        assert_eq!(serde_json::to_value(identity).unwrap(), json!(text));
        assert_eq!(serde_json::from_value::<Identity>(json!(text)).unwrap(), identity);
    }

    #[test]
    fn stored_bytes_that_are_no_identity_are_refused() {
        let stored = Identity::Ed25519(KEY).to_stored();
        let unknown_variant = [[1, 0, 0, 0].as_slice(), KEY.as_slice()].concat();
        for (bytes, why) in [
            (&stored[..35], InvalidIdentity::InvalidLength),
            (&[stored.as_slice(), &[0]].concat()[..], InvalidIdentity::InvalidLength),
            (&stored[..3], InvalidIdentity::InvalidLength),
            (&unknown_variant[..], InvalidIdentity::UnknownScheme("1".to_owned())),
        ] {
            assert_eq!(Identity::from_stored(bytes), Err(why), "{bytes:?}");
            assert!(matches!(Identity::from_value(Some(Value::Binary(bytes.to_vec()))), Err(PropertyError::InvalidValue { .. })));
        }
        assert!(matches!(Identity::from_value(None), Err(PropertyError::Missing)));
        assert!(matches!(Identity::from_value(Some(Value::String("a key".into()))), Err(PropertyError::InvalidVariant { .. })));
    }

    #[test]
    fn text_that_is_no_identity_is_refused() {
        let key = URL_SAFE_NO_PAD.encode(KEY);
        for (text, why) in [
            (key.clone(), InvalidIdentity::MissingScheme),
            (format!("rsa:{key}"), InvalidIdentity::UnknownScheme("rsa".to_owned())),
            ("ed25519:not base64!".to_owned(), InvalidIdentity::InvalidBase64),
            (format!("ed25519:{}", URL_SAFE_NO_PAD.encode([7; 31])), InvalidIdentity::InvalidLength),
        ] {
            assert_eq!(text.parse::<Identity>(), Err(why), "{text}");
            assert!(serde_json::from_value::<Identity>(json!(text)).is_err(), "{text}");
        }
    }
}
