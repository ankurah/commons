use crate::component::prelude::*;

/// What shows that a record's purpose is met: the conditions under which
/// what it asks for counts as done, such as when a task is finished. The
/// answer to work handed in for it, an `Acceptance`, goes by them. It is the
/// same component on every kind of record. Its text is collaborative, so that
/// edits made to it at the same time merge.
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "acceptance_criteria.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct AcceptanceCriteria {
    #[active_type(YrsString)]
    pub criteria: String,
}
