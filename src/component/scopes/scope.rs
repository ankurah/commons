use crate::component::prelude::*;

/// A grouping of records, named by `records::Title` on the same entity: this component
/// has no property of its own and marks its entity as a scope. A record belongs to a
/// scope by `ScopeMember`, on the record's own entity. A scope is part of another
/// through a `subscope_of` edge, from the `graph` namespace, and may be part of several:
/// it has no parent field.
///
/// A body of work is one use of a scope. Its tasks connect through `worked_in`
/// edges, its intentions through `serves`, and its git location through
/// `git::WorkLocation` on the same entity. Belonging to a scope gives no authority.
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "scope.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Scope {}
