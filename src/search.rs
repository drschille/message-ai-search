use rusqlite::params;

use crate::{
    Citation, ReadStore, StoreError,
    query::{SearchMode, boolean_match_expression, match_expression, normalize_single_token},
};

#[derive(Debug, PartialEq, Eq)]
pub struct SearchHit {
    pub citation: Citation,
    pub snippet: String,
    pub text: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SearchPage {
    pub items: Vec<SearchHit>,
    pub limit: u32,
    pub offset: i64,
    pub next_offset: Option<i64>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct VocabularySuggestion {
    pub term: String,
    pub passage_count: u32,
    pub distance: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct VocabularyLookup {
    pub term: String,
    pub passage_count: u32,
    pub suggestions: Vec<VocabularySuggestion>,
}

impl ReadStore {
    pub(crate) fn lookup_vocabulary(
        &self,
        input: &str,
        limit: u32,
    ) -> Result<VocabularyLookup, StoreError> {
        if !(1..=20).contains(&limit) {
            return Err(StoreError::InvalidInput(
                "invalid vocabulary suggestion limit",
            ));
        }
        let term = normalize_single_token(&self.db, input)?;
        let passage_count = self.db.query_row(
            "SELECT COALESCE((SELECT doc FROM temp.passage_vocabulary WHERE term = ?1), 0)",
            [&term],
            |row| row.get::<_, u32>(0),
        )?;
        let max_distance = if term.chars().count() <= 4 { 1 } else { 2 };
        let term_chars: Vec<char> = term.chars().collect();
        let mut statement = self
            .db
            .prepare("SELECT term, doc FROM temp.passage_vocabulary")?;
        let vocabulary = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, u32>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut suggestions = vocabulary
            .into_iter()
            .filter_map(|(candidate, count)| {
                if candidate == term {
                    return None;
                }
                let distance = bounded_edit_distance(
                    &term_chars,
                    &candidate.chars().collect::<Vec<_>>(),
                    max_distance,
                )?;
                Some(VocabularySuggestion {
                    term: candidate,
                    passage_count: count,
                    distance,
                })
            })
            .collect::<Vec<_>>();
        suggestions.sort_by(|a, b| {
            a.distance
                .cmp(&b.distance)
                .then_with(|| b.passage_count.cmp(&a.passage_count))
                .then_with(|| a.term.cmp(&b.term))
        });
        suggestions.truncate(limit as usize);
        Ok(VocabularyLookup {
            term,
            passage_count,
            suggestions,
        })
    }

    /// Search current passages with implicit AND and double-quoted phrases.
    ///
    /// Supply a limit from 1 through 100 and a nonnegative offset. After a
    /// corpus update, restart pagination at zero.
    pub fn search(&self, query: &str, limit: u32, offset: i64) -> Result<SearchPage, StoreError> {
        self.search_with_mode(query, SearchMode::Plain, limit, offset)
    }

    pub(crate) fn search_with_mode(
        &self,
        query: &str,
        mode: SearchMode,
        limit: u32,
        offset: i64,
    ) -> Result<SearchPage, StoreError> {
        self.search_with_options(query, mode, limit, offset, false)
    }

    pub(crate) fn search_with_options(
        &self,
        query: &str,
        mode: SearchMode,
        limit: u32,
        offset: i64,
        include_text: bool,
    ) -> Result<SearchPage, StoreError> {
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
        let expression = match mode {
            SearchMode::Plain => match_expression(&tx, query)?,
            SearchMode::Boolean => boolean_match_expression(&tx, query)?,
        };
        if let Some(expression) = expression {
            let projection = if include_text { ", pv.text" } else { "" };
            let sql = format!(
                "SELECT lp.sermon_id, pv.id, pv.title, pv.date_code, pv.passage_number,
                        snippet(passage_search, 1, '', '', '…', 24){projection}
                 FROM passage_search
                 JOIN passage_versions pv ON pv.id = passage_search.passage_id
                 JOIN logical_passages lp ON lp.id = pv.logical_id
                 WHERE passage_search MATCH ?1
                 ORDER BY bm25(passage_search), pv.id COLLATE BINARY
                 LIMIT ?2 OFFSET ?3"
            );
            let mut statement = tx.prepare(&sql)?;
            page.items = statement
                .query_map(params![expression, limit + 1, offset], |row| {
                    Ok(SearchHit {
                        citation: Citation::from_row(row)?,
                        snippet: row.get(5)?,
                        text: if include_text {
                            Some(row.get(6)?)
                        } else {
                            None
                        },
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

fn bounded_edit_distance(a: &[char], b: &[char], max: u8) -> Option<u8> {
    if a.len().abs_diff(b.len()) > usize::from(max) {
        return None;
    }
    let mut matrix = vec![vec![u16::MAX; b.len() + 1]; a.len() + 1];
    for (i, row) in matrix.iter_mut().enumerate() {
        row[0] = i as u16;
    }
    for j in 0..=b.len() {
        matrix[0][j] = j as u16;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = u16::from(a[i - 1] != b[j - 1]);
            let mut value = (matrix[i - 1][j] + 1)
                .min(matrix[i][j - 1] + 1)
                .min(matrix[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                value = value.min(matrix[i - 2][j - 2] + 1);
            }
            matrix[i][j] = value;
        }
    }
    let distance = matrix[a.len()][b.len()];
    (distance <= u16::from(max)).then_some(distance as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PassageInput, SermonInput};

    #[test]
    fn boolean_search_is_opt_in_and_returns_unique_matching_passages() {
        let mut store = ReadStore::open(":memory:").unwrap();
        store
            .write_sermon(&SermonInput {
                source_key: "boolean-fixture",
                title: "Boolean fixture",
                date_code: "00-0000",
                passages: &[
                    PassageInput {
                        source_key: "one",
                        passage_number: 1,
                        text: "listen reply",
                        spans: &[],
                    },
                    PassageInput {
                        source_key: "two",
                        passage_number: 2,
                        text: "listen what to say",
                        spans: &[],
                    },
                    PassageInput {
                        source_key: "three",
                        passage_number: 3,
                        text: "listen reply music",
                        spans: &[],
                    },
                ],
            })
            .unwrap();
        assert_eq!(store.search("faith OR hope", 20, 0).unwrap().items.len(), 0);
        let page = store
            .search_with_mode(
                "listen AND (reply OR \"what to say\") NOT music",
                SearchMode::Boolean,
                20,
                0,
            )
            .unwrap();
        assert_eq!(page.items.len(), 2);
        assert_ne!(
            page.items[0].citation.passage_id,
            page.items[1].citation.passage_id
        );
    }

    #[test]
    fn vocabulary_counts_current_passages_and_ranks_transposition_suggestions() {
        let mut store = ReadStore::open(":memory:").unwrap();
        store
            .write_sermon(&SermonInput {
                source_key: "vocabulary-fixture",
                title: "Vocabulary fixture",
                date_code: "00-0000",
                passages: &[
                    PassageInput {
                        source_key: "one",
                        passage_number: 1,
                        text: "faith faith fath",
                        spans: &[],
                    },
                    PassageInput {
                        source_key: "two",
                        passage_number: 2,
                        text: "faith faithful",
                        spans: &[],
                    },
                ],
            })
            .unwrap();
        let exact = store.lookup_vocabulary("FAITH", 10).unwrap();
        assert_eq!(exact.term, "faith");
        assert_eq!(exact.passage_count, 2);
        let fuzzy = store.lookup_vocabulary("faiht", 10).unwrap();
        assert_eq!(fuzzy.passage_count, 0);
        assert_eq!(fuzzy.suggestions.first().unwrap().term, "faith");
        assert_eq!(fuzzy.suggestions.first().unwrap().passage_count, 2);
        assert_eq!(fuzzy.suggestions.first().unwrap().distance, 1);
        let limited = store.lookup_vocabulary("faiht", 1).unwrap();
        assert_eq!(limited.suggestions.len(), 1);

        store
            .write_sermon(&SermonInput {
                source_key: "vocabulary-fixture",
                title: "Vocabulary fixture",
                date_code: "00-0000",
                passages: &[
                    PassageInput {
                        source_key: "one",
                        passage_number: 1,
                        text: "faith faith",
                        spans: &[],
                    },
                    PassageInput {
                        source_key: "two",
                        passage_number: 2,
                        text: "faith faithful",
                        spans: &[],
                    },
                ],
            })
            .unwrap();
        assert_eq!(
            store.lookup_vocabulary("fath", 10).unwrap().passage_count,
            0
        );
        assert!(
            store
                .lookup_vocabulary("fath", 10)
                .unwrap()
                .suggestions
                .iter()
                .all(|item| item.term != "fath")
        );
        assert_eq!(
            store.lookup_vocabulary("FAITH", 10).unwrap().passage_count,
            2
        );
    }

    #[test]
    fn vocabulary_handles_empty_indexes_and_rejects_invalid_terms_and_limits() {
        let store = ReadStore::open(":memory:").unwrap();
        let result = store.lookup_vocabulary("Missing", 10).unwrap();
        assert_eq!(result.term, "missing");
        assert_eq!(result.passage_count, 0);
        assert!(result.suggestions.is_empty());
        for (term, limit) in [
            ("", 10),
            ("two words", 10),
            ("faith", 0),
            ("faith", 21),
            (&"a".repeat(257), 10),
        ] {
            assert!(matches!(
                store.lookup_vocabulary(term, limit),
                Err(StoreError::InvalidInput(_))
            ));
        }
    }

    #[test]
    fn vocabulary_orders_equal_distance_suggestions_by_term() {
        let mut store = ReadStore::open(":memory:").unwrap();
        store
            .write_sermon(&SermonInput {
                source_key: "ordering-fixture",
                title: "Ordering fixture",
                date_code: "00-0000",
                passages: &[PassageInput {
                    source_key: "one",
                    passage_number: 1,
                    text: "abc abb abd",
                    spans: &[],
                }],
            })
            .unwrap();
        let suggestions = store.lookup_vocabulary("abc", 20).unwrap().suggestions;
        assert_eq!(
            suggestions
                .iter()
                .map(|item| item.term.as_str())
                .collect::<Vec<_>>(),
            vec!["abb", "abd"]
        );
    }
}
