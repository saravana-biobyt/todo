use crate::events::TodoEvent;
use serde_json::Value;
use sqlx::{PgPool, Row};
use tokio::time::{Duration, sleep};

pub async fn worker(pool: PgPool, worker_id: i32) {
    loop {
        let row = sqlx::query("SELECT last_sequence FROM worker_offset WHERE id = $1")
            .bind(worker_id)
            .fetch_one(&pool)
            .await
            .expect("Failed to fetch worker offset");

        let last_seq: i64 = row.try_get("last_sequence").expect("Invalid last_sequence");

        let events = sqlx::query("SELECT sequence, aggregate_id, payload FROM events WHERE sequence > $1 ORDER BY sequence")
            .bind(last_seq)
            .fetch_all(&pool)
            .await
            .expect("Failed to fetch events");

        let mut max_seq = last_seq;

        for e in events {
            let payload: Value = e.try_get("payload").expect("Invalid payload");
            let event: TodoEvent = serde_json::from_value(payload).expect("Invalid event JSON");
            let aggregate_id: String = e.try_get("aggregate_id").expect("Invalid aggregate_id");
            let sequence: i64 = e.try_get("sequence").expect("Invalid sequence");

            match event {
                TodoEvent::Created { title } => {
                    sqlx::query("INSERT INTO todo_read_model (id, title, completed) VALUES ($1, $2, false) ON CONFLICT DO NOTHING")
                        .bind(&aggregate_id)
                        .bind(&title)
                        .execute(&pool)
                        .await
                        .expect("Failed to insert read model");

                    println!(
                        "Worker {}: Created '{}' (id={})",
                        worker_id, title, aggregate_id
                    );
                }
                TodoEvent::TitleUpdated { title } => {
                    sqlx::query("UPDATE todo_read_model SET title = $1 WHERE id = $2")
                        .bind(&title)
                        .bind(&aggregate_id)
                        .execute(&pool)
                        .await
                        .expect("Failed to update read model");

                    println!(
                        "Worker {}: Updated '{}' (id={})",
                        worker_id, title, aggregate_id
                    );
                }
                TodoEvent::Completed => {
                    sqlx::query("UPDATE todo_read_model SET completed = true WHERE id = $1")
                        .bind(&aggregate_id)
                        .execute(&pool)
                        .await
                        .expect("Failed to update read model");

                    println!("Worker {}: Completed (id={})", worker_id, aggregate_id);
                }
            }

            if sequence > max_seq {
                max_seq = sequence;
            }
        }

        sqlx::query("UPDATE worker_offset SET last_sequence = $1 WHERE id = $2")
            .bind(max_seq)
            .bind(worker_id)
            .execute(&pool)
            .await
            .expect("Failed to update worker offset");

        sleep(Duration::from_secs(2)).await;
    }
}
