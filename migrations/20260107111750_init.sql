-- Add migration script here
-- =========================
-- EVENT STORE TABLE
-- =========================
CREATE TABLE events (
    aggregate_id TEXT NOT NULL,
    sequence BIGINT NOT NULL,
    event_type TEXT NOT NULL,
    payload JSONB NOT NULL,
    metadata JSONB NOT NULL,
    idempotency_key TEXT,
    created_at TIMESTAMPTZ DEFAULT now(),
    PRIMARY KEY (aggregate_id, sequence)
);

-- =========================
-- SNAPSHOT TABLE
-- =========================
CREATE TABLE snapshots (
    aggregate_id TEXT PRIMARY KEY,
    last_sequence BIGINT NOT NULL,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ DEFAULT now()
);

-- =========================
-- READ MODEL (QUERY SIDE)
-- =========================
CREATE TABLE todo_read_model (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    completed BOOLEAN NOT NULL
);
