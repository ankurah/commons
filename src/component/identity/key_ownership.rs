use crate::property::ankurah_patch::Identity;
use ankurah::Model;
use serde::{Deserialize, Serialize};

/// The public key with authority over the record on this entity: an application honors
/// a change to the record only from that key. `records::Ownership` names a principal
/// instead, for an application that knows its principals some other way, such as by
/// their sign-in.
///
/// On a principal's own entity it is the key the principal acts under, which is how
/// someone who is reached by a key learns which principal holds it.
///
/// This component only records the key. Checking a signature against it, and deciding
/// who may replace it, is the application's access policy.
#[derive(Model, Debug, Clone, Serialize, Deserialize)]
#[model(label = "org.ankurah.commons.identity.key_ownership")]
#[model(id = "icskDunWUzfs1gg3PRBg-Yo2EyLWkF60x6gL56YtxK8")]
#[model(no_ffi)]
pub struct KeyOwnership {
    #[active_type(LWW)]
    #[property(id = "jbrFSa2ZmHqna7ILCFfFSMs8sJfEoWZh6UE1cywJsvA")]
    pub key: Identity,
}

crate::minted::minted!(KeyOwnership, "key_ownership.akev");
