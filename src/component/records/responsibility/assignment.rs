use crate::component::prelude::*;

use crate::identity::Principal;

/// Whom a record waits on.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "assignment.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Assignment {
    /// None while the record waits on no one in particular.
    pub assignee: Option<Ref<Principal>>,
    /// Who last set the assignee. None when that is not known.
    pub assigned_by: Option<Ref<Principal>>,
}
