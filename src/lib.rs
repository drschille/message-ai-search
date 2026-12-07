//! Local sermon storage and search.

mod corpus;
mod query;
mod reading;
mod search;

pub use corpus::{PassageInput, SermonInput};
pub use reading::{Citation, Passage, Sermon, Span};
pub use search::{SearchHit, SearchPage};

use std::{fmt, path::Path};

use rusqlite::{Connection, TransactionBehavior};

#[derive(Debug)]
pub enum StoreError {
    InvalidInput(&'static str),
    Database(rusqlite::Error),
}

impl fmt::Display for StoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(message) => formatter.write_str(message),
            Self::Database(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidInput(_) => None,
            Self::Database(error) => Some(error),
        }
    }
}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error)
    }
}

/// A SQLite store for sermons and their searchable and historical passages.
pub struct ReadStore {
    db: Connection,
}

impl ReadStore {
    /// Open or create a store and apply pending migrations.
    pub fn open(path: impl AsRef<Path>) -> rusqlite::Result<Self> {
        let mut db = Connection::open(path)?;
        db.pragma_update(None, "foreign_keys", true)?;
        let migration = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version: i32 = migration.pragma_query_value(None, "user_version", |row| row.get(0))?;
        match version {
            0 => {
                migration.execute_batch(include_str!("schema.sql"))?;
                migration.pragma_update(None, "user_version", 1)?;
            }
            1 => {}
            _ => return Err(rusqlite::Error::InvalidQuery),
        }
        migration.commit()?;
        query::prepare_tokenizer(&db)?;
        Ok(Self { db })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_sqlite_supports_fts5() -> rusqlite::Result<()> {
        let db = Connection::open_in_memory()?;
        db.execute_batch("CREATE VIRTUAL TABLE probe USING fts5(text)")
    }

    #[test]
    fn migration_initializes_and_reopens_database() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.sqlite");
        let store = ReadStore::open(&path).unwrap();
        store.db.execute(
            "INSERT INTO sermons (source_key, title, date_code) VALUES ('fixture', 'Title', '00-0000')",
            [],
        ).unwrap();
        drop(store);
        let store = ReadStore::open(path).unwrap();
        assert_eq!(
            store
                .db
                .pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0))
                .unwrap(),
            1
        );
        assert_eq!(
            store
                .db
                .query_row("SELECT count(*) FROM sermons", [], |row| row
                    .get::<_, i32>(0))
                .unwrap(),
            1
        );
        store
            .db
            .prepare("SELECT * FROM passage_search WHERE passage_search MATCH 'test'")
            .unwrap();
    }
}
