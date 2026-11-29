//! Who acts: the people, agents and applications that other records name as creator,
//! assignee, speaker or grantee, the accounts and sessions that act as them, and the
//! key that controls a record.

mod identity_binding;
mod key_ownership;
mod principal;

pub use identity_binding::*;
pub use key_ownership::*;
pub use principal::*;
