use crate::component::prelude::*;

/// The public key with authority over the record on this entity, for an application
/// that accepts a change to a record only from the key that holds it.
/// `records::Ownership` names a principal instead, for an application that knows its
/// principals some other way, such as by their sign-in.
///
/// On a principal's own entity it is the key the principal acts under, which is how
/// someone who is reached by a key learns which principal holds it.
///
/// This component only records the key. Checking a signature against it, and deciding
/// who may replace it, is the application's access policy.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "key_ownership.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct KeyOwnership {
    #[active_type(LWW)]
    pub key: Identity,
}
