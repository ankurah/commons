use crate::component::prelude::*;

use super::PhysicalActivity;
use crate::identity::Principal;

/// The observed heart rate range for a person within one wall-clock window.
/// For a workout and its recovery, use separate summaries for the two windows.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "heart_rate_summary.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct HeartRateSummary {
    pub measured_person: Ref<Principal>,
    /// The activity this window describes, including a recovery window after its end.
    pub activity: Option<Ref<PhysicalActivity>>,
    /// Start and end of the measurement window, [start, end).
    pub window_start: Timestamp,
    pub window_end: Timestamp,
    /// Number of valid readings included in the range, at least one.
    pub sample_count: i64,
    pub min_bpm: f64,
    pub max_bpm: f64,
}
