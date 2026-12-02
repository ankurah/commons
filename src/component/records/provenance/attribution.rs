use crate::component::prelude::*;

use crate::identity::Principal;

/// Whose words a record holds, when they are not those of whoever made it: an
/// agent recording what a person said they want. With no Attribution, the
/// words are the creator's; with one whose speaker is None, they are someone
/// else's, speaker unknown.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "attribution.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Attribution {
    pub speaker: Option<Ref<Principal>>,
}
