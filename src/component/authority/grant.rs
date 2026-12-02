use crate::component::prelude::*;

use crate::identity::Principal;

/// That one principal lets another act for it: what the grantee may do, and at which
/// records.
///
/// A grant that runs out carries `records::Expiry`, and withdrawing one is
/// `records::Closed`, on the same entity. A key with authority over the record is
/// `identity::KeyOwnership`, there too.
///
/// This component only records what was granted. Whether to honor it is for the
/// application that is asked to act: that the grantor had the authority to give, that
/// a grant made from another stays within it and does not outlast it, and that it has
/// neither run out nor been withdrawn.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "grant.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Grant {
    /// Who gives the authority.
    #[active_type(LWW)]
    pub grantor: Ref<Principal>,
    /// Who receives it.
    #[active_type(LWW)]
    pub grantee: Ref<Principal>,
    /// The grant this one passes on a part of. None on a grant its grantor gives in
    /// its own right.
    #[active_type(LWW)]
    pub parent: Option<Ref<Grant>>,
    /// Whether the grantee may pass on a part of this grant to another principal.
    #[active_type(LWW)]
    pub may_delegate: bool,
    /// What the grantee may do. Each permission is named by the id of an entity that
    /// the grantor's application defines, such as the definition of a component the
    /// grantee may write. An empty list permits nothing.
    #[active_type(LWW)]
    pub permissions: RefList,
    /// The records the permissions apply to. An empty list names none. What it means
    /// to act at a record, such as whether naming a scope reaches what belongs to it,
    /// is the application's rule.
    #[active_type(LWW)]
    pub targets: RefList,
}
