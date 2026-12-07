use rusqlite::Connection;

use crate::StoreError;

/// Use the same tokenizer configuration as the passage index.
pub(crate) fn prepare_tokenizer(db: &Connection) -> rusqlite::Result<()> {
    db.execute_batch(
        "CREATE VIRTUAL TABLE temp.query_input USING fts5(text, tokenize = 'unicode61');
         CREATE VIRTUAL TABLE temp.query_tokens USING fts5vocab(query_input, instance);",
    )
}

pub(crate) fn match_expression(db: &Connection, query: &str) -> Result<Option<String>, StoreError> {
    if query.trim().is_empty() {
        return Err(StoreError::InvalidInput("search query is blank"));
    }

    let mut chunks = query.split('"').peekable();
    let mut clauses = Vec::new();
    let mut in_phrase = false;
    while let Some(chunk) = chunks.next() {
        if in_phrase && chunks.peek().is_none() {
            return Err(StoreError::InvalidInput("unclosed search phrase"));
        }
        if !chunk.trim().is_empty() {
            let tokens = tokenize(db, chunk)?;
            if in_phrase && !tokens.is_empty() {
                clauses.push(quote_tokens(&tokens.join(" ")));
            } else {
                clauses.extend(tokens.iter().map(|term| quote_tokens(term)));
            }
        }
        in_phrase = !in_phrase;
    }

    Ok((!clauses.is_empty()).then(|| clauses.join(" AND ")))
}

fn tokenize(db: &Connection, text: &str) -> rusqlite::Result<Vec<String>> {
    // The vocabulary exposes the index tokenizer's output without interpreting MATCH syntax.
    db.execute(
        "INSERT INTO temp.query_input (rowid, text) VALUES (1, ?1)",
        [text],
    )?;
    let tokens = {
        let mut query = db.prepare_cached("SELECT term FROM temp.query_tokens ORDER BY offset")?;
        query
            .query_map([], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    db.execute("DELETE FROM temp.query_input WHERE rowid = 1", [])?;
    Ok(tokens)
}

fn quote_tokens(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_words_phrases_and_punctuation_using_the_index_tokenizer() {
        let db = Connection::open_in_memory().unwrap();
        prepare_tokenizer(&db).unwrap();
        assert_eq!(
            match_expression(&db, "LISTEN-again, \"keep/watch\" OR café")
                .unwrap()
                .as_deref(),
            Some("\"listen\" AND \"again\" AND \"keep watch\" AND \"or\" AND \"cafe\""),
        );
        assert_eq!(match_expression(&db, " ... ").unwrap(), None);
        assert!(matches!(
            match_expression(&db, "word \"missing"),
            Err(StoreError::InvalidInput(_))
        ));
        assert!(matches!(
            match_expression(&db, " \t "),
            Err(StoreError::InvalidInput(_))
        ));
    }
}
