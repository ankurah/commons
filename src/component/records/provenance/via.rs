use crate::component::prelude::*;

/// What a record was made from, under the minted `EdgeKind` entities that name
/// each role: `discovered_from`, the record it surfaced from or whose words it
/// was made from, such as a message; and `generated_by`, the activity that
/// made it, such as an import run. Who acted is `Created.by`, not Via.
// OPEN: whether the keys become registered properties, once Ankurah can
// register a property outside a model.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "via.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Via {
    pub via: RefMap,
}
