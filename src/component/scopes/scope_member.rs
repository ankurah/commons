use crate::component::prelude::*;

use super::Scope;

/// The scope that the record on this entity belongs to. It is a property of the record
/// itself, so that a query or an access filter reads it the same way whatever kind of
/// record it is.
///
/// A record belongs to one scope this way. A scope is part of other scopes through
/// `subscope_of` edges, from the `graph` namespace. Belonging to a scope gives no
/// authority.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "scope_member.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct ScopeMember {
    #[active_type(LWW)]
    pub scope: Ref<Scope>,
}
