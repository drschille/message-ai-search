use rusqlite::{Connection, OptionalExtension, Row};

use crate::{ReadStore, StoreError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Citation {
    pub sermon_id: String,
    pub passage_id: String,
    pub title: String,
    pub date_code: String,
    pub passage_number: u32,
}

impl Citation {
    pub(crate) fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            sermon_id: row.get(0)?,
            passage_id: row.get(1)?,
            title: row.get(2)?,
            date_code: row.get(3)?,
            passage_number: row.get(4)?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub span_id: String,
    /// Inclusive start measured in UTF-16 code units.
    pub start: u32,
    /// Exclusive end measured in UTF-16 code units.
    pub end: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passage {
    pub citation: Citation,
    pub text: String,
    pub spans: Vec<Span>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sermon {
    pub sermon_id: String,
    pub title: String,
    pub date_code: String,
    pub passages: Vec<Passage>,
}

impl ReadStore {
    /// Retrieve a passage by ID, including a historical version.
    pub fn passage(&self, id: &str) -> Result<Option<Passage>, StoreError> {
        Ok(self.passage_with_current(id)?.map(|(passage, _)| passage))
    }

    /// Read the requested version and its current version ID in one snapshot.
    pub(crate) fn passage_with_current(
        &self,
        id: &str,
    ) -> Result<Option<(Passage, Option<String>)>, StoreError> {
        let tx = self.db.unchecked_transaction()?;
        let passage = find_passage_with_current(&tx, id)?;
        tx.commit()?;
        Ok(passage)
    }

    /// Retrieve a sermon and its current passages in reading order.
    pub fn sermon(&self, id: &str) -> Result<Option<Sermon>, StoreError> {
        let tx = self.db.unchecked_transaction()?;
        let sermon = tx.query_row(
            "SELECT id, title, date_code FROM sermons WHERE id = ?1",
            [id],
            |row| {
                let mut query = tx.prepare(
                    "SELECT lp.sermon_id, pv.id, pv.title, pv.date_code, pv.passage_number, pv.text
                     FROM logical_passages lp JOIN passage_versions pv ON pv.id = lp.current_version_id
                     WHERE lp.sermon_id = ?1 ORDER BY lp.reading_position",
                )?;
                let passages = query.query_map([id], |row| read_passage(&tx, row))?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                Ok(Sermon {
                    sermon_id: row.get(0)?,
                    title: row.get(1)?,
                    date_code: row.get(2)?,
                    passages,
                })
            },
        ).optional()?;
        tx.commit()?;
        Ok(sermon)
    }
}

pub(crate) fn find_passage(db: &Connection, id: &str) -> rusqlite::Result<Option<Passage>> {
    Ok(find_passage_with_current(db, id)?.map(|(passage, _)| passage))
}

fn find_passage_with_current(
    db: &Connection,
    id: &str,
) -> rusqlite::Result<Option<(Passage, Option<String>)>> {
    db.query_row(
        "SELECT lp.sermon_id, pv.id, pv.title, pv.date_code, pv.passage_number, pv.text,
                lp.current_version_id
         FROM passage_versions pv JOIN logical_passages lp ON lp.id = pv.logical_id
         WHERE pv.id = ?1",
        [id],
        |row| Ok((read_passage(db, row)?, row.get(6)?)),
    )
    .optional()
}

fn read_passage(db: &Connection, row: &Row<'_>) -> rusqlite::Result<Passage> {
    let citation = Citation::from_row(row)?;
    let mut query = db.prepare_cached(
        "SELECT id, start_offset, end_offset FROM spans WHERE passage_id = ?1 ORDER BY position",
    )?;
    let spans = query
        .query_map([&citation.passage_id], |row| {
            Ok(Span {
                span_id: row.get(0)?,
                start: row.get(1)?,
                end: row.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(Passage {
        citation,
        text: row.get(5)?,
        spans,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_distinguishes_missing_ids_from_database_errors() {
        let store = ReadStore::open(":memory:").unwrap();
        assert!(store.passage("unknown").unwrap().is_none());
        assert!(store.sermon("unknown").unwrap().is_none());
        store
            .db
            .execute_batch("PRAGMA foreign_keys = OFF; DROP TABLE passage_versions")
            .unwrap();
        assert!(matches!(
            store.passage("unknown"),
            Err(StoreError::Database(_))
        ));
    }
}
