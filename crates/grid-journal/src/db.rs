//! Opening the database and applying versioned migrations.

use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, TransactionBehavior};

use crate::Error;

/// One ordered, immutable schema step. Never edit a shipped migration; add a new one.
pub(crate) struct Migration {
    pub version: u32,
    pub name: &'static str,
    pub sql: &'static str,
}

pub(crate) const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    name: "operation_journal",
    sql: include_str!("migrations/0001_operation_journal.sql"),
}];

const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// Opens `path` with the approved settings and brings the schema up to date.
///
/// Fails closed: a newer or altered database is reported, never modified.
pub(crate) fn open(path: &Path) -> Result<Connection, Error> {
    let mut conn = Connection::open(path)?;
    configure(&conn)?;
    let mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
    if !mode.eq_ignore_ascii_case("wal") {
        return Err(Error::WriteAheadLogUnavailable);
    }
    migrate(&mut conn, MIGRATIONS)?;
    Ok(conn)
}

pub(crate) fn open_in_memory() -> Result<Connection, Error> {
    let mut conn = Connection::open_in_memory()?;
    configure(&conn)?;
    migrate(&mut conn, MIGRATIONS)?;
    Ok(conn)
}

fn configure(conn: &Connection) -> Result<(), Error> {
    conn.busy_timeout(BUSY_TIMEOUT)?;
    conn.pragma_update(None, "foreign_keys", true)?;
    // User-created metadata is durable: sync at every commit (ADR-0004 6.2).
    conn.pragma_update(None, "synchronous", "FULL")?;
    Ok(())
}

fn checksum(sql: &str) -> String {
    let mut hasher = grid_hash::Hasher::new();
    hasher.update(sql.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The `schema_migrations` table is the one authority on the schema version.
pub(crate) fn migrate(conn: &mut Connection, migrations: &[Migration]) -> Result<(), Error> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
             version    INTEGER PRIMARY KEY,
             name       TEXT NOT NULL,
             checksum   TEXT NOT NULL,
             applied_at TEXT NOT NULL
         )",
    )?;

    let applied: Vec<(u32, String)> = {
        let mut statement =
            conn.prepare("SELECT version, checksum FROM schema_migrations ORDER BY version")?;
        statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<_, _>>()?
    };
    for (version, recorded) in &applied {
        let Some(known) = migrations.iter().find(|m| m.version == *version) else {
            return Err(Error::SchemaNewer);
        };
        if checksum(known.sql) != *recorded {
            return Err(Error::MigrationChanged { version: *version });
        }
    }

    let latest = applied.last().map_or(0, |(version, _)| *version);
    for migration in migrations.iter().filter(|m| m.version > latest) {
        // One transaction per migration, holding the write lock from the start so two
        // processes cannot both apply it. A failure rolls the whole step back.
        let transaction = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        transaction.execute_batch(migration.sql)?;
        transaction.execute(
            "INSERT INTO schema_migrations (version, name, checksum, applied_at)
             VALUES (?1, ?2, ?3, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
            (migration.version, migration.name, checksum(migration.sql)),
        )?;
        transaction.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const V1: Migration = Migration {
        version: 1,
        name: "one",
        sql: "CREATE TABLE a (x INTEGER);",
    };
    const V2: Migration = Migration {
        version: 2,
        name: "two",
        sql: "CREATE TABLE b (y INTEGER);",
    };

    fn versions(conn: &Connection) -> Vec<u32> {
        let mut statement = conn
            .prepare("SELECT version FROM schema_migrations ORDER BY version")
            .unwrap();
        statement
            .query_map([], |row| row.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    fn table_exists(conn: &Connection, name: &str) -> bool {
        conn.query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            [name],
            |row| row.get::<_, i64>(0),
        )
        .unwrap()
            == 1
    }

    #[test]
    fn a_fresh_database_gets_every_migration_and_foreign_keys() {
        let conn = open_in_memory().unwrap();
        assert_eq!(versions(&conn), [1]);
        assert!(table_exists(&conn, "operation_logs"));
        assert!(table_exists(&conn, "operation_items"));
        let enforced: i64 = conn
            .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
            .unwrap();
        assert_eq!(enforced, 1);
    }

    #[test]
    fn migrating_twice_changes_nothing() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn, &[V1, V2]).unwrap();
        migrate(&mut conn, &[V1, V2]).unwrap();
        assert_eq!(versions(&conn), [1, 2]);
    }

    #[test]
    fn upgrading_from_a_previous_version_keeps_existing_data() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn, &[V1]).unwrap();
        conn.execute("INSERT INTO a (x) VALUES (42)", []).unwrap();
        migrate(&mut conn, &[V1, V2]).unwrap();
        assert_eq!(versions(&conn), [1, 2]);
        assert!(table_exists(&conn, "b"));
        let kept: i64 = conn.query_row("SELECT x FROM a", [], |r| r.get(0)).unwrap();
        assert_eq!(kept, 42);
    }

    #[test]
    fn a_changed_migration_is_rejected() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn, &[V1]).unwrap();
        let edited = Migration {
            sql: "CREATE TABLE a (x INTEGER, z TEXT);",
            ..V1
        };
        assert!(matches!(
            migrate(&mut conn, &[edited]),
            Err(Error::MigrationChanged { version: 1 })
        ));
    }

    #[test]
    fn a_database_from_a_newer_version_is_rejected_and_untouched() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn, &[V1, V2]).unwrap();
        assert!(matches!(migrate(&mut conn, &[V1]), Err(Error::SchemaNewer)));
        assert_eq!(versions(&conn), [1, 2]);
        assert!(table_exists(&conn, "b"));
    }

    #[test]
    fn a_failing_migration_rolls_back_completely() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn, &[V1]).unwrap();
        let broken = Migration {
            version: 2,
            name: "broken",
            sql: "CREATE TABLE half (z INTEGER); THIS IS NOT SQL;",
        };
        assert!(migrate(&mut conn, &[V1, broken]).is_err());
        assert_eq!(versions(&conn), [1]);
        assert!(!table_exists(&conn, "half"), "the partial step was kept");
        // The database is still usable and can take a corrected migration.
        migrate(&mut conn, &[V1, V2]).unwrap();
        assert_eq!(versions(&conn), [1, 2]);
    }
}
