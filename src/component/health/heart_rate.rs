use crate::component::prelude::*;

use crate::identity::Principal;

/// A heart rate observed for one person, including at rest or during recovery.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "heart_rate.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct HeartRate {
    /// The person whose heart rate was observed.
    pub measured_person: Ref<Principal>,
    /// Time of the observation. For live readings without a sensor timestamp,
    /// the recorder uses the time it received the reading.
    pub observed_at: Timestamp,
    /// A valid heart rate in beats per minute. Device codes for missing readings are omitted.
    pub beats_per_minute: f64,
}
