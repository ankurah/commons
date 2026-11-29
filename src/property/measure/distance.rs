//! A nonnegative length or distance, stored as metres.

use ankurah::{property::PropertyError, value::Value, Property};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A finite, nonnegative distance in metres, stored as an `f64` so queries
/// compare distances numerically. Components can use this type for lengths,
/// widths, heights, or distances travelled.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Distance(f64);

impl Distance {
    /// Accepts zero and positive finite values; rejects negative values, NaN,
    /// and infinities.
    pub fn from_meters(meters: f64) -> Result<Self, InvalidDistance> {
        if meters.is_finite() && meters >= 0.0 {
            Ok(Distance(meters))
        } else {
            Err(InvalidDistance { meters })
        }
    }

    pub fn meters(self) -> f64 {
        self.0
    }
}

/// A distance input that is negative or non-finite.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InvalidDistance {
    pub meters: f64,
}

impl std::fmt::Display for InvalidDistance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "distance must be finite and nonnegative, got {} metres", self.meters)
    }
}

impl std::error::Error for InvalidDistance {}

impl Serialize for Distance {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_f64(self.0)
    }
}

impl<'de> Deserialize<'de> for Distance {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Distance::from_meters(f64::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

impl Property for Distance {
    const VALUE_TYPE: &'static str = "f64";

    fn into_value(&self) -> Result<Option<Value>, PropertyError> {
        Ok(Some(Value::F64(self.0)))
    }

    fn from_value(value: Option<Value>) -> Result<Self, PropertyError> {
        match value {
            Some(Value::F64(meters)) => Distance::from_meters(meters)
                .map_err(|error| PropertyError::InvalidValue { value: error.meters.to_string(), ty: "Distance".to_owned() }),
            Some(other) => Err(PropertyError::InvalidVariant { given: other, ty: "Distance".to_owned() }),
            None => Err(PropertyError::Missing),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_distance_is_stored_as_its_metres() {
        let width = Distance::from_meters(0.1016).unwrap();
        assert_eq!(width.into_value().unwrap(), Some(Value::F64(0.1016)));
        assert_eq!(Distance::from_value(Some(Value::F64(0.1016))).unwrap(), width);
        assert_eq!(width.meters(), 0.1016);
    }

    #[test]
    fn negative_and_non_finite_distances_are_rejected() {
        for meters in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(Distance::from_meters(meters).is_err(), "{meters}");
            let read = Distance::from_value(Some(Value::F64(meters)));
            assert!(matches!(read, Err(PropertyError::InvalidValue { .. })), "{meters}");
        }
        assert!(matches!(Distance::from_value(Some(Value::I64(4))), Err(PropertyError::InvalidVariant { .. })));
        assert!(matches!(Distance::from_value(None), Err(PropertyError::Missing)));
        assert!(Distance::from_meters(0.0).is_ok());
    }

    // Serde is a second way in, which must refuse what `from_meters` refuses.
    #[test]
    fn a_distance_is_a_bare_number_in_json_and_is_checked_when_read() {
        let width: Distance = serde_json::from_value(json!(0.1016)).unwrap();
        assert_eq!(width.meters(), 0.1016);
        assert_eq!(serde_json::to_value(width).unwrap(), json!(0.1016));
        assert!(serde_json::from_value::<Distance>(json!(-1.0)).is_err());
    }
}
