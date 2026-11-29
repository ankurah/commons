//! Definitions of models and their properties that Ankurah applications can share, so
//! that two applications, or two nodes, mean the same thing by "a message" or "a task".
//!
//! Component namespaces live in `component`, behind cargo features of the same name.
//! Reusable property value types live in `property`. Both remain available through
//! their original root import paths.
//!
//! Each model's definitions are minted once and kept beside its struct, as events in the
//! text form of `akev`: its mint (`minted`). The struct declares the minted ids of its
//! model and of each of its properties. `seed` loads the mints of the models an application
//! uses into a durable node, where a model and each of its properties bind by those ids,
//! never by label or name; `registration` makes the events of any declaration.

pub mod akev;
pub mod component;
pub mod minted;
pub mod property;
pub mod registration;
mod seed;
#[cfg(any(feature = "identity", feature = "records", feature = "git", feature = "work"))]
mod support;

// Preserve the original root paths alongside the component/property grouping.
pub use component::*;
pub use property::ankurah_patch;

pub use minted::{Mint, Minted};
pub use seed::{seed, SeedError};
