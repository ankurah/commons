use crate::component::prelude::*;

/// Work handed in as finished, with what shows it is finished. Each hand-in is
/// a record of its own, so that work handed in, returned and handed in again
/// keeps every hand-in with its answer.
///
/// Who handed it in, and when, is `Created`; the answer is `Acceptance`; its
/// return is `Closed`. All are on the same entity.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "submission.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Submission {
    /// The work handed in, such as a task.
    pub of: DynRef,
    /// The commits, test runs and the like that show the work is done.
    #[active_type(LWW)]
    pub evidence: String,
}
