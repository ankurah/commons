use crate::component::prelude::*;

use crate::identity::Principal;

/// One bout of physical activity by one person.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "physical_activity.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct PhysicalActivity {
    /// The human who did the activity.
    pub performed_by: Ref<Principal>,
    /// An open activity name in snake case, such as walking, yoga, or indoor_skiing.
    #[active_type(LWW)]
    pub kind: String,
    /// Start of the activity.
    pub started_at: Timestamp,
    /// End of the activity, when known. Pauses may fall within these bounds.
    #[active_type(LWW)]
    pub ended_at: Option<Timestamp>,
}
