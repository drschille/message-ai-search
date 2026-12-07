CREATE TABLE annotations (
    id TEXT PRIMARY KEY NOT NULL,
    passage_id TEXT NOT NULL REFERENCES passage_versions(id),
    kind TEXT NOT NULL CHECK (kind IN ('note', 'highlight')),
    span_id TEXT,
    start_offset INTEGER,
    end_offset INTEGER,
    quote TEXT,
    body TEXT,
    color TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (passage_id, span_id) REFERENCES spans(passage_id, id),
    CHECK (
        (span_id IS NOT NULL AND start_offset IS NULL AND end_offset IS NULL AND quote IS NULL)
        OR
        (span_id IS NULL AND start_offset IS NOT NULL AND end_offset IS NOT NULL AND quote IS NOT NULL)
    )
);

CREATE INDEX annotations_passage_created ON annotations (passage_id, created_at, id);
CREATE INDEX annotations_created ON annotations (created_at, id);
