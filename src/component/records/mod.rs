//! What any record can say about itself: what it is called and what it is
//! about, why it exists and what shows that its purpose is met, its course
//! from creation to closing and when it can be acted on, whose words it holds
//! and what it was made from, whom it waits on and who owns it, its place
//! among its siblings and how urgent it is, and a note and the labels on it.
//!
//! Each model here is a component added to a record's entity, beside the
//! model that says what the record is, such as a task or a message. Kept
//! apart so that every kind of record says these things the same way.
//!
//! The modules group the components by what they say. A caller names each
//! component from `records` itself, as `records::Title`.

mod annotation;
mod lifecycle;
mod ordering;
mod provenance;
mod purpose;
mod responsibility;
mod summary;

pub use annotation::*;
pub use lifecycle::*;
pub use ordering::*;
pub use provenance::*;
pub use purpose::*;
pub use responsibility::*;
pub use summary::*;
