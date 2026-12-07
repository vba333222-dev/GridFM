-- Additive. Operation journal (FR-FILE-007). Holds no file contents.
-- Deviation from database-design.md: `source_file_entry_id` and
-- `destination_provider_id` are omitted because `file_entries` and
-- `storage_providers` do not exist yet; a later migration adds them.
CREATE TABLE operation_logs (
    id             TEXT PRIMARY KEY,
    operation_type TEXT NOT NULL,
    initiator_type TEXT NOT NULL CHECK (initiator_type IN ('user','automation','system')),
    initiator_id   TEXT,
    status         TEXT NOT NULL
        CHECK (status IN ('planned','running','succeeded','partial','failed','cancelled')),
    started_at     TEXT NOT NULL,
    finished_at    TEXT,
    summary_json   TEXT NOT NULL DEFAULT '{}',
    undo_state     TEXT NOT NULL
        CHECK (undo_state IN ('not_available','available','expired','used','partial')),
    created_at     TEXT NOT NULL
);

CREATE INDEX ix_operation_started ON operation_logs(started_at DESC);
CREATE INDEX ix_operation_running ON operation_logs(id) WHERE status = 'running';

CREATE TABLE operation_items (
    id                     TEXT PRIMARY KEY,
    operation_id           TEXT NOT NULL REFERENCES operation_logs(id) ON DELETE CASCADE,
    destination_uri        TEXT,
    result_status          TEXT NOT NULL
        CHECK (result_status IN ('pending','succeeded','failed','skipped','partial')),
    error_code             TEXT,
    recovery_metadata_json TEXT,
    bytes_processed        INTEGER CHECK (bytes_processed IS NULL OR bytes_processed >= 0),
    completed_at           TEXT
);

CREATE INDEX ix_operation_items_operation ON operation_items(operation_id, result_status);
