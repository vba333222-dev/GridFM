//! The operation journal: one `operation_logs` row per operation, one
//! `operation_items` row per file it touches.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension};

use crate::{Error, db};

/// What kind of operation a row records. Mirrors the values in `database-design.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum OperationType {
    Copy,
}

impl OperationType {
    fn as_str(self) -> &'static str {
        match self {
            OperationType::Copy => "copy",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Initiator {
    User,
    Automation,
    System,
}

impl Initiator {
    fn as_str(self) -> &'static str {
        match self {
            Initiator::User => "user",
            Initiator::Automation => "automation",
            Initiator::System => "system",
        }
    }
}

/// How an operation ended. `Planned` and `Running` are states, not outcomes, so
/// [`Journal::finish`] refuses them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Planned,
    Running,
    Succeeded,
    Partial,
    Failed,
    Cancelled,
}

impl Status {
    fn as_str(self) -> &'static str {
        match self {
            Status::Planned => "planned",
            Status::Running => "running",
            Status::Succeeded => "succeeded",
            Status::Partial => "partial",
            Status::Failed => "failed",
            Status::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemStatus {
    Pending,
    Succeeded,
    Failed,
    Skipped,
    Partial,
}

impl ItemStatus {
    fn as_str(self) -> &'static str {
        match self {
            ItemStatus::Pending => "pending",
            ItemStatus::Succeeded => "succeeded",
            ItemStatus::Failed => "failed",
            ItemStatus::Skipped => "skipped",
            ItemStatus::Partial => "partial",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationId(String);

impl OperationId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemId(String);

impl ItemId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// An operation that was `running` when the journal was opened: the program stopped
/// before it finished. What it left behind is unknown until the caller checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interrupted {
    pub operation_id: OperationId,
    pub operation_type: String,
    pub started_at: String,
    /// Only items that never completed.
    pub items: Vec<InterruptedItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterruptedItem {
    pub destination: Option<String>,
    pub recovery_metadata: Option<String>,
}

pub struct Journal {
    conn: Connection,
}

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ', 'now')";

impl Journal {
    /// Opens or creates the journal database at `path`, migrating it if needed.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Error> {
        Ok(Self {
            conn: db::open(path.as_ref())?,
        })
    }

    pub fn open_in_memory() -> Result<Self, Error> {
        Ok(Self {
            conn: db::open_in_memory()?,
        })
    }

    /// Records the start of an operation, durably, before any work is done.
    pub fn begin(
        &mut self,
        operation_type: OperationType,
        initiator: Initiator,
    ) -> Result<OperationId, Error> {
        let id = self.conn.query_row(
            &format!(
                "INSERT INTO operation_logs
                   (id, operation_type, initiator_type, status, started_at, undo_state, created_at)
                 VALUES (lower(hex(randomblob(16))), ?1, ?2, 'running', {NOW}, 'not_available', {NOW})
                 RETURNING id"
            ),
            (operation_type.as_str(), initiator.as_str()),
            |row| row.get(0),
        )?;
        Ok(OperationId(id))
    }

    /// Records one file the operation will touch, as `pending`. `destination` and
    /// `recovery_metadata` are opaque to the journal; keep them minimal and free of
    /// secrets and file contents.
    pub fn add_item(
        &mut self,
        operation: &OperationId,
        destination: Option<&str>,
        recovery_metadata: Option<&str>,
    ) -> Result<ItemId, Error> {
        let id = self.conn.query_row(
            "INSERT INTO operation_items
               (id, operation_id, destination_uri, result_status, recovery_metadata_json)
             VALUES (lower(hex(randomblob(16))), ?1, ?2, 'pending', ?3)
             RETURNING id",
            (operation.as_str(), destination, recovery_metadata),
            |row| row.get(0),
        )?;
        Ok(ItemId(id))
    }

    /// Records how an item ended. Fails if it already ended or `status` is `Pending`.
    pub fn complete_item(
        &mut self,
        item: &ItemId,
        status: ItemStatus,
        error_code: Option<&str>,
        bytes: Option<u64>,
    ) -> Result<(), Error> {
        if status == ItemStatus::Pending {
            return Err(Error::InvalidState);
        }
        let bytes = bytes
            .map(i64::try_from)
            .transpose()
            .map_err(|_| Error::InvalidState)?;
        let changed = self.conn.execute(
            &format!(
                "UPDATE operation_items
                 SET result_status = ?2, error_code = ?3, bytes_processed = ?4, completed_at = {NOW}
                 WHERE id = ?1 AND result_status = 'pending'"
            ),
            (item.as_str(), status.as_str(), error_code, bytes),
        )?;
        require_one(changed)
    }

    /// Records how a running operation ended. Fails if it is not running.
    pub fn finish(&mut self, operation: &OperationId, status: Status) -> Result<(), Error> {
        if matches!(status, Status::Planned | Status::Running) {
            return Err(Error::InvalidState);
        }
        let changed = self.conn.execute(
            &format!(
                "UPDATE operation_logs SET status = ?2, finished_at = {NOW}
                 WHERE id = ?1 AND status = 'running'"
            ),
            (operation.as_str(), status.as_str()),
        )?;
        require_one(changed)
    }

    /// Operations that were left `running`, oldest first. Read-only: call
    /// [`Journal::abandon`] once an operation has been dealt with, not before, so a
    /// crash during cleanup does not lose the record.
    pub fn interrupted(&self) -> Result<Vec<Interrupted>, Error> {
        let mut operations = self.conn.prepare(
            "SELECT id, operation_type, started_at FROM operation_logs
             WHERE status = 'running' ORDER BY started_at, id",
        )?;
        let mut items = self.conn.prepare(
            "SELECT destination_uri, recovery_metadata_json FROM operation_items
             WHERE operation_id = ?1 AND result_status = 'pending' ORDER BY id",
        )?;
        let rows = operations.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get(1)?, row.get(2)?))
        })?;
        let mut found = Vec::new();
        for row in rows {
            let (id, operation_type, started_at) = row?;
            let items = items
                .query_map([&id], |row| {
                    Ok(InterruptedItem {
                        destination: row.get(0)?,
                        recovery_metadata: row.get(1)?,
                    })
                })?
                .collect::<Result<_, _>>()?;
            found.push(Interrupted {
                operation_id: OperationId(id),
                operation_type,
                started_at,
                items,
            });
        }
        Ok(found)
    }

    /// Marks an interrupted operation `failed`, and its unfinished items `failed` with
    /// the error code `interrupted`. Does nothing to files.
    pub fn abandon(&mut self, operation: &OperationId) -> Result<(), Error> {
        let transaction = self.conn.transaction()?;
        let running: Option<String> = transaction
            .query_row(
                "SELECT id FROM operation_logs WHERE id = ?1 AND status = 'running'",
                [operation.as_str()],
                |row| row.get(0),
            )
            .optional()?;
        if running.is_none() {
            return Err(Error::InvalidState);
        }
        transaction.execute(
            &format!(
                "UPDATE operation_items
                 SET result_status = 'failed', error_code = 'interrupted', completed_at = {NOW}
                 WHERE operation_id = ?1 AND result_status = 'pending'"
            ),
            [operation.as_str()],
        )?;
        transaction.execute(
            &format!(
                "UPDATE operation_logs SET status = 'failed', finished_at = {NOW} WHERE id = ?1"
            ),
            [operation.as_str()],
        )?;
        transaction.commit()?;
        Ok(())
    }
}

fn require_one(changed: usize) -> Result<(), Error> {
    if changed == 1 {
        Ok(())
    } else {
        Err(Error::InvalidState)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row<T: rusqlite::types::FromSql>(journal: &Journal, sql: &str, id: &str) -> T {
        journal.conn.query_row(sql, [id], |r| r.get(0)).unwrap()
    }

    #[test]
    fn a_successful_operation_is_recorded_end_to_end() {
        let mut journal = Journal::open_in_memory().unwrap();
        let operation = journal.begin(OperationType::Copy, Initiator::User).unwrap();
        let item = journal
            .add_item(&operation, Some("dest"), Some("{}"))
            .unwrap();
        journal
            .complete_item(&item, ItemStatus::Succeeded, None, Some(1234))
            .unwrap();
        journal.finish(&operation, Status::Succeeded).unwrap();

        let status: String = row(
            &journal,
            "SELECT status FROM operation_logs WHERE id = ?1",
            operation.as_str(),
        );
        assert_eq!(status, "succeeded");
        let finished: Option<String> = row(
            &journal,
            "SELECT finished_at FROM operation_logs WHERE id = ?1",
            operation.as_str(),
        );
        assert!(finished.is_some());
        let bytes: i64 = row(
            &journal,
            "SELECT bytes_processed FROM operation_items WHERE id = ?1",
            item.as_str(),
        );
        assert_eq!(bytes, 1234);
        assert!(journal.interrupted().unwrap().is_empty());
    }

    #[test]
    fn ids_are_distinct_and_timestamps_are_utc() {
        let mut journal = Journal::open_in_memory().unwrap();
        let a = journal.begin(OperationType::Copy, Initiator::User).unwrap();
        let b = journal
            .begin(OperationType::Copy, Initiator::System)
            .unwrap();
        assert_ne!(a, b);
        assert_eq!(a.as_str().len(), 32);
        let started: String = row(
            &journal,
            "SELECT started_at FROM operation_logs WHERE id = ?1",
            a.as_str(),
        );
        assert!(started.ends_with('Z') && started.contains('T'), "{started}");
    }

    #[test]
    fn an_operation_or_item_cannot_end_twice() {
        let mut journal = Journal::open_in_memory().unwrap();
        let operation = journal.begin(OperationType::Copy, Initiator::User).unwrap();
        let item = journal.add_item(&operation, None, None).unwrap();
        journal
            .complete_item(&item, ItemStatus::Failed, Some("exists"), None)
            .unwrap();
        assert!(matches!(
            journal.complete_item(&item, ItemStatus::Succeeded, None, None),
            Err(Error::InvalidState)
        ));
        journal.finish(&operation, Status::Failed).unwrap();
        assert!(matches!(
            journal.finish(&operation, Status::Succeeded),
            Err(Error::InvalidState)
        ));
        let code: Option<String> = row(
            &journal,
            "SELECT error_code FROM operation_items WHERE id = ?1",
            item.as_str(),
        );
        assert_eq!(code.as_deref(), Some("exists"));
    }

    #[test]
    fn states_that_are_not_outcomes_are_refused() {
        let mut journal = Journal::open_in_memory().unwrap();
        let operation = journal.begin(OperationType::Copy, Initiator::User).unwrap();
        let item = journal.add_item(&operation, None, None).unwrap();
        for status in [Status::Planned, Status::Running] {
            assert!(matches!(
                journal.finish(&operation, status),
                Err(Error::InvalidState)
            ));
        }
        assert!(matches!(
            journal.complete_item(&item, ItemStatus::Pending, None, None),
            Err(Error::InvalidState)
        ));
        assert_eq!(journal.interrupted().unwrap().len(), 1, "still running");
    }

    #[test]
    fn an_item_needs_a_real_operation() {
        let mut journal = Journal::open_in_memory().unwrap();
        let missing = OperationId("0".repeat(32));
        assert!(journal.add_item(&missing, None, None).is_err());
    }

    #[test]
    fn interrupted_lists_only_unfinished_work_and_abandon_closes_it() {
        let mut journal = Journal::open_in_memory().unwrap();
        let done = journal.begin(OperationType::Copy, Initiator::User).unwrap();
        journal.finish(&done, Status::Succeeded).unwrap();

        let operation = journal.begin(OperationType::Copy, Initiator::User).unwrap();
        let finished_item = journal.add_item(&operation, Some("one"), None).unwrap();
        journal
            .complete_item(&finished_item, ItemStatus::Succeeded, None, Some(1))
            .unwrap();
        journal
            .add_item(&operation, Some("two"), Some("{\"temporary\":true}"))
            .unwrap();

        let found = journal.interrupted().unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].operation_id, operation);
        assert_eq!(found[0].operation_type, "copy");
        assert_eq!(
            found[0].items,
            [InterruptedItem {
                destination: Some("two".into()),
                recovery_metadata: Some("{\"temporary\":true}".into()),
            }]
        );
        // Listing does not change anything, so it can be repeated after a crash.
        assert_eq!(journal.interrupted().unwrap(), found);

        journal.abandon(&operation).unwrap();
        assert!(journal.interrupted().unwrap().is_empty());
        let code: Option<String> = journal
            .conn
            .query_row(
                "SELECT error_code FROM operation_items WHERE destination_uri = 'two'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(code.as_deref(), Some("interrupted"));
        let kept: String = row(
            &journal,
            "SELECT result_status FROM operation_items WHERE id = ?1",
            finished_item.as_str(),
        );
        assert_eq!(kept, "succeeded", "completed items are left alone");
        assert!(matches!(
            journal.abandon(&operation),
            Err(Error::InvalidState)
        ));
    }
}
