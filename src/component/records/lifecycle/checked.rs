use crate::component::prelude::*;

use crate::identity::Principal;

/// That a step of a checklist is done, who checked it, and when. Attached when
/// the step is checked.
///
/// The step is checked while `checked` holds a time. Unchecking it sets both
/// fields to none.
// TODO: fields not optional, and the component taken off on unchecking, once
// Ankurah can remove a component from an entity.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "checked.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Checked {
    #[active_type(LWW)]
    pub checked: Option<Timestamp>,
    #[active_type(LWW)]
    pub by: Option<Ref<Principal>>,
}
