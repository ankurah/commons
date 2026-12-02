use crate::envelope::EnvelopeComponent;
use ankurah::{Component, EntityId};

/// A credential and the entity ID of its format. The receiver must understand
/// the format and verify the credential before accepting its authority.
#[derive(Component, EnvelopeComponent, Clone, PartialEq)]
#[component(mint = "auth_token.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
#[envelope(must_understand)]
pub struct AuthToken {
    #[active_type(LWW)]
    pub format: EntityId,
    #[active_type(LWW)]
    pub credential: Vec<u8>,
}

impl std::fmt::Debug for AuthToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuthToken")
            .field("format", &self.format)
            .field("credential", &format_args!("{} bytes", self.credential.len()))
            .finish()
    }
}
