CREATE TABLE sermons (
    id TEXT PRIMARY KEY NOT NULL DEFAULT (lower(hex(randomblob(16)))),
    source_key TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    date_code TEXT NOT NULL
);

CREATE TABLE logical_passages (
    id INTEGER PRIMARY KEY,
    sermon_id TEXT NOT NULL REFERENCES sermons(id),
    source_key TEXT NOT NULL,
    reading_position INTEGER NOT NULL,
    current_version_id TEXT REFERENCES passage_versions(id),
    UNIQUE (sermon_id, source_key)
);

CREATE TABLE passage_versions (
    id TEXT PRIMARY KEY NOT NULL DEFAULT (lower(hex(randomblob(16)))),
    logical_id INTEGER NOT NULL REFERENCES logical_passages(id),
    text TEXT NOT NULL,
    title TEXT NOT NULL,
    date_code TEXT NOT NULL,
    passage_number INTEGER NOT NULL CHECK (passage_number >= 1)
);

CREATE TABLE spans (
    passage_id TEXT NOT NULL REFERENCES passage_versions(id),
    position INTEGER NOT NULL,
    id TEXT NOT NULL DEFAULT (lower(hex(randomblob(16)))),
    start_offset INTEGER NOT NULL,
    end_offset INTEGER NOT NULL CHECK (end_offset > start_offset),
    PRIMARY KEY (passage_id, position),
    UNIQUE (passage_id, id)
);

CREATE VIRTUAL TABLE passage_search USING fts5(passage_id UNINDEXED, text, tokenize = 'unicode61');
