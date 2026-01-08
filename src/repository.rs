use crate::{domain::TodoAggregate, events::TodoEvent};
use serde_json::Value;
use sqlx::{PgPool, Row};

const SNAPSHOT_INTERVAL: i64 = 5;

pub async fn append_event(pool: &PgPool, id: &str, event: &TodoEvent) -> Result<(), String> {
    let payload: Value = serde_json::to_value(event).map_err(|e| e.to_string())?;

    // Insert event
    sqlx::query("INSERT INTO events (aggregate_id, event_type, payload) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
        .bind(id)
        .bind(format!("{:?}", event))
        .bind(payload)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;

    // Snapshot every 5 events
    let count_row = sqlx::query("SELECT COUNT(*) as count FROM events WHERE aggregate_id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .map_err(|e| e.to_string())?;

    let count: i64 = count_row.try_get("count").map_err(|e| e.to_string())?;

    if count % SNAPSHOT_INTERVAL == 0 {
        let aggregate = load_aggregate(pool, id).await?;
        let agg_payload = serde_json::to_value(&aggregate).map_err(|e| e.to_string())?;

        sqlx::query(
            "INSERT INTO snapshots (aggregate_id, last_sequence, payload) VALUES ($1, $2, $3)
                     ON CONFLICT (aggregate_id) DO UPDATE
                     SET last_sequence = $2, payload = $3, created_at = now()",
        )
        .bind(id)
        .bind(count)
        .bind(agg_payload)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    }

    Ok(())
}

pub async fn load_aggregate(pool: &PgPool, id: &str) -> Result<TodoAggregate, String> {
    // Load snapshot
    let snapshot_row =
        sqlx::query("SELECT payload, last_sequence FROM snapshots WHERE aggregate_id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(|e| e.to_string())?;

    let (mut aggregate, last_seq) = if let Some(row) = snapshot_row {
        let payload: Value = row.try_get("payload").map_err(|e| e.to_string())?;
        let last_sequence: i64 = row.try_get("last_sequence").map_err(|e| e.to_string())?;
        let agg: TodoAggregate = serde_json::from_value(payload).map_err(|e| e.to_string())?;
        (agg, last_sequence)
    } else {
        (TodoAggregate::new(id.to_string()), 0)
    };

    let events = sqlx::query("SELECT sequence, payload FROM events WHERE aggregate_id = $1 AND sequence > $2 ORDER BY sequence")
        .bind(id)
        .bind(last_seq)
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;

    for e in events {
        let payload: Value = e.try_get("payload").map_err(|e| e.to_string())?;
        let ev: TodoEvent = serde_json::from_value(payload).map_err(|e| e.to_string())?;
        aggregate.apply(&ev);
    }

    Ok(aggregate)
}
