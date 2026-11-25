//! Definitions of models and their properties that Ankurah applications can share, so
//! that two applications, or two nodes, mean the same thing by "a message" or "a task".
//!
//! One module per namespace, one file per model. Each namespace is behind the cargo
//! feature of the same name, which also turns on the namespaces its models refer to.
//! `ankurah_patch` holds temporary support that belongs upstream, in every build.
//!
//! The models' definitions are minted once and kept beside their structs, as events in the
//! text form of `akev`. `seed` loads them into a durable node, so that the models take the
//! minted ids there; `registration` makes the events of any declaration.

pub mod akev;
pub mod ankurah_patch;
pub mod namespaces;
pub mod registration;
mod seed;
#[cfg(any(feature = "identity", feature = "records", feature = "git", feature = "work"))]
mod support;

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
#[cfg(feature = "text")]
pub mod text;
#[cfg(feature = "work")]
pub mod work;

// Compatibility for callers using the original module name.
pub use ankurah_patch as property;
pub use seed::{seed, SeedError};
