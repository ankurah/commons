use crate::component::prelude::*;

/// Why a record exists: what it is for, such as why a task is to be done.
/// It is the same component on every kind of record. Its text is
/// collaborative, so that edits made to it at the same time merge.
///
/// `Closed` has a `reason` as well, why the record was closed. A query that
/// reads both components names each one with its component, as
/// `Reason::reason`.
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "reason.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Reason {
    #[active_type(YrsString)]
    pub reason: String,
}
