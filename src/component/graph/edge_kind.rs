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
        id: "qDkpuuDGx5df6JCnnDJHbu-Mhq766GnOqwrXKEb1aWc",
        description: "From a task, a scope or an intention to an intention: the first is for the sake of the second. Many to many; no cycles among intentions.",
    },
    MintedEdgeKind {
        name: "interprets",
        id: "wsTg6bN2YnZX5sYLWIyuqziON78xF07n_dAMi5V-WjA",
        description: "From a decision to an intention: the decision reads the intention in a context.",
    },
    MintedEdgeKind {
        name: "supports",
        id: "QZE4MHQfjMe3bo8ENom01RnhR2zTfojHLFmXvYO4gxk",
        description: "From a claim, a quotation, a fragment or an intuition to a claim, an intention, a decision, an intuition, an expectation or an edge: a reason to accept, want or rely on the second.",
    },
    MintedEdgeKind {
        name: "disputes",
        id: "CwVnaR0ifnDG1yoyKwJcnksLyuPSEHgkrX5rsIje1tI",
        description: "From a claim to a claim, an expectation or an edge: a reason against the second. Never to a perspective.",
    },
    MintedEdgeKind {
        name: "cites",
        id: "OlzaEJvM9QzAuFLqhCUpIUpgahuByfo1x8PGm5JjoY4",
        description: "From any record to any record: the first draws on the second, rests on it as a ruling, or was made in its context.",
    },
    MintedEdgeKind {
        name: "supersedes",
        id: "DuOw5tlxK7y0-QBlMw6n17MM323yMvDLfL8Ja-J5_Qc",
        description: "From a record to an earlier record of its kind: the first replaces the second, which stays readable.",
    },
    MintedEdgeKind {
        name: "assigned_to",
        id: "arOeXcm3Dhy0xPv7TbsL_XviXDtizr4lWcXiT2Mwr4A",
        description: "From an intention to a principal: the principal works toward the intention; several principals may each hold one. An Acceptance on the edge records whether the principal took it up.",
    },
    MintedEdgeKind {
        name: "depends_on",
        id: "wGROWxks7zYMEQvhGYpmxnwr7JT0IjYVeQgEtHEMfu8",
        description: "From a task to a task: the first is not ready until the second is done.",
    },
    MintedEdgeKind {
        name: "subtask_of",
        id: "BBaq6087raEkk8ABMnFv4nExflCD5Yg7ibnZIysLRl0",
        description: "From a task to a task: the first is part of the second.",
    },
    MintedEdgeKind {
        name: "subscope_of",
        id: "r2kgy3aQrDNO1eu0dM2Y7lTJs8GeQ3kQkCuxar0rZmE",
        description: "From a scope to a scope: the first is part of the second. A scope may be part of several; no cycles.",
    },
    MintedEdgeKind {
        name: "worked_in",
        id: "9I_i63_oKX0M7SFtlHKkoGXqnkZ4ZKjsvgDxupYN64I",
        description: "From a task to a scope: the task's work happens in the scope.",
    },
    MintedEdgeKind {
        name: "step_of",
        id: "LhpyYjbGv7n-3mf4dw8SkSAokXH6-amHAR9eq7oQQgg",
        description: "From any record to a task: the first is a step of the task's checklist.",
    },
    MintedEdgeKind {
        name: "duplicates",
        id: "Kls4ElQ1gDnx9edW_W_pn9bLIsNC4wSLUv7KmYRFalQ",
        description: "From a task to a task: both are the same work.",
    },
    MintedEdgeKind {
        name: "discovered_from",
        id: "aCoJ8DpVM_N6qrAh0Kxs2NQM06v9hz6z2VgUfblZUsE",
        description: "From a record to the record it surfaced from, or whose words it was made from, such as a message.",
    },
    MintedEdgeKind {
        name: "generated_by",
        id: "7Fd0Vk_qkZt7Sg3ayf4_zj5OKSCXDBM5kvQEEJudUzs",
        description: "From a record to the activity that made it, such as an import run.",
    },
    MintedEdgeKind {
        name: "concerns",
        id: "7mV6n7UwnkKT2PH1AZFRbsE5ykwY8QTqYMzvND-yPd8",
        description: "From any record to any record: the first is about the second.",
    },
    MintedEdgeKind {
        name: "mention",
        id: "-T0XxberxaUe7NjyIKZKpIYkrig5EjVTFsMQZt19V0E",
        description: "From a message to any record: the message's text names the record.",
    },
    MintedEdgeKind {
        name: "anchored_at",
        id: "tXd1151lINeVyH7qkHo2uD_nX1pDvsz1Yn32LWdxzr8",
        description: "From a task to a fragment: the text or code the task is about.",
    },
    MintedEdgeKind {
        name: "relates_to",
        id: "jYyIs7AGcF6OiJAIfOF-oHG6fj2M5TRtaIphg2-lcX4",
        description: "From any record to any record: an association not yet given a kind.",
    },
    MintedEdgeKind {
        name: "governs",
        id: "HkXdWAzfbRJAK1TxZa9BNch3LFlRCOIKkSFPLWyicto",
        description: "From a decision to a scope: the decision governs the scope's work.",
    },
    MintedEdgeKind {
        name: "stakeholder_of",
        id: "Qv83Bl6wIRtjgq_qqbvElb9rW-LyQPEc_Kpk9fH-0ZQ",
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
        node.system.create().await.unwrap();
        node.wait_ready().await.unwrap();
        let context = node.context_async(DEFAULT_CONTEXT).await.unwrap();
        let kinds: Vec<EdgeKindView> = context.fetch("true").await.unwrap();
        let mut read: Vec<(String, String, String)> =
            kinds.iter().map(|kind| (kind.name().unwrap(), kind.id().to_base64(), kind.description().unwrap())).collect();
        let mut table: Vec<(String, String, String)> =
            EDGE_KINDS.iter().map(|kind| (kind.name.to_owned(), kind.id.to_owned(), kind.description.to_owned())).collect();
        read.sort();
        table.sort();
        assert_eq!(read, table);
    }
}
