use crate::component::prelude::*;

/// A git repository.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "repository.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Repository {
    #[active_type(LWW)]
    pub name: String,
    /// An array of URLs.
    pub remote_urls: Json,
    #[active_type(LWW)]
    pub default_branch: String,
}
