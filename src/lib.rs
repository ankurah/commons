//! Definitions of models and their properties that Ankurah applications can share, so
//! that two applications, or two nodes, mean the same thing by "a message" or "a task".
//!
//! Component namespaces live in `component`, behind cargo features of the same name.
//! Reusable property value types live in `property`. Both remain available through
//! their original root import paths.
//!
//! Each component names a checked-in `.evpack` file containing its definition events.
//! Ankurah reads it at compile time and installs the definitions locally at first use;
//! applications do not seed a node or maintain a list of components.

extern crate self as ankurah_commons;

/// Envelopes and the derive for components declared through this facade.
#[cfg(feature = "envelope")]
pub mod envelope {
    /// Implements the envelope trait from a component's validated minted descriptor.
    pub use ankurah_commons_derive::EnvelopeComponent;
    pub use ankurah_commons_envelope::*;
}
#[cfg(feature = "envelope")]
pub use envelope::EnvelopeComponent;

/// Ankurah's streams: a writer and a reader that carry these components from one program to
/// another as a signed graph of entities.
#[cfg(feature = "stream")]
pub use ankurah::stream;

pub mod component;
pub mod property;
#[cfg(any(feature = "identity", feature = "records", feature = "git", feature = "work"))]
mod support;

// Preserve the original root paths alongside the component/property grouping.
pub use component::*;
pub use property::ankurah_patch;
