use rusqlite::Connection;

use crate::StoreError;

/// Use the same tokenizer configuration as the passage index.
pub(crate) fn prepare_tokenizer(db: &Connection) -> rusqlite::Result<()> {
    db.execute_batch(
        "CREATE VIRTUAL TABLE temp.query_input USING fts5(text, tokenize = 'unicode61');
         CREATE VIRTUAL TABLE temp.query_tokens USING fts5vocab(query_input, instance);
         CREATE VIRTUAL TABLE temp.passage_vocabulary USING fts5vocab(main, passage_search, row);",
    )
}

pub(crate) fn normalize_single_token(db: &Connection, input: &str) -> Result<String, StoreError> {
    if input.trim().is_empty() || input.len() > 256 {
        return Err(StoreError::InvalidInput(
            "vocabulary term must contain 1 to 256 UTF-8 bytes",
        ));
    }
    let tokens = tokenize(db, input)?;
    match tokens.as_slice() {
        [term] => Ok(term.clone()),
        _ => Err(StoreError::InvalidInput(
            "vocabulary term must normalize to one token",
        )),
    }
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

pub(crate) fn boolean_match_expression(
    db: &Connection,
    query: &str,
) -> Result<Option<String>, StoreError> {
    if query.trim().is_empty() {
        return Err(StoreError::InvalidInput("search query is blank"));
    }
    if query.len() > 4_096 {
        return Err(StoreError::InvalidInput(
            "Boolean query exceeds 4096 UTF-8 bytes",
        ));
    }
    let tokens = lex_boolean(query)?;
    let mut parser = BooleanParser {
        db,
        tokens: &tokens,
        index: 0,
        leaves: 0,
        depth: 0,
    };
    let expression = parser.parse_or()?;
    if parser.index != tokens.len() {
        return Err(StoreError::InvalidInput(
            "invalid Boolean search expression",
        ));
    }
    Ok(expression)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SearchMode {
    #[default]
    Plain,
    Boolean,
}

#[derive(Debug, PartialEq, Eq)]
enum BooleanToken {
    Operand(String),
    And,
    Or,
    Not,
    LeftParen,
    RightParen,
}

fn lex_boolean(input: &str) -> Result<Vec<BooleanToken>, StoreError> {
    let chars: Vec<char> = input.chars().collect();
    let mut result = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_whitespace() {
            i += 1;
            continue;
        }
        match chars[i] {
            '(' => {
                result.push(BooleanToken::LeftParen);
                i += 1;
            }
            ')' => {
                result.push(BooleanToken::RightParen);
                i += 1;
            }
            '"' => {
                i += 1;
                let start = i;
                while i < chars.len() && chars[i] != '"' {
                    i += 1;
                }
                if i == chars.len() {
                    return Err(StoreError::InvalidInput("unclosed search phrase"));
                }
                let phrase: String = chars[start..i].iter().collect();
                if phrase.trim().is_empty() {
                    return Err(StoreError::InvalidInput("empty Boolean operand"));
                }
                result.push(BooleanToken::Operand(phrase));
                i += 1;
            }
            _ => {
                let start = i;
                while i < chars.len()
                    && !chars[i].is_whitespace()
                    && !matches!(chars[i], '(' | ')' | '"')
                {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                let token = match word.as_str() {
                    "AND" => BooleanToken::And,
                    "OR" => BooleanToken::Or,
                    "NOT" => BooleanToken::Not,
                    _ => {
                        if word.contains(['*', ':', '^']) || word.starts_with("NEAR/") {
                            return Err(StoreError::InvalidInput(
                                "unsupported Boolean search syntax",
                            ));
                        }
                        BooleanToken::Operand(word)
                    }
                };
                result.push(token);
            }
        }
    }
    Ok(result)
}

struct BooleanParser<'a> {
    db: &'a Connection,
    tokens: &'a [BooleanToken],
    index: usize,
    leaves: usize,
    depth: usize,
}

impl BooleanParser<'_> {
    fn parse_or(&mut self) -> Result<Option<String>, StoreError> {
        let mut left = self.parse_and()?;
        while self.take(&BooleanToken::Or) {
            let right = self.parse_and()?;
            left = Some(format!("({} OR {})", required(left)?, required(right)?));
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Option<String>, StoreError> {
        let mut left = self.parse_not()?;
        while self.take(&BooleanToken::And) {
            let right = self.parse_not()?;
            left = Some(format!("({} AND {})", required(left)?, required(right)?));
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> Result<Option<String>, StoreError> {
        let mut left = self.parse_primary()?;
        while self.take(&BooleanToken::Not) {
            let right = self.parse_primary()?;
            left = Some(format!("({} NOT {})", required(left)?, required(right)?));
        }
        Ok(left)
    }

    fn parse_primary(&mut self) -> Result<Option<String>, StoreError> {
        match self.tokens.get(self.index) {
            Some(BooleanToken::LeftParen) => {
                self.index += 1;
                self.depth += 1;
                if self.depth > 16 {
                    return Err(StoreError::InvalidInput(
                        "Boolean query exceeds 16 nested groups",
                    ));
                }
                let expression = self.parse_or()?;
                if !self.take(&BooleanToken::RightParen) {
                    return Err(StoreError::InvalidInput("unbalanced Boolean grouping"));
                }
                self.depth -= 1;
                Ok(expression.map(|value| format!("({value})")))
            }
            Some(BooleanToken::Operand(text)) => {
                let text = text.clone();
                self.index += 1;
                self.leaves += 1;
                if self.leaves > 64 {
                    return Err(StoreError::InvalidInput(
                        "Boolean query exceeds 64 operands",
                    ));
                }
                let terms = tokenize(self.db, &text)?;
                if terms.is_empty() {
                    return Err(StoreError::InvalidInput("empty Boolean operand"));
                }
                let joined = terms
                    .iter()
                    .map(|term| quote_tokens(term))
                    .collect::<Vec<_>>()
                    .join(" AND ");
                Ok(Some(if terms.len() == 1 {
                    joined
                } else {
                    format!("({joined})")
                }))
            }
            _ => Err(StoreError::InvalidInput(
                "invalid Boolean search expression",
            )),
        }
    }

    fn take(&mut self, token: &BooleanToken) -> bool {
        if self.tokens.get(self.index) == Some(token) {
            self.index += 1;
            true
        } else {
            false
        }
    }
}

fn required(value: Option<String>) -> Result<String, StoreError> {
    value.ok_or(StoreError::InvalidInput("empty Boolean operand"))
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

    #[test]
    fn boolean_queries_honor_precedence_grouping_not_and_phrases() {
        let db = Connection::open_in_memory().unwrap();
        prepare_tokenizer(&db).unwrap();
        db.execute_batch("CREATE VIRTUAL TABLE docs USING fts5(text, tokenize = 'unicode61');")
            .unwrap();
        for text in [
            "listen reply",
            "listen what to say",
            "listen reply music",
            "reply",
            "hope",
        ] {
            db.execute("INSERT INTO docs(text) VALUES (?1)", [text])
                .unwrap();
        }
        let expression =
            boolean_match_expression(&db, "listen AND (reply OR \"what to say\") NOT music")
                .unwrap()
                .unwrap();
        let hits: Vec<i64> = db
            .prepare("SELECT rowid FROM docs WHERE docs MATCH ?1 ORDER BY rowid")
            .unwrap()
            .query_map([expression], |row| row.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(hits, vec![1, 2]);

        let expression = boolean_match_expression(&db, "listen OR reply AND hope")
            .unwrap()
            .unwrap();
        let hits: Vec<i64> = db
            .prepare("SELECT rowid FROM docs WHERE docs MATCH ?1 ORDER BY rowid")
            .unwrap()
            .query_map([expression], |row| row.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(hits, vec![1, 2, 3]);
    }

    #[test]
    fn boolean_queries_reject_malformed_or_unbounded_input_but_plain_words_stay_literal() {
        let db = Connection::open_in_memory().unwrap();
        prepare_tokenizer(&db).unwrap();
        for query in [
            "a b",
            "a AND",
            "AND a",
            "a OR OR b",
            "a NOT b NOT",
            "(a OR b",
            "a OR b)",
            "()",
            "a AND \"\"",
            "a *",
            "NEAR(a b)",
        ] {
            assert!(
                matches!(
                    boolean_match_expression(&db, query),
                    Err(StoreError::InvalidInput(_))
                ),
                "{query}"
            );
        }
        assert!(matches!(
            boolean_match_expression(&db, &"a".repeat(4097)),
            Err(StoreError::InvalidInput(_))
        ));
        assert!(matches!(
            boolean_match_expression(&db, &format!("{}a", "(".repeat(16))),
            Err(StoreError::InvalidInput(_))
        ));
        assert!(matches!(
            boolean_match_expression(
                &db,
                &std::iter::repeat("a")
                    .take(65)
                    .collect::<Vec<_>>()
                    .join(" AND ")
            ),
            Err(StoreError::InvalidInput(_))
        ));
        assert_eq!(
            match_expression(&db, "faith OR hope").unwrap().as_deref(),
            Some("\"faith\" AND \"or\" AND \"hope\"")
        );
        assert_eq!(
            boolean_match_expression(&db, "\"OR\"").unwrap().as_deref(),
            Some("\"or\"")
        );
    }
}
