use rusqlite::params;

use crate::{Citation, ReadStore, StoreError, query::match_expression};

#[derive(Debug, PartialEq, Eq)]
pub struct SearchHit {
    pub citation: Citation,
    pub snippet: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SearchPage {
    pub items: Vec<SearchHit>,
    pub limit: u32,
    pub offset: i64,
    pub next_offset: Option<i64>,
}

impl ReadStore {
    /// Search current passages with implicit AND and double-quoted phrases.
    ///
    /// Supply a limit from 1 through 100 and a nonnegative offset. After a
    /// corpus update, restart pagination at zero.
    pub fn search(&self, query: &str, limit: u32, offset: i64) -> Result<SearchPage, StoreError> {
        if !(1..=100).contains(&limit) || offset < 0 {
            return Err(StoreError::InvalidInput("invalid search limit or offset"));
        }
        let tx = self.db.unchecked_transaction()?;
        let mut page = SearchPage {
            items: Vec::new(),
            limit,
            offset,
            next_offset: None,
        };
        if let Some(expression) = match_expression(&tx, query)? {
            let mut statement = tx.prepare_cached(
                "SELECT lp.sermon_id, pv.id, pv.title, pv.date_code, pv.passage_number,
                        snippet(passage_search, 1, '', '', '…', 24)
                 FROM passage_search
                 JOIN passage_versions pv ON pv.id = passage_search.passage_id
                 JOIN logical_passages lp ON lp.id = pv.logical_id
                 WHERE passage_search MATCH ?1
                 ORDER BY bm25(passage_search), pv.id COLLATE BINARY
                 LIMIT ?2 OFFSET ?3",
            )?;
            page.items = statement
                .query_map(params![expression, limit + 1, offset], |row| {
                    Ok(SearchHit {
                        citation: Citation::from_row(row)?,
                        snippet: row.get(5)?,
                    })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            if page.items.len() > limit as usize {
                page.items.pop();
                page.next_offset = offset.checked_add(i64::from(limit));
            }
        }
        tx.commit()?;
        Ok(page)
    }
}
