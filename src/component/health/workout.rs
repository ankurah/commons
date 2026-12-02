use crate::component::prelude::*;

/// Classifies the physical activity on this entity as an exercise session.
/// Its performer and times come from PhysicalActivity.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "workout.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Workout {}
