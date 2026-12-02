use crate::component::prelude::*;

use super::Repository;

/// Where a body of work happens in git. Added to an entity that also carries
/// `Scope`, from the `scopes` namespace, when the scope is first given a place.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "work_location.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct WorkLocation {
    /// None, with no branches, once the scope's place is cleared: a component
    /// cannot be taken off an entity.
    #[active_type(LWW)]
    pub repository: Option<Ref<Repository>>,
    /// An array of branch names, each trimmed and listed once.
    pub branches: Json,
}
