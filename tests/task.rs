//! A task is made of parts, each a component on the task's own entity: `Task` says its status, and
//! the general components of `records` say the rest.
#![cfg(all(feature = "records", feature = "work"))]

use std::sync::Arc;

use ankurah::{policy::DEFAULT_CONTEXT, property::Json, Node, PermissiveAgent};
use ankurah_commons::{
    records::{AcceptanceCriteria, Description, Labels, Priority, Reason, Title},
    work::{Task, TaskStatus},
};
use ankurah_storage_sled::SledStorageEngine;

#[tokio::test]
async fn one_fetch_reads_a_task_with_every_part_of_it() {
    let node = Node::new_durable(Arc::new(SledStorageEngine::new_test().unwrap()), PermissiveAgent::new());
    node.wait_ready().await.unwrap();
    let context = node.context_async(DEFAULT_CONTEXT).await.unwrap();
    let transaction = context.begin();
    let mowing = transaction
        .create(&(
            Task { status: TaskStatus::InProgress, hold: None },
            Title { title: "Mow the lawn".into() },
            Description { description: "The back lawn, behind the shed.".into() },
            Reason { reason: "It is knee high.".into() },
            AcceptanceCriteria { criteria: "No blade is longer than a finger.".into() },
            Priority { priority: Some(0) },
            Labels { labels: Json::new(serde_json::json!(["garden"])) },
        ))
        .await
        .unwrap()
        .0
        .id();
    transaction
        .create(&(
            Task { status: TaskStatus::InProgress, hold: None },
            Title { title: "Clear the gutter".into() },
            Description { description: "The north side.".into() },
            Reason { reason: "It overflows when it rains.".into() },
            AcceptanceCriteria { criteria: "Water runs to the downpipe.".into() },
            Priority { priority: Some(1) },
            Labels { labels: Json::new(serde_json::json!(["roof"])) },
        ))
        .await
        .unwrap();
    transaction.commit().await.unwrap();

    type Parts = (Task, Title, Description, Reason, AcceptanceCriteria, Priority, Labels);
    let found = context.fetch::<Parts>("status = 'in_progress' AND priority = 0").await.unwrap();
    assert_eq!(found.len(), 1);
    let (task, title, description, reason, criteria, priority, labels) = &found[0];
    assert_eq!(task.id(), mowing);
    assert_eq!(task.status().unwrap(), TaskStatus::InProgress);
    assert_eq!(title.title().unwrap(), "Mow the lawn");
    assert_eq!(description.description().unwrap(), "The back lawn, behind the shed.");
    assert_eq!(reason.reason().unwrap(), "It is knee high.");
    assert_eq!(criteria.criteria().unwrap(), "No blade is longer than a finger.");
    assert_eq!(priority.priority().unwrap(), Some(0));
    assert_eq!(labels.labels().unwrap(), Json::new(serde_json::json!(["garden"])));
}
