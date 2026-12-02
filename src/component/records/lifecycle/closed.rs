use crate::component::prelude::*;

use crate::identity::Principal;

/// That a record is finished with, who finished it, how and why: a task
/// closed, a question resolved, a decision repealed, an edge retracted, a
/// scope ended, a principal retired. Attached when the record closes.
///
/// The record is closed while `closed` holds a time. Reopening it sets every
/// field to none.
// TODO: fields not optional, and the component taken off on reopening, once
// Ankurah can remove a component from an entity.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "closed.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Closed {
    #[active_type(LWW)]
    pub closed: Option<Timestamp>,
    #[active_type(LWW)]
    pub by: Option<Ref<Principal>>,
    /// How it ended, as one word in snake case: an intention `fulfilled` or
    /// `withdrawn`; a decision `superseded` or `repealed`; a message
    /// `resolved` or `deleted`; an expectation `held`, `failed` or
    /// `inconclusive`; a scope `done` or `abandoned`.
    #[active_type(LWW)]
    pub outcome: Option<String>,
    #[active_type(LWW)]
    pub reason: Option<String>,
}
