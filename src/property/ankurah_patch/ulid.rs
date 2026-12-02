//! A ULID property until Ankurah supports `ulid::Ulid` directly.

use ankurah::{property::PropertyError, value::Value, Property};
use serde::{Deserialize, Serialize};

/// A standard ULID, stored as its 16 bytes in most-significant-byte order.
/// Conversions preserve the underlying ULID; this adds only Ankurah's property support.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Ulid(pub ulid::Ulid);

impl Ulid {
    pub fn new() -> Self {
        Self(ulid::Ulid::new())
    }
    pub fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(ulid::Ulid::from_bytes(bytes))
    }
    pub fn to_bytes(self) -> [u8; 16] {
        self.0.to_bytes()
    }
}

impl From<ulid::Ulid> for Ulid {
    fn from(value: ulid::Ulid) -> Self {
        Self(value)
    }
}

impl From<Ulid> for ulid::Ulid {
    fn from(value: Ulid) -> Self {
        value.0
    }
}

impl std::fmt::Display for Ulid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::str::FromStr for Ulid {
    type Err = ulid::DecodeError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}

impl Property for Ulid {
    const VALUE_TYPE: &'static str = "binary";

    fn into_value(&self) -> Result<Option<Value>, PropertyError> {
        Ok(Some(Value::Binary(self.to_bytes().to_vec())))
    }

    fn from_value(value: Option<Value>) -> Result<Self, PropertyError> {
        match value {
            Some(Value::Binary(bytes)) => {
                let value = bytes.as_slice().try_into().map_err(|_| PropertyError::InvalidValue {
                    value: format!("{} bytes; a ULID has 16", bytes.len()),
                    ty: "Ulid".to_owned(),
                })?;
                Ok(Self::from_bytes(value))
            }
            Some(other) => Err(PropertyError::InvalidVariant { given: other, ty: "Ulid".to_owned() }),
            None => Err(PropertyError::Missing),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ulid_property_preserves_standard_bytes_and_rejects_wrong_lengths() {
        let bytes = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
        let id = Ulid::from(ulid::Ulid::from_bytes(bytes));
        assert_eq!(id.into_value().unwrap(), Some(Value::Binary(bytes.to_vec())));
        assert_eq!(Ulid::from_value(id.into_value().unwrap()).unwrap(), id);
        assert_eq!(ulid::Ulid::from(id).to_bytes(), bytes);
        for len in [0, 15, 17] {
            assert!(Ulid::from_value(Some(Value::Binary(vec![0; len]))).is_err());
        }
        assert!(Ulid::from_value(None).is_err());
    }
}
