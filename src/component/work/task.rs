use crate::component::prelude::*;

use crate::support::string_enum;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, strum::Display, strum::EnumString)]
#[strum(serialize_all = "snake_case")]
pub enum TaskStatus {
    Open,
    InProgress,
    OnHold,
    Done,
    Cancelled,
}
string_enum!(TaskStatus);

/// A piece of work someone can pick up and finish. This component says how
/// far along it is, as `status`, and nothing else of the task. On hold means
/// stop working on it: why a task is held is said in a message about it, not
/// in a field.
///
/// What it is called is `Title`, what is to be done is `Description`, why it
/// is to be done is `Reason`, what shows that it is done is
/// `AcceptanceCriteria`, how urgent it is is `Priority`, and its labels are
/// `Labels`, all on the same entity.
///
/// Who filed it is `Created`, whom it waits on is `Assignment`, whether it
/// was accepted when proposed is `Acceptance`, when it can be acted on is
/// `Deferred`, and how it ended is `Closed`, all on the same entity. Each
/// hand-in of it is a `Submission` of its own.
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[component(mint = "task.evpack")]
#[cfg_attr(feature = "no-ffi", component(no_ffi))]
pub struct Task {
    #[active_type(LWW)]
    pub status: TaskStatus,
}

#[cfg(test)]
mod tests {
    use super::{Task, TaskStatus};
    use ankurah::{policy::DEFAULT_CONTEXT, Node, PermissiveAgent};
    use ankurah_storage_sled::SledStorageEngine;
    use std::sync::Arc;

    #[tokio::test]
    async fn a_task_put_on_hold_is_found_by_its_status_and_no_longer_as_in_progress() {
        let node = Node::new_durable(Arc::new(SledStorageEngine::new_test().unwrap()), PermissiveAgent::new());
        let context = node.context_async(DEFAULT_CONTEXT).await.unwrap();
        let transaction = context.begin();
        let held = transaction.create(&Task { status: TaskStatus::InProgress }).await.unwrap().id();
        let worked_on = transaction.create(&Task { status: TaskStatus::InProgress }).await.unwrap().id();
        transaction.commit().await.unwrap();

        let transaction = context.begin();
        context.get::<Task>(held).await.unwrap().edit(&transaction).unwrap().status().unwrap().set(&TaskStatus::OnHold).unwrap();
        transaction.commit().await.unwrap();

        let on_hold = context.fetch::<Task>("status = 'on_hold'").await.unwrap();
        assert_eq!(on_hold.iter().map(|task| (task.id(), task.status().unwrap())).collect::<Vec<_>>(), [(held, TaskStatus::OnHold)]);
        let in_progress = context.fetch::<Task>("status = 'in_progress'").await.unwrap();
        assert_eq!(in_progress.iter().map(|task| task.id()).collect::<Vec<_>>(), [worked_on]);
    }
}
