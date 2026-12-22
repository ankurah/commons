use crate::component::prelude::*;

/// When the record on this entity stops being in force, whether or not it is ever
/// closed: a grant, an invitation, an offer. From that instant on it counts as ended.
/// Which clock decides, and how far clocks may differ, is the application's rule.
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "expiry.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Expiry {
    #[active_type(LWW)]
    pub expires: Timestamp,
}
