use crate::property::Ulid;
use ankurah::Component;

/// Correlates a response with the request it answers.
#[derive(Component, Debug, Clone, PartialEq)]
#[component(mint = "response.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Response {
    #[active_type(LWW)]
    pub request_id: Ulid,
}
