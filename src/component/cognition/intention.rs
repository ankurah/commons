use crate::component::prelude::*;

/// A statement of something wanted, in words that belong to no one, so it
/// never carries `Attribution`, and an `Ownership` on it names who controls
/// access to the record, not whose intention it is.
///
/// Who wrote it down is `Created`; its last rewording is `Edited`; how it
/// ended, fulfilled or withdrawn, is `Closed`. All are on the same entity.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "intention.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Intention {
    #[active_type(LWW)]
    pub title: String,
    #[active_type(LWW)]
    pub description: String,
}
