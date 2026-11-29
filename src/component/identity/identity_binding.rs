use super::Principal;
use ankurah::{property::Ref, Model};
use serde::{Deserialize, Serialize};

/// That an account at a service, or an agent's session, acts as a principal,
/// so that a command from it is attributed to that principal. One record per
/// account or session; a principal may have several. `Closed` when unbound.
#[derive(Model, Debug, Clone, Serialize, Deserialize)]
#[model(label = "identity.identity_binding")]
#[model(id = "vWU3HdKaBasO5kRllSoq1yZmNGvORMT24tH1lv5Fd0k")]
#[model(no_ffi)]
pub struct IdentityBinding {
    #[property(id = "6tZXfKjev23XhjBRqKMipFu3ITlb0dGfd6GA_ZxvkYY")]
    pub principal: Ref<Principal>,
    /// For a person, the account at the service that signed them in, such as
    /// `github:<numeric id>`. For an agent, the session it runs in, such as
    /// `claude-code:<session>/<agent>`.
    #[active_type(LWW)]
    #[property(id = "TCCXz_n-W51q-SN5hHb2Hr_1GkvdzN1EzCK1z0KOkrU")]
    pub subject: String,
}

crate::minted::minted!(IdentityBinding, "identity_binding.akev");
