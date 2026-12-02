use crate::component::prelude::*;

/// A choice someone recorded so that others can rely on it.
///
/// Who wrote it down is `Created`; who ruled, and when, is `Acceptance`; how
/// it ended, superseded or repealed, is `Closed`. All are on the same entity.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "decision.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Decision {
    #[active_type(LWW)]
    pub title: String,
    #[active_type(LWW)]
    pub decision: String,
    /// What led to it, where recorded.
    #[active_type(LWW)]
    pub context: Option<String>,
    /// What follows from it, where recorded.
    #[active_type(LWW)]
    pub consequences: Option<String>,
}
