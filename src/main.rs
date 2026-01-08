mod commands;
mod db;
mod domain;
mod events;
mod repository;
mod worker;

use events::TodoEvent;
use repository::append_event;
use tokio::task;

#[tokio::main]
async fn main() {
    let pool = db::get_pool().await;

    append_event(
        &pool,
        "todo-1",
        &TodoEvent::Created {
            title: "Learn CQRS + ES + Worker Offset".into(),
        },
    )
    .await
    .expect("Failed to append event");

    append_event(
        &pool,
        "todo-1",
        &TodoEvent::Completed,
    )
    .await
    .expect("Failed to append event");

    append_event(
        &pool,
        "todo-2",
        &TodoEvent::Created {
            title: "Test multi-worker safety".into(),
        },
    )
    .await
    .expect("Failed to append event");

    
    for i in 1..=2 {
        let pool_clone = pool.clone();
        task::spawn(async move {
            println!(" Worker {} started", i);
            worker::worker(pool_clone, i).await;
        });
    }

    println!("Todo CQRS system running with workers and snapshots");
    loop {}
}
