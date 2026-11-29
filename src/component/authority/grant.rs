use crate::{identity::Principal, property::ankurah_patch::RefList};
use ankurah::{property::Ref, Model};
use serde::{Deserialize, Serialize};

/// That one principal lets another act for it: what the grantee may do, and at which
/// records. The grantor's application makes the record, and an application that is
/// asked to act looks for a grant that covers the act.
///
/// A grant that runs out carries `records::Expiry`, and withdrawing one is
/// `records::Closed`, on the same entity. The key that may change the record is
/// `identity::KeyOwnership`, there too.
///
/// This component only records what was granted. Whether to honor it is for the
/// application that is asked to act: that the grantor had the authority to give, that
/// a grant made from another stays within it and does not outlast it, and that it has
/// neither run out nor been withdrawn.
#[derive(Model, Debug, Clone, Serialize, Deserialize)]
#[model(label = "org.ankurah.commons.authority.grant")]
#[model(id = "GtNSd4lmbW2vOPujbTjjYWPulddPBeI5bYo0qEF6QD4")]
#[model(no_ffi)]
pub struct Grant {
    /// Who gives the authority.
    #[active_type(LWW)]
    #[property(id = "e6wUmJZF4OzDTZV1olgyTcMaDfl55CqmulbaoQv3_M4")]
    pub grantor: Ref<Principal>,
    /// Who receives it.
    #[active_type(LWW)]
    #[property(id = "6IPRMLnoe9c38JogrXavszTUqLlV7wsucXL1Y4cxHfM")]
    pub grantee: Ref<Principal>,
    /// The grant this one passes on a part of. None on a grant its grantor gives in
    /// its own right.
    #[active_type(LWW)]
    #[property(id = "qKny58OQeizBOUwjLglgGdFyQS2ip9JlJNYuO_IBfoU")]
    pub parent: Option<Ref<Grant>>,
    /// Whether the grantee may pass on a part of this grant to another principal.
    #[active_type(LWW)]
    #[property(id = "a3QdmJ4GHOrlMCSjw8FHKch251BpUv9xGaf3xO0bFQU")]
    pub may_delegate: bool,
    /// What the grantee may do. Each permission is named by the id of an entity that
    /// the grantor's application defines, such as the definition of a component the
    /// grantee may write. An empty list permits nothing.
    #[active_type(LWW)]
    #[property(id = "TbtHNCYFhlTDueLC3uwcvVT3F0dKJ5eBodkPVyWPJIQ")]
    pub permissions: RefList,
    /// The records the permissions apply to. An empty list names none. What it means
    /// to act at a record, such as whether naming a scope reaches what belongs to it,
    /// is the application's rule.
    #[active_type(LWW)]
    #[property(id = "pxBpfG5atLQpRftY9jouTjy1sxG0xld1W6rpYXiOfA4")]
    pub targets: RefList,
}

crate::minted::minted!(Grant, "grant.akev");
