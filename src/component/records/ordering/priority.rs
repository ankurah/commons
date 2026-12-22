use crate::component::prelude::*;

/// How urgent a record is among others, such as a task among the tasks to be
/// done: 0 is the most urgent. Attached when the record is first given a
/// priority; `priority` is none once it no longer has one.
// TODO: not optional, and the component taken off when the record no longer
// has a priority, once Ankurah can remove a component from an entity.
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "priority.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Priority {
    #[active_type(LWW)]
    pub priority: Option<i64>,
}

#[cfg(test)]
mod tests {
    use super::Priority;
    use ankurah::{policy::DEFAULT_CONTEXT, Node, PermissiveAgent};
    use ankurah_storage_sled::SledStorageEngine;
    use std::sync::Arc;

    #[tokio::test]
    async fn a_priority_of_none_and_a_priority_of_0_are_told_apart() {
        let node = Node::new_durable(Arc::new(SledStorageEngine::new_test().unwrap()), PermissiveAgent::new());
        let context = node.context_async(DEFAULT_CONTEXT).await.unwrap();
        let transaction = context.begin();
        let most_urgent = transaction.create(&Priority { priority: Some(0) }).await.unwrap().id();
        let without = transaction.create(&Priority { priority: None }).await.unwrap().id();
        transaction.commit().await.unwrap();

        let at_0 = context.fetch::<Priority>("priority = 0").await.unwrap();
        assert_eq!(at_0.iter().map(|found| (found.id(), found.priority().unwrap())).collect::<Vec<_>>(), [(most_urgent, Some(0))]);
        let at_none = context.fetch::<Priority>("priority IS NULL").await.unwrap();
        assert_eq!(at_none.iter().map(|found| (found.id(), found.priority().unwrap())).collect::<Vec<_>>(), [(without, None)]);
    }
}
