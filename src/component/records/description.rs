use crate::component::prelude::*;

/// What a record is about, at whatever length that takes, such as what a
/// task asks for or what an intention wants. It is the same component on
/// every kind of record. Its text is collaborative, so that edits made to it
/// at the same time merge.
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "description.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Description {
    #[active_type(YrsString)]
    pub description: String,
}
