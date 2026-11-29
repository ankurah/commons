//! Definitions of models and their properties that Ankurah applications can share, so
//! that two applications, or two nodes, mean the same thing by "a message" or "a task".
//!
//! Component namespaces live in `component`, behind cargo features of the same name.
//! Reusable property value types live in `property`. Both remain available through
//! their original root import paths.
//!
//! The models' definitions are minted once and kept beside their structs, as events in the
//! text form of `akev`, and each struct declares the minted ids of its model and of each of
//! its properties. `seed` loads them into a durable node, where a model and each of its
//! properties bind by those ids, never by label or name; `registration` makes the events of
//! any declaration.

pub mod akev;
pub mod component;
pub mod namespaces;
pub mod property;
pub mod registration;
mod seed;
#[cfg(any(feature = "identity", feature = "records", feature = "git", feature = "work"))]
mod support;

// Preserve the original root paths alongside the component/property grouping.
pub use component::*;
pub use property::ankurah_patch;

pub use seed::{seed, SeedError};
