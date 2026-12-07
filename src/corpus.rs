use std::{
    collections::{BTreeSet, HashSet},
    ops::Range,
};

use rusqlite::{OptionalExtension, Transaction, TransactionBehavior, params};

use crate::{ReadStore, StoreError};

/// A complete snapshot of a sermon, with passages in reading order.
pub struct SermonInput<'a> {
    /// Stable source key that includes the edition identity.
    pub source_key: &'a str,
    pub title: &'a str,
    pub date_code: &'a str,
    pub passages: &'a [PassageInput<'a>],
}

pub struct PassageInput<'a> {
    /// Stable source key within the sermon, independent of the display number.
    pub source_key: &'a str,
    pub passage_number: u32,
    pub text: &'a str,
    /// Ordered, half-open UTF-16 ranges into canonical text.
    pub spans: &'a [Range<u32>],
}

/// Reasons an incoming snapshot requires review before replacing a sermon.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ParagraphReview {
    pub missing_numbers: Vec<u32>,
    pub duplicate_numbers: Vec<u32>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum GuardedWrite {
    Imported(String),
    NeedsReview(ParagraphReview),
}

impl ReadStore {
    /// Publish a sermon snapshot and return its stable sermon ID.
    pub fn write_sermon(&mut self, sermon: &SermonInput<'_>) -> Result<String, StoreError> {
        let keys = validate(sermon)?;
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let id = publish(&tx, sermon, &keys)?;
        tx.commit()?;
        Ok(id)
    }

    /// Check paragraph coverage and publish under the same write transaction.
    pub fn write_sermon_guarded(
        &mut self,
        sermon: &SermonInput<'_>,
    ) -> Result<GuardedWrite, StoreError> {
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let review = review_paragraphs(&tx, sermon)?;
        if review != ParagraphReview::default() {
            return Ok(GuardedWrite::NeedsReview(review));
        }
        if sermon.passages.is_empty() {
            return Err(StoreError::InvalidInput("expected at least one paragraph"));
        }
        let keys = validate(sermon)?;
        let id = publish(&tx, sermon, &keys)?;
        tx.commit()?;
        Ok(GuardedWrite::Imported(id))
    }
}

fn review_paragraphs(
    tx: &Transaction<'_>,
    sermon: &SermonInput<'_>,
) -> rusqlite::Result<ParagraphReview> {
    let mut candidate_keys = HashSet::new();
    let mut numbers = HashSet::new();
    let mut duplicates = BTreeSet::new();
    for passage in sermon.passages {
        candidate_keys.insert(passage.source_key);
        if !numbers.insert(passage.passage_number) {
            duplicates.insert(passage.passage_number);
        }
    }
    let mut query = tx.prepare(
        "SELECT lp.source_key, pv.passage_number FROM sermons s
         JOIN logical_passages lp ON lp.sermon_id = s.id
         JOIN passage_versions pv ON pv.id = lp.current_version_id
         WHERE s.source_key = ?1",
    )?;
    let previous = query.query_map([sermon.source_key], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, u32>(1)?))
    })?;
    let mut missing = BTreeSet::new();
    for entry in previous {
        let (key, number) = entry?;
        if !candidate_keys.contains(key.as_str()) || !numbers.contains(&number) {
            missing.insert(number);
        }
    }
    Ok(ParagraphReview {
        missing_numbers: missing.into_iter().collect(),
        duplicate_numbers: duplicates.into_iter().collect(),
    })
}

fn publish(
    tx: &Transaction<'_>,
    sermon: &SermonInput<'_>,
    keys: &HashSet<&str>,
) -> rusqlite::Result<String> {
    let sermon_id: String = tx.query_row(
        "INSERT INTO sermons (source_key, title, date_code) VALUES (?1, ?2, ?3)
         ON CONFLICT (source_key) DO UPDATE SET title = excluded.title, date_code = excluded.date_code
         RETURNING id",
        params![sermon.source_key, sermon.title, sermon.date_code],
        |row| row.get(0),
    )?;

    let existing = {
        let mut query = tx.prepare(
            "SELECT id, source_key FROM logical_passages
             WHERE sermon_id = ?1 AND current_version_id IS NOT NULL",
        )?;
        query
            .query_map([&sermon_id], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    for (id, key) in existing {
        if !keys.contains(key.as_str()) {
            tx.execute("DELETE FROM passage_search WHERE rowid = ?1", [id])?;
            tx.execute(
                "UPDATE logical_passages SET current_version_id = NULL WHERE id = ?1",
                [id],
            )?;
        }
    }

    for (position, passage) in sermon.passages.iter().enumerate() {
        write_passage(tx, &sermon_id, sermon, passage, position)?;
    }
    Ok(sermon_id)
}

fn validate<'a>(sermon: &SermonInput<'a>) -> Result<HashSet<&'a str>, StoreError> {
    if sermon.source_key.trim().is_empty() {
        return Err(StoreError::InvalidInput("sermon source key is blank"));
    }
    let mut keys = HashSet::new();
    for passage in sermon.passages {
        if passage.source_key.trim().is_empty() || !keys.insert(passage.source_key) {
            return Err(StoreError::InvalidInput(
                "passage source keys must be nonblank and unique",
            ));
        }
        if passage.passage_number == 0 {
            return Err(StoreError::InvalidInput("passage numbers start at one"));
        }
        let mut boundaries = vec![0];
        for ch in passage.text.chars() {
            let next = boundaries.last().copied().unwrap() + ch.len_utf16();
            boundaries.push(next);
        }
        let mut previous_end = 0;
        for span in passage.spans {
            if span.start < previous_end
                || span.start >= span.end
                || boundaries.binary_search(&(span.start as usize)).is_err()
                || boundaries.binary_search(&(span.end as usize)).is_err()
            {
                return Err(StoreError::InvalidInput(
                    "invalid or unordered UTF-16 span boundaries",
                ));
            }
            previous_end = span.end;
        }
    }
    Ok(keys)
}

fn write_passage(
    tx: &Transaction<'_>,
    sermon_id: &str,
    sermon: &SermonInput<'_>,
    passage: &PassageInput<'_>,
    position: usize,
) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT INTO logical_passages (sermon_id, source_key, reading_position) VALUES (?1, ?2, ?3)
         ON CONFLICT (sermon_id, source_key) DO UPDATE SET reading_position = excluded.reading_position",
        params![sermon_id, passage.source_key, position as i64],
    )?;
    let (logical_id, current): (i64, Option<String>) = tx.query_row(
        "SELECT id, current_version_id FROM logical_passages WHERE sermon_id = ?1 AND source_key = ?2",
        params![sermon_id, passage.source_key],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    if let Some(id) = current {
        let matches_text = tx
            .query_row(
                "SELECT 1 FROM passage_versions WHERE id = ?1 AND text = ?2",
                params![id, passage.text],
                |_| Ok(()),
            )
            .optional()?
            .is_some();
        if matches_text && span_ranges_match(tx, &id, passage.spans)? {
            tx.execute(
                "UPDATE passage_versions SET title = ?1, date_code = ?2, passage_number = ?3 WHERE id = ?4",
                params![sermon.title, sermon.date_code, passage.passage_number, id],
            )?;
            return Ok(());
        }
        tx.execute("DELETE FROM passage_search WHERE rowid = ?1", [logical_id])?;
    }

    let version_id: String = tx.query_row(
        "INSERT INTO passage_versions (logical_id, text, title, date_code, passage_number)
         VALUES (?1, ?2, ?3, ?4, ?5) RETURNING id",
        params![
            logical_id,
            passage.text,
            sermon.title,
            sermon.date_code,
            passage.passage_number
        ],
        |row| row.get(0),
    )?;
    for (position, span) in passage.spans.iter().enumerate() {
        tx.execute(
            "INSERT INTO spans (passage_id, position, start_offset, end_offset) VALUES (?1, ?2, ?3, ?4)",
            params![version_id, position as i64, span.start, span.end],
        )?;
    }
    tx.execute(
        "UPDATE logical_passages SET current_version_id = ?1 WHERE id = ?2",
        params![version_id, logical_id],
    )?;
    tx.execute(
        "INSERT INTO passage_search (rowid, passage_id, text) VALUES (?1, ?2, ?3)",
        params![logical_id, version_id, passage.text],
    )?;
    Ok(())
}

fn span_ranges_match(
    tx: &Transaction<'_>,
    passage_id: &str,
    expected: &[Range<u32>],
) -> rusqlite::Result<bool> {
    let mut query = tx.prepare(
        "SELECT start_offset, end_offset FROM spans WHERE passage_id = ?1 ORDER BY position",
    )?;
    let ranges = query
        .query_map([passage_id], |row| Ok(row.get(0)?..row.get(1)?))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(ranges == expected)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_fixture(store: &mut ReadStore, text: &str) -> Result<String, StoreError> {
        store.write_sermon(&SermonInput {
            source_key: "fixture:sermon",
            title: "Fixture title",
            date_code: "00-0000",
            passages: &[PassageInput {
                source_key: "opening",
                passage_number: 1,
                text,
                spans: std::slice::from_ref(&(0..text.encode_utf16().count() as u32)),
            }],
        })
    }

    fn indexed_version(store: &ReadStore) -> (String, String, String) {
        store
            .db
            .query_row(
                "SELECT ps.passage_id, ps.text, sp.id
             FROM passage_search ps JOIN spans sp ON sp.passage_id = ps.passage_id",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap()
    }

    #[test]
    fn unchanged_retry_preserves_ids_without_duplication() {
        let mut store = ReadStore::open(":memory:").unwrap();
        let id = write_fixture(&mut store, "Listen.").unwrap();
        let indexed = indexed_version(&store);
        assert_eq!(write_fixture(&mut store, "Listen.").unwrap(), id);
        assert_eq!(indexed_version(&store), indexed);
        for table in ["passage_versions", "spans", "passage_search"] {
            let count: i64 = store
                .db
                .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                    row.get(0)
                })
                .unwrap();
            assert_eq!(count, 1);
        }
    }

    #[test]
    fn failed_correction_rolls_back_corpus_and_search_changes() {
        let mut store = ReadStore::open(":memory:").unwrap();
        write_fixture(&mut store, "Listen.").unwrap();
        let saved = indexed_version(&store);
        store
            .db
            .execute_batch(
                "CREATE TRIGGER reject_correction BEFORE INSERT ON spans
             BEGIN SELECT RAISE(ABORT, 'forced failure after the version write'); END;",
            )
            .unwrap();
        assert!(matches!(
            write_fixture(&mut store, "Please listen."),
            Err(StoreError::Database(_))
        ));
        assert_eq!(indexed_version(&store), saved);
        let (current, count): (String, i64) = store.db.query_row(
            "SELECT current_version_id, (SELECT count(*) FROM passage_versions) FROM logical_passages",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).unwrap();
        assert_eq!((current, count), (saved.0, 1));
    }
}
