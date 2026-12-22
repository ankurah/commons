//! Reusable property value types, independent of entity membership.

pub mod ankurah_patch;
mod content_ref;
pub mod measure;

pub use content_ref::ContentRef;

// Preserve the property module's original value-type exports.
pub use ankurah_patch::*;
