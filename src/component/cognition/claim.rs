use crate::component::prelude::*;

/// Something someone asserts to be the case.
///
/// Who wrote it down is `Created`; whose claim it is, when someone else
/// wrote it down, is `Attribution`; its last rewording is `Edited`. All are
/// on the same entity. What supports it arrives by `supports` edges.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "claim.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Claim {
    #[active_type(LWW)]
    pub title: String,
    #[active_type(LWW)]
    pub words: String,
}
