//! Local sermon storage and search.

mod annotation;
mod corpus;
pub mod http;
mod query;
mod reading;
mod search;

pub use annotation::{
    Annotation, AnnotationAnchor, AnnotationKind, AnnotationPatch, AnnotationSort, NewAnnotation,
};
pub use corpus::{GuardedWrite, ParagraphReview, PassageInput, SermonInput};
pub use reading::{Citation, Passage, Sermon, Span};
pub use search::{SearchHit, SearchPage};

use std::{fmt, path::Path, time::Duration};

use rusqlite::{Connection, TransactionBehavior};

#[derive(Debug)]
pub enum StoreError {
    InvalidInput(&'static str),
    InvalidAnchor(&'static str),
    NotFound(&'static str),
    Database(rusqlite::Error),
}

impl fmt::Display for StoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(message)
            | Self::InvalidAnchor(message)
            | Self::NotFound(message) => formatter.write_str(message),
            Self::Database(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidInput(_) | Self::InvalidAnchor(_) | Self::NotFound(_) => None,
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
        Self::initialize(Connection::open(path)?)
    }

    pub(crate) fn open_with_busy_timeout(
        path: impl AsRef<Path>,
        wait: Duration,
    ) -> rusqlite::Result<Self> {
        let db = Connection::open(path)?;
        db.busy_timeout(wait)?;
        Self::initialize(db)
    }

    pub(crate) fn check_ready(&self) -> Result<(), StoreError> {
        self.db
            .query_row("SELECT EXISTS (SELECT 1 FROM sermons)", [], |_| Ok(()))?;
        Ok(())
    }

    fn initialize(mut db: Connection) -> rusqlite::Result<Self> {
        db.pragma_update(None, "foreign_keys", true)?;
        let migration = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version: i32 = migration.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if !(0..=2).contains(&version) {
            return Err(rusqlite::Error::InvalidQuery);
        }
        if version == 0 {
            migration.execute_batch(include_str!("schema.sql"))?;
        }
        if version < 2 {
            migration.execute_batch(include_str!("annotation_schema.sql"))?;
            migration.pragma_update(None, "user_version", 2)?;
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
            2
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
    #[test]
    fn annotation_migration_upgrades_a_populated_v1_database_once() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.sqlite");
        let db = Connection::open(&path).unwrap();
        db.execute_batch(include_str!("schema.sql")).unwrap();
        db.execute_batch(
            "PRAGMA user_version = 1;
             INSERT INTO sermons (source_key, title, date_code) VALUES ('fixture', 'Title', '00-0000');",
        ).unwrap();
        drop(db);

        for _ in 0..2 {
            let store = ReadStore::open(&path).unwrap();
            assert_eq!(
                store
                    .db
                    .pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0))
                    .unwrap(),
                2,
            );
            store
                .db
                .prepare("SELECT id FROM annotations INDEXED BY annotations_passage_created")
                .unwrap();
            let title: String = store
                .db
                .query_row("SELECT title FROM sermons", [], |row| row.get(0))
                .unwrap();
            assert_eq!(title, "Title");
        }
    }
}
