use crate::component::prelude::*;

/// A part of a document that someone marked. It keeps the marked text and the
/// text on either side, so that the part can be found again after the
/// document changes.
///
/// This says nothing about which document, or where in it. A second component
/// on the same entity says that: `FileAnchor`, in the `git` namespace, for a
/// file kept in git. The two together are a highlight. Who marked it, and
/// when, is `Created`.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "fragment.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Fragment {
    /// The marked text. Empty when the whole document is marked.
    #[active_type(LWW)]
    pub anchored_text: String,
    #[active_type(LWW)]
    pub context_before: String,
    #[active_type(LWW)]
    pub context_after: String,
}
