use crate::component::prelude::*;

/// A short remark someone attached to a record.
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "note.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Note {
    #[active_type(LWW)]
    pub note: Option<String>,
}
