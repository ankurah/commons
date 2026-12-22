use crate::component::prelude::*;

/// What a record is called: the one line that names it wherever records are
/// listed. It is the same component on every kind of record, so that one
/// query finds a task, a scope and a decision alike by their titles.
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "title.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Title {
    #[active_type(LWW)]
    pub title: String,
}
