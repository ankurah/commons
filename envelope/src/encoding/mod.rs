//! The bytes beneath an envelope: the CBOR subset it is made of, the one pass that checks received
//! bytes before anything is read from them, and the form each property value takes.

pub(crate) mod cbor;
pub(crate) mod structure;
pub(crate) mod value;

pub use structure::{DecodeError, Limits};
pub use value::ValueProblem;
