use super::Scope;
use ankurah::property::Ref;
use ankurah::Model;
use serde::{Deserialize, Serialize};

/// The scope that the record on this entity belongs to. It is a property of the record
/// itself, so that a query or an access filter reads it the same way whatever kind of
/// record it is.
///
/// A record belongs to one scope this way. A scope is part of other scopes through
/// `subscope_of` edges, from the `graph` namespace. Belonging to a scope gives no
/// authority.
#[derive(Model, Debug, Clone, Serialize, Deserialize)]
#[model(label = "org.ankurah.commons.scopes.scope_member")]
#[model(id = "K1fxWFdWrkRjfHUyZkzOAJ5zFzPNGSYZpmLks9BA8SY")]
#[model(no_ffi)]
pub struct ScopeMember {
    #[active_type(LWW)]
    #[property(id = "BUOsJUxEF6QSukhIAyzz02lxSi1FFz5bgaB9gAid_AU")]
    pub scope: Ref<Scope>,
}

crate::minted::minted!(ScopeMember, "scope_member.akev");
