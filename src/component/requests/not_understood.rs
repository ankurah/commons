use crate::{envelope::EnvelopeComponent, property::RefList};
use ankurah::Component;

/// Full entity IDs of component definitions the receiver needed to understand
/// but did not.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "not_understood.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct NotUnderstood {
    #[active_type(LWW)]
    pub components: RefList,
}
