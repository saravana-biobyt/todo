-- Event store
CREATE TABLE IF NOT EXISTS events (
    aggregate_id TEXT NOT NULL,
    sequence BIGSERIAL,
    event_type TEXT NOT NULL,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ DEFAULT now(),
    PRIMARY KEY (aggregate_id, sequence)
);

-- Snapshot store
CREATE TABLE IF NOT EXISTS snapshots (
    aggregate_id TEXT PRIMARY KEY,
    last_sequence BIGINT NOT NULL,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ DEFAULT now()
);

-- Read model
CREATE TABLE IF NOT EXISTS todo_read_model (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    completed BOOLEAN NOT NULL
);

-- Worker offset for crash-safe processing
CREATE TABLE IF NOT EXISTS worker_offset (
    id INT PRIMARY KEY DEFAULT 1,
    last_sequence BIGINT NOT NULL
);

INSERT INTO worker_offset (id, last_sequence) VALUES (1, 0)
ON CONFLICT DO NOTHING;
