use crate::component::prelude::*;

/// Total distance covered during the activity or interval on this entity.
/// Indoor equipment may supply an equivalent distance.
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "distance.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Distance {
    #[active_type(LWW)]
    pub meters: measure::Distance,
}
