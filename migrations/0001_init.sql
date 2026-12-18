-- 全テーブルで更新者・更新日時を記録。削除は論理削除(deleted_at)。
CREATE TABLE participants (
    discord_id   TEXT PRIMARY KEY,
    display_name TEXT NOT NULL,
    joined_at    TEXT NOT NULL,
    active       INTEGER NOT NULL DEFAULT 1,
    updated_by   TEXT,
    updated_at   TEXT NOT NULL,
    deleted_at   TEXT
);

CREATE TABLE date_options (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    date       TEXT NOT NULL UNIQUE,                -- YYYY-MM-DD
    status     TEXT NOT NULL DEFAULT 'candidate'
               CHECK (status IN ('candidate', 'confirmed', 'excluded')),
    created_by TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_by TEXT,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE availability (
    discord_id TEXT NOT NULL,
    option_id  INTEGER NOT NULL,
    answer     TEXT NOT NULL CHECK (answer IN ('o', 'tri', 'x')), -- ○ / △ / ×
    updated_by TEXT,
    updated_at TEXT NOT NULL,
    deleted_at TEXT,
    PRIMARY KEY (discord_id, option_id)             -- upsertで同時更新でも競合しない
);

CREATE TABLE places (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    name       TEXT NOT NULL,
    url        TEXT,
    address    TEXT,
    summary    TEXT,
    note       TEXT,
    created_by TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_by TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    version    INTEGER NOT NULL DEFAULT 1,          -- 楽観ロック
    deleted_at TEXT
);

CREATE TABLE decisions (
    key        TEXT PRIMARY KEY,
    value      TEXT NOT NULL,
    decided_by TEXT NOT NULL,
    decided_at TEXT NOT NULL,
    updated_by TEXT,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE bot_state (
    key        TEXT PRIMARY KEY,                    -- 例: pinned_channel_id, pinned_message_id
    value      TEXT NOT NULL,
    updated_by TEXT,
    updated_at TEXT NOT NULL
);
