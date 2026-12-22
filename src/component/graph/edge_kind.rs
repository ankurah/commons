use crate::component::prelude::*;

/// What a kind of edge means, as a record of its own, so that a kind is named
/// and described once and every edge of it refers to it by id. Every node must
/// hold the same record for a kind, so kinds are minted, as model definitions
/// are, rather than made by each node.
#[cfg_attr(feature = "envelope", derive(crate::envelope::EnvelopeComponent))]
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "edge_kind.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct EdgeKind {
    /// In snake case, such as `depends_on`.
    #[active_type(LWW)]
    pub name: String,
    #[active_type(LWW)]
    pub description: String,
}

/// A kind of edge installed with the `EdgeKind` component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MintedEdgeKind {
    /// In snake case, such as `depends_on`.
    pub name: &'static str,
    /// The id of the kind's record, in base64, which an edge of the kind refers to. It is the
    /// id `EdgeKind`'s mint states, as the ids a struct declares are its mint's, so a kind
    /// whose record is minted anew fails the installation test until this says so.
    pub id: &'static str,
    /// Which way an edge of the kind runs, and what its ends may be.
    pub description: &'static str,
}

/// The kinds of edge the Commons mints.
pub const EDGE_KINDS: &[MintedEdgeKind] = &[
    MintedEdgeKind {
        name: "serves",
        id: "Fl9__iS_4DCRNfO1_T8Nmj-coTW6200C4yUfO2hzdF8",
        description: "From a task, a scope or an intention to an intention: the first is for the sake of the second. Many to many; no cycles among intentions.",
    },
    MintedEdgeKind {
        name: "interprets",
        id: "39T2kIkL1_Sm3_jb9KAQb6IRalQ7cNb4yu1J6jgcl04",
        description: "From a decision to an intention: the decision reads the intention in a context.",
    },
    MintedEdgeKind {
        name: "supports",
        id: "M7wtdftH9Fe302O_GsY7W2XaEwo_CSYBhr467ItAAVc",
        description: "From a claim, a quotation, a fragment or an intuition to a claim, an intention, a decision, an intuition, an expectation or an edge: a reason to accept, want or rely on the second.",
    },
    MintedEdgeKind {
        name: "disputes",
        id: "LtZn7v6f6oJ3xCIVGSBgvrpvmxeSWW8U3Xd-lokWJOU",
        description: "From a claim to a claim, an expectation or an edge: a reason against the second. Never to a perspective.",
    },
    MintedEdgeKind {
        name: "cites",
        id: "VIvFEygYnVcHPhdV4VjOnVq0wGlhUJQKqPMXuQIE6Cg",
        description: "From any record to any record: the first draws on the second, rests on it as a ruling, or was made in its context.",
    },
    MintedEdgeKind {
        name: "supersedes",
        id: "W6eRfPIc46mkomscuQF0e1_UinWknbFAfP7VOpmWWXQ",
        description: "From a record to an earlier record of its kind: the first replaces the second, which stays readable.",
    },
    MintedEdgeKind {
        name: "assigned_to",
        id: "NNj35xyW4yopKGdf8YvIa7SgF30f27cPIxxrmZOx4zw",
        description: "From an intention to a principal: the principal works toward the intention; several principals may each hold one. An Acceptance on the edge records whether the principal took it up.",
    },
    MintedEdgeKind {
        name: "depends_on",
        id: "HqjbmRJ6sfO1GhSAYlVZzPlihvl52FTVQ9n8xscU09w",
        description: "From a task to a task: the first is not ready until the second is done.",
    },
    MintedEdgeKind {
        name: "subtask_of",
        id: "hR9kJj9eO1ZK_ct0pLDI5FMQ-OC7fqgwk5fEx5KEHvI",
        description: "From a task to a task: the first is part of the second.",
    },
    MintedEdgeKind {
        name: "subscope_of",
        id: "Ek8kcwsSnBe36oyJVzGKzZ91BCDwh4XNSe0haO3Uk1k",
        description: "From a scope to a scope: the first is part of the second. A scope may be part of several; no cycles.",
    },
    MintedEdgeKind {
        name: "worked_in",
        id: "2hQVQZxHUKVOzBPn4FYKwUFPD0tA_71gknUXZ6MaFHc",
        description: "From a task to a scope: the task's work happens in the scope.",
    },
    MintedEdgeKind {
        name: "step_of",
        id: "9-7CrSswDvmjoTLoWstK6TOy-JuX1to1mmDba-qkl_0",
        description: "From any record to a task: the first is a step of the task's checklist.",
    },
    MintedEdgeKind {
        name: "duplicates",
        id: "PXhjHa55jVU-xBhVIEJoUH87tlfjFLz0JW27Ew6bvEw",
        description: "From a task to a task: both are the same work.",
    },
    MintedEdgeKind {
        name: "discovered_from",
        id: "48qdQBiGqLxp9D3Lxp2vTkTX3bZFRZgJ5FCHANTqFOs",
        description: "From a record to the record it surfaced from, or whose words it was made from, such as a message.",
    },
    MintedEdgeKind {
        name: "generated_by",
        id: "GDQr-u1ezjwlvwhGP3LCh5HqhBfO5BY16t4Lpla_dbQ",
        description: "From a record to the activity that made it, such as an import run.",
    },
    MintedEdgeKind {
        name: "concerns",
        id: "nqe-lfE09Si8e1tlDLwPv6z8VlP6CVDgplLSBat6m5M",
        description: "From any record to any record: the first is about the second.",
    },
    MintedEdgeKind {
        name: "mention",
        id: "xc1uDiHXvczj3b_PywBw8B7sT4cRiBuDMIBchYhUOdg",
        description: "From a message to any record: the message's text names the record.",
    },
    MintedEdgeKind {
        name: "anchored_at",
        id: "-YXbTsOG5glYessUHsNZVH1xs1vN-MIvkqAJUzXWQIM",
        description: "From a task to a fragment: the text or code the task is about.",
    },
    MintedEdgeKind {
        name: "relates_to",
        id: "WOrTzjm9F0XXdGd3hIfTa0j0v75SF7mvqX2Lamfk-b8",
        description: "From any record to any record: an association not yet given a kind.",
    },
    MintedEdgeKind {
        name: "governs",
        id: "i4I21wYpbDeRDSsHbBbHqo5U5Su-yYefNm6rs3yVTbs",
        description: "From a decision to a scope: the decision governs the scope's work.",
    },
    MintedEdgeKind {
        name: "stakeholder_of",
        id: "1WuyCu2XRipGI27fCsX-KnTfooDipmqji14L0PoJYwA",
        description: "From a principal to an intention: the principal's perspective on the intention is sought, and it hears of changes to it. It gives no power over the intention's words.",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use ankurah::{policy::DEFAULT_CONTEXT, Node, PermissiveAgent};
    use ankurah_storage_sled::SledStorageEngine;
    use std::sync::Arc;

    /// The kinds of edge are records minted with `EdgeKind`, so its mint brings them, each
    /// under the id the table declares for it.
    #[tokio::test]
    async fn first_use_installs_every_edge_kind_under_its_declared_id() {
        let node = Node::new_durable(Arc::new(SledStorageEngine::new_test().unwrap()), PermissiveAgent::new());
        node.wait_ready().await.unwrap();
        let context = node.context_async(DEFAULT_CONTEXT).await.unwrap();
        let kinds = context.fetch::<EdgeKind>("true").await.unwrap();
        let mut read: Vec<(String, String, String)> =
            kinds.iter().map(|kind| (kind.name().unwrap(), kind.id().to_base64(), kind.description().unwrap())).collect();
        let mut table: Vec<(String, String, String)> =
            EDGE_KINDS.iter().map(|kind| (kind.name.to_owned(), kind.id.to_owned(), kind.description.to_owned())).collect();
        read.sort();
        table.sort();
        assert_eq!(read, table);
    }
}
