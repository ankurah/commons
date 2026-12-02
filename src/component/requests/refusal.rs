use crate::envelope::EnvelopeComponent;
use ankurah::Component;

/// A request understood but declined. The application defines the code;
/// the message explains the refusal to a person.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "refusal.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Refusal {
    #[active_type(LWW)]
    pub code: String,
    #[active_type(LWW)]
    pub message: String,
}
