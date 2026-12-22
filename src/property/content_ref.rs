//! `ContentRef`, the property type that names bytes kept apart from what refers to them.

use ankurah::{property::PropertyError, value::Value, Property};
use sha2::{Digest, Sha256};

/// Bytes kept apart from the component that refers to them, named by their SHA-256 and their
/// length: a print's document, which follows the stream that holds its request, for instance.
/// A signature over a stream that holds a `ContentRef` covers the bytes through their hash, once
/// the receiver has checked the bytes it read against the reference, as
/// `ContentRef::to(&bytes) == reference` does. Nothing in this crate reads the bytes.
///
/// It is a `binary` value of 40 bytes: the SHA-256, then the length as eight bytes, most
/// significant first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ContentRef {
    pub sha256: [u8; 32],
    pub length: u64,
}

/// The length of a `ContentRef`'s `binary` value.
const ENCODED_LEN: usize = 32 + 8;

impl ContentRef {
    /// The reference to `content`.
    pub fn to(content: &[u8]) -> Self {
        ContentRef { sha256: Sha256::digest(content).into(), length: content.len() as u64 }
    }
}

impl Property for ContentRef {
    const VALUE_TYPE: &'static str = "binary";

    fn into_value(&self) -> Result<Option<Value>, PropertyError> {
        Ok(Some(Value::Binary([&self.sha256[..], &self.length.to_be_bytes()].concat())))
    }

    fn from_value(value: Option<Value>) -> Result<Self, PropertyError> {
        match value {
            Some(Value::Binary(bytes)) if bytes.len() == ENCODED_LEN => {
                let (sha256, length) = bytes.split_at(32);
                let sha256 = sha256.try_into().expect("the first 32 of 40 bytes");
                Ok(ContentRef { sha256, length: u64::from_be_bytes(length.try_into().expect("the last 8 of 40 bytes")) })
            }
            Some(Value::Binary(bytes)) => Err(PropertyError::InvalidValue {
                value: format!("{} bytes", bytes.len()),
                ty: format!("ContentRef, which is {ENCODED_LEN} bytes"),
            }),
            Some(other) => Err(PropertyError::InvalidVariant { given: other, ty: "ContentRef".to_owned() }),
            None => Err(PropertyError::Missing),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_is_its_hash_then_its_length_most_significant_first() {
        let reference = ContentRef::to(b"abc");
        // SHA-256("abc"), the example of FIPS 180-2.
        let hash = hex::decode("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad").unwrap();
        assert_eq!(reference.sha256[..], hash[..]);
        assert_eq!(reference.length, 3);
        let Some(Value::Binary(bytes)) = reference.into_value().unwrap() else { panic!("a binary value") };
        assert_eq!(bytes, [&hash[..], &[0, 0, 0, 0, 0, 0, 0, 3]].concat());
        assert_eq!(ContentRef::from_value(Some(Value::Binary(bytes))).unwrap(), reference);
    }

    #[test]
    fn a_value_of_another_length_or_type_is_no_reference() {
        assert!(matches!(ContentRef::from_value(Some(Value::Binary(vec![0; 39]))), Err(PropertyError::InvalidValue { .. })));
        assert!(matches!(ContentRef::from_value(Some(Value::String("abc".into()))), Err(PropertyError::InvalidVariant { .. })));
        assert!(matches!(ContentRef::from_value(None), Err(PropertyError::Missing)));
    }
}
