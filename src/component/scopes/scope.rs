use crate::component::prelude::*;

/// A named grouping of records. A record belongs to a scope by `ScopeMember`, on the
/// record's own entity. A scope is part of another through a `subscope_of` edge, from
/// the `graph` namespace, and may be part of several: it has no parent field.
///
/// A body of work is one use of a scope. Its tasks connect through `worked_in`
/// edges, its intentions through `serves`, and its git location through
/// `git::WorkLocation` on the same entity. Belonging to a scope gives no authority.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "scope.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Scope {
    #[active_type(LWW)]
    pub title: String,
}
