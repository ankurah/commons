use crate::component::prelude::*;

use crate::support::string_enum;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, strum::Display, strum::EnumString)]
#[strum(serialize_all = "snake_case")]
pub enum PrincipalKind {
    Human,
    Agent,
    /// Software that acts in its own right, such as a server or an app installed on one
    /// computer.
    Application,
}
string_enum!(PrincipalKind);

/// A person, an agent or an application: who acts, not how they are recognised
/// when they sign in, which is an `IdentityBinding`. A principal spans projects,
/// so it carries no project's tag.
///
/// An application that acts under a key of its own carries `KeyOwnership` on the same
/// entity. Each installation that others trust separately is a principal of its own,
/// whatever product it is a copy of.
///
/// Its retirement is `Closed`; a retired principal stays, so that what it did
/// is still attributed to it.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "principal.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Principal {
    #[active_type(LWW)]
    pub kind: PrincipalKind,
    /// The name others type. Not unique.
    #[active_type(LWW)]
    pub handle: String,
    #[active_type(LWW)]
    pub display_name: String,
}
