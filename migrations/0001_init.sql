-- PersonalOS Milestone 0 — initial schema.
-- Illustrative baseline from briefing §29, extended so canonical object state
-- (origin, provenance, content, tags) is durable and schema-versioned.
--
-- Rule: canonical data = original content + metadata + version/provenance.
-- Derived state (embeddings, thumbnails, summaries) is NEVER stored here (§2.6).

CREATE TABLE objects (
    id                 TEXT PRIMARY KEY,
    object_type        TEXT NOT NULL,
    schema_version     INTEGER NOT NULL,
    current_version_id TEXT,
    created_at         TEXT NOT NULL,
    updated_at         TEXT NOT NULL,
    origin_json        TEXT NOT NULL,
    control_state      TEXT NOT NULL,
    persistence        TEXT NOT NULL,
    content_json       TEXT NOT NULL,
    provenance_json    TEXT NOT NULL DEFAULT '[]',
    tags_json          TEXT NOT NULL DEFAULT '[]'
);

CREATE TABLE object_versions (
    id                TEXT PRIMARY KEY,
    object_id         TEXT NOT NULL REFERENCES objects(id),
    blob_hash         TEXT,
    media_type        TEXT NOT NULL,
    size_bytes        INTEGER,
    created_at        TEXT NOT NULL,
    parent_version_id TEXT
);
CREATE INDEX idx_versions_object ON object_versions(object_id);

CREATE TABLE activities (
    id            TEXT PRIMARY KEY,
    title         TEXT NOT NULL,
    status        TEXT NOT NULL,
    ui_state_json TEXT NOT NULL DEFAULT '{}',
    created_at    TEXT NOT NULL,
    updated_at    TEXT NOT NULL
);

CREATE TABLE activity_objects (
    activity_id TEXT NOT NULL REFERENCES activities(id),
    object_id   TEXT NOT NULL REFERENCES objects(id),
    role        TEXT,
    PRIMARY KEY (activity_id, object_id)
);

CREATE TABLE capability_grants (
    id             TEXT PRIMARY KEY,
    principal      TEXT NOT NULL,
    activity_id    TEXT,
    capability     TEXT NOT NULL,
    resource_json  TEXT NOT NULL,
    risk           TEXT NOT NULL,
    duration_json  TEXT NOT NULL,
    uses_remaining INTEGER,
    delegable      INTEGER NOT NULL DEFAULT 0,
    created_at     TEXT NOT NULL
);
CREATE INDEX idx_grants_principal ON capability_grants(principal);

CREATE TABLE events (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    event_type     TEXT NOT NULL,
    principal      TEXT,
    activity_id    TEXT,
    object_id      TEXT,
    user_confirmed INTEGER NOT NULL DEFAULT 0,
    payload_json   TEXT NOT NULL DEFAULT 'null',
    created_at     TEXT NOT NULL
);
CREATE INDEX idx_events_created ON events(created_at);
