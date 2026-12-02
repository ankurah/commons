//! Shared component definitions, grouped by subject.

mod prelude;

#[cfg(feature = "authority")]
pub mod authority;
#[cfg(feature = "cognition")]
pub mod cognition;
#[cfg(feature = "git")]
pub mod git;
#[cfg(feature = "graph")]
pub mod graph;
#[cfg(feature = "health")]
pub mod health;
#[cfg(feature = "identity")]
pub mod identity;
#[cfg(feature = "messaging")]
pub mod messaging;
#[cfg(feature = "records")]
pub mod records;
#[cfg(feature = "scopes")]
pub mod scopes;
#[cfg(feature = "text")]
pub mod text;
#[cfg(feature = "work")]
pub mod work;

#[cfg(feature = "requests")]
pub mod requests;
