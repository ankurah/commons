use crate::component::prelude::*;

/// That a record is not actionable before a moment, such as a task put off.
/// Attached when the record is first put off; `until` is none once it no
/// longer is.
// TODO: not optional, and the component taken off when the record no longer
// waits, once Ankurah can remove a component from an entity.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "deferred.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Deferred {
    #[active_type(LWW)]
    pub until: Option<Timestamp>,
}
