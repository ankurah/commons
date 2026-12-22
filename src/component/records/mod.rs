//! What any record can say about itself: its title and its description, its
//! course from creation to closing, whose words it holds and what it was made
//! from, whom it waits on and who owns it, a note on it, when it can be acted
//! on, and its place among its siblings.
//!
//! Each model here is a component added to a record's entity, beside the
//! model that says what the record is, such as a task or a message. Kept
//! apart so that every kind of record says these things the same way.

mod deferred;
mod description;
mod fractional_position;
mod lifecycle;
mod note;
mod provenance;
mod responsibility;
mod title;

pub use deferred::*;
pub use description::*;
pub use fractional_position::*;
pub use lifecycle::*;
pub use note::*;
pub use provenance::*;
pub use responsibility::*;
pub use title::*;
