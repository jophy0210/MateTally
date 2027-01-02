CREATE TABLE IF NOT EXISTS account (
    id           TEXT PRIMARY KEY,
    email        TEXT NOT NULL,
    is_admin     INTEGER NOT NULL DEFAULT 0,
    last_seen_at TEXT,
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL,
    deleted_at   TEXT
);
