use crate::component::prelude::*;

/// The labels on a record, such as `bug` on a task: short names by which an
/// application sorts its records. Which labels there are is the
/// application's.
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "labels.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Labels {
    /// An array of strings.
    pub labels: Json,
}
