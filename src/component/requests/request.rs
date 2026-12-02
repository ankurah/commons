use crate::{envelope::EnvelopeComponent, property::Ulid};
use ankurah::Component;

/// Marks a message as a request under the ID its sender assigned.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "request.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Request {
    #[active_type(LWW)]
    pub request_id: Ulid,
}
