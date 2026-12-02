use crate::component::prelude::*;

/// A sense, hunch or suspicion, not necessarily asserted. What it is about
/// arrives by `concerns` edges.
///
/// Who wrote it down is `Created`; whose it is, when someone else wrote it
/// down, is `Attribution`; its last rewording is `Edited`; that it was tested
/// or let go is `Closed`. All are on the same entity.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "intuition.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Intuition {
    #[active_type(LWW)]
    pub title: String,
    #[active_type(LWW)]
    pub words: String,
}
