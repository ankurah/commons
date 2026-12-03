use crate::component::prelude::*;

use crate::identity::Principal;

/// The principal to whom the application attributes ownership of this record.
/// Applications enforce read and write permissions through their access policies.
/// On an intention, Ownership names who controls access to the record, not whose
/// intention it is.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "ownership.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Ownership {
    pub owner: Ref<Principal>,
}
