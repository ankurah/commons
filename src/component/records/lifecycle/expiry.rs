use crate::property::ankurah_patch::Timestamp;
use ankurah::Model;
use serde::{Deserialize, Serialize};

/// When the record on this entity stops being in force, whether or not it is ever
/// closed: a grant, an invitation, an offer. From that instant on it counts as ended.
/// Which clock decides, and how far clocks may differ, is the application's rule.
#[derive(Model, Debug, Clone, Serialize, Deserialize)]
#[model(label = "org.ankurah.commons.records.expiry")]
#[model(id = "R1jofUBwKVRThrIA4_8OOFStGQINg2hXFI75e8qKxHU")]
#[model(no_ffi)]
pub struct Expiry {
    #[active_type(LWW)]
    #[property(id = "1x-_L3uXhdgnpj75fJ0nA6DO85-1QVMf4Z9_1oghaVo")]
    pub expires: Timestamp,
}

crate::minted::minted!(Expiry, "expiry.akev");
