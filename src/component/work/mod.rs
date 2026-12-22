//! Work and what is handed in for it: tasks, the scopes they are worked in,
//! and submissions of finished work.
//!
//! What every kind of record shares is not repeated here: its title and its
//! description, its reason and its acceptance criteria, its priority and its
//! labels, who made it, whom it waits on, whether it was accepted and who
//! closed it are components from the `records` namespace, added to the same
//! entity. How records connect is the `graph` namespace's edges.

mod submission;
mod task;

// The shared scope type, kept available at its original import path.
pub use crate::scopes::{Scope, ScopeMut, ScopeView};
pub use submission::*;
pub use task::*;
