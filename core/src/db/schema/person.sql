CREATE TABLE IF NOT EXISTS person (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    nickname   TEXT,
    notes      TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);
