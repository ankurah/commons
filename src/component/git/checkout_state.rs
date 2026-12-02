use crate::component::prelude::*;

use crate::support::string_enum;

/// Which version of the file the lines were marked in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, strum::Display, strum::EnumString)]
#[strum(serialize_all = "snake_case")]
pub enum DiffSide {
    Base,
    Modified,
    Worktree,
}
string_enum!(DiffSide);

/// What the checkout held when an anchor was made, so that a machine without
/// the anchor's basis can rebuild it. Only on an anchor made in a checkout,
/// on the entity that carries its `FileAnchor`.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "checkout_state.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct CheckoutState {
    #[active_type(LWW)]
    pub side: DiffSide,
    /// The commit checked out when the anchor was made.
    #[active_type(LWW)]
    pub commit_sha: Option<String>,

    // The neighbouring versions of the file that the basis can be rebuilt from,
    // named by git's id of their content.
    #[active_type(LWW)]
    pub head_blob: Option<String>,
    #[active_type(LWW)]
    pub index_blob: Option<String>,
    /// Whichever of `head_blob` and `index_blob` differs least from the basis.
    #[active_type(LWW)]
    pub nearest_blob: Option<String>,
    /// A unified diff from `nearest_blob` to the basis.
    #[active_type(LWW)]
    pub basis_patch: Option<String>,
    /// Runs of the lines that stood the same way against HEAD and the index
    /// when the anchor was made. An array of `{"basis_lines": [start, end],
    /// "head_lines": [start, end] or null, "index_lines": [start, end] or
    /// null}`, counted from zero with the end excluded.
    pub pieces: Json,
}
