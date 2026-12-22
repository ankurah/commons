//! A record's title and its description are components of their own on the record's entity, the
//! same two for every kind of record.
#![cfg(all(feature = "records", feature = "scopes", feature = "work"))]

use std::sync::Arc;

use ankurah::{policy::DEFAULT_CONTEXT, property::Json, Context, Node, PermissiveAgent};
use ankurah_commons::{
    records::{Description, Title},
    scopes::Scope,
    work::{Task, TaskStatus},
};
use ankurah_storage_sled::SledStorageEngine;

async fn context() -> Context {
    let node = Node::new_durable(Arc::new(SledStorageEngine::new_test().unwrap()), PermissiveAgent::new());
    node.wait_ready().await.unwrap();
    node.context_async(DEFAULT_CONTEXT).await.unwrap()
}

fn a_task() -> Task {
    Task {
        why: "It is knee high.".into(),
        done_when: "No blade is longer than a finger.".into(),
        status: TaskStatus::Open,
        hold: None,
        priority: None,
        labels: Json::new(serde_json::json!([])),
    }
}

fn titled(title: &str) -> Title {
    Title { title: title.into() }
}

fn described(description: &str) -> Description {
    Description { description: description.into() }
}

#[tokio::test]
async fn one_fetch_by_title_reads_a_task_with_its_title_and_its_description() {
    let context = context().await;
    let transaction = context.begin();
    let mowing =
        transaction.create(&(a_task(), titled("Mow the lawn"), described("The back lawn, behind the shed."))).await.unwrap().0.id();
    transaction.create(&(a_task(), titled("Clear the gutter"), described("The north side."))).await.unwrap();
    transaction.commit().await.unwrap();

    let found = context.fetch::<(Task, Title, Description)>("title = 'Mow the lawn'").await.unwrap();
    assert_eq!(found.len(), 1);
    let (task, title, description) = &found[0];
    assert_eq!(task.id(), mowing);
    assert_eq!(task.why().unwrap(), "It is knee high.");
    assert_eq!(title.title().unwrap(), "Mow the lawn");
    assert_eq!(description.description().unwrap(), "The back lawn, behind the shed.");
}

#[tokio::test]
async fn one_query_by_title_finds_records_of_different_kinds() {
    let context = context().await;
    let transaction = context.begin();
    let task = transaction.create(&(a_task(), titled("Mow the lawn"))).await.unwrap().0.id();
    let scope = transaction.create(&(Scope {}, titled("Garden"))).await.unwrap().0.id();
    transaction.create(&(Scope {}, titled("Kitchen"))).await.unwrap();
    transaction.commit().await.unwrap();

    let titles = context.fetch::<Title>("title = 'Mow the lawn' OR title = 'Garden'").await.unwrap();
    let mut found = titles.iter().map(|title| (title.id(), title.title().unwrap())).collect::<Vec<_>>();
    found.sort();
    let mut expected = vec![(task, "Mow the lawn".to_owned()), (scope, "Garden".to_owned())];
    expected.sort();
    assert_eq!(found, expected);
}
