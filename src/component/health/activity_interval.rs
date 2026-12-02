use crate::component::prelude::*;

use super::PhysicalActivity;

/// A named portion of one physical activity, such as a work interval, rest, or lap.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "activity_interval.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct ActivityInterval {
    pub activity: Ref<PhysicalActivity>,
    /// An open name in snake case, such as work, rest, or lap.
    #[active_type(LWW)]
    pub kind: String,
    /// Start, inclusive.
    pub started_at: Timestamp,
    /// End, exclusive, when known.
    #[active_type(LWW)]
    pub ended_at: Option<Timestamp>,
}
