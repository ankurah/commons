use ankurah::Model;
use serde::{Deserialize, Serialize};

/// A named grouping of records. A record belongs to a scope by `ScopeMember`, on the
/// record's own entity. A scope is part of another through a `subscope_of` edge, from
/// the `graph` namespace, and may be part of several: it has no parent field.
///
/// A body of work is one use of a scope. Its tasks connect through `worked_in`
/// edges, its intentions through `serves`, and its git location through
/// `git::WorkLocation` on the same entity. Belonging to a scope gives no authority.
// The original label and title property are kept so existing work scopes keep
// their identities and remain readable through the same model.
#[derive(Model, Debug, Clone, Serialize, Deserialize)]
#[model(label = "work.scope")]
#[model(id = "iT1lR2sfIvf735FsTAYXpXI76PXKwkAxRZ5cyPti8gQ")]
#[model(no_ffi)]
pub struct Scope {
    #[active_type(LWW)]
    #[property(id = "Plt5j-bbvzLDTdpgDGcNwEr5E9DfN5UU98Ncmapejg4")]
    pub title: String,
}

crate::minted::minted!(Scope, "scope.akev");
