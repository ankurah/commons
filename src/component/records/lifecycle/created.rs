use crate::component::prelude::*;

use crate::identity::Principal;

/// Who made a record, and when. Attached when the record is made.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "created.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Created {
    pub created: Timestamp,
    pub by: Ref<Principal>,
}
