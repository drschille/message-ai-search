use std::{
    collections::BTreeMap,
    fs,
    io::{self, ErrorKind},
    path::Path,
};

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct InventoryEntry {
    date_code: String,
    language_code: String,
}

#[derive(Debug)]
pub struct Inventory {
    pub codes: BTreeMap<String, String>,
    pub duplicates: BTreeMap<String, usize>,
    pub excluded: BTreeMap<String, &'static str>,
    pub invalid: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Download {
    sermon: RawSermon,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawSermon {
    pub date_code: String,
    pub language_code: String,
    pub title: String,
    pub blocks: Vec<RawBlock>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawBlock {
    pub block_number: u32,
    pub block_text: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum FileProblem {
    Missing,
    Invalid(String),
}

pub fn inventory(bytes: &[u8]) -> serde_json::Result<Inventory> {
    let rows: Vec<serde_json::Value> = serde_json::from_slice(bytes)?;
    let mut result = Inventory {
        codes: BTreeMap::new(),
        duplicates: BTreeMap::new(),
        excluded: BTreeMap::new(),
        invalid: BTreeMap::new(),
    };
    for (index, row) in rows.into_iter().enumerate() {
        let label = row
            .get("dateCode")
            .and_then(serde_json::Value::as_str)
            .filter(|code| !code.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("inventory row {}", index + 1));
        let entry: InventoryEntry = match serde_json::from_value(row) {
            Ok(entry) => entry,
            Err(error) => {
                result.invalid.insert(label, error.to_string());
                continue;
            }
        };
        let code = entry.date_code;
        if entry.language_code != "en" {
            result.excluded.insert(code, "non-English inventory entry");
        } else if !is_safe_code(&code) {
            result.invalid.insert(label, "invalid date code".into());
        } else if !is_sermon_code(&code) {
            result
                .excluded
                .insert(code, "outside the date-coded baseline");
        } else {
            let key = code.to_ascii_uppercase();
            match result.codes.entry(key) {
                std::collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert(code);
                }
                std::collections::btree_map::Entry::Occupied(entry) => {
                    *result.duplicates.entry(entry.get().clone()).or_insert(1) += 1;
                }
            }
        }
    }
    Ok(result)
}

fn is_safe_code(code: &str) -> bool {
    !code.is_empty()
        && code
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

fn is_sermon_code(code: &str) -> bool {
    matches!(code.as_bytes(), [a, b, b'-', ..] if a.is_ascii_digit() && b.is_ascii_digit())
}

pub fn read_sermon(directory: &Path, date_code: &str) -> Result<RawSermon, FileProblem> {
    let path = directory.join(format!("{date_code}.json"));
    let bytes = fs::read(path).map_err(classify_read_error)?;
    let download: Download =
        serde_json::from_slice(&bytes).map_err(|error| FileProblem::Invalid(error.to_string()))?;
    let sermon = download.sermon;
    if sermon.date_code != date_code || sermon.language_code != "en" {
        return Err(FileProblem::Invalid(format!(
            "expected English sermon {date_code}, found {} ({})",
            sermon.date_code, sermon.language_code
        )));
    }
    Ok(sermon)
}

fn classify_read_error(error: io::Error) -> FileProblem {
    match error.kind() {
        ErrorKind::NotFound => FileProblem::Missing,
        _ => FileProblem::Invalid(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconciles_the_english_date_coded_inventory() {
        let input = br#"[
            {"dateCode":"47-1100X","languageCode":"en"},
            {"dateCode":"47-1100x","languageCode":"en"},
            {"dateCode":"47-1100X","languageCode":"en"},
            {"dateCode":"CAB-01","languageCode":"en"},
            {"dateCode":"50-0101","languageCode":"fr"},
            {"dateCode":"../bad","languageCode":"en"},
            {}
        ]"#;
        let result = inventory(input).unwrap();
        assert_eq!(result.codes.values().collect::<Vec<_>>(), ["47-1100X"]);
        assert_eq!(result.duplicates["47-1100X"], 3);
        assert_eq!(
            result.excluded.keys().collect::<Vec<_>>(),
            ["50-0101", "CAB-01"]
        );
        assert_eq!(
            result.invalid.keys().collect::<Vec<_>>(),
            ["../bad", "inventory row 7"]
        );
    }

    #[test]
    fn classifies_missing_invalid_and_mismatched_downloads() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            read_sermon(dir.path(), "47-1102").unwrap_err(),
            FileProblem::Missing
        );
        let path = dir.path().join("47-1102.json");
        fs::write(&path, "{").unwrap();
        assert!(matches!(
            read_sermon(dir.path(), "47-1102"),
            Err(FileProblem::Invalid(_))
        ));
        let invalid = r#"{"sermon":{"dateCode":"47-1101","languageCode":"en","title":"Fixture","blocks":[]}}"#;
        fs::write(&path, invalid).unwrap();
        let FileProblem::Invalid(error) = read_sermon(dir.path(), "47-1102").unwrap_err() else {
            panic!("expected mismatch")
        };
        assert!(error.contains("47-1101"));
        fs::write(&path, invalid.replace("47-1101", "47-1102")).unwrap();
        let sermon = read_sermon(dir.path(), "47-1102").unwrap();
        assert_eq!(sermon.title, "Fixture");
        assert!(sermon.blocks.is_empty());
    }

    #[test]
    fn reads_numbered_blocks_from_a_matching_download() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("47-1102.json"), r#"{"sermon":{"dateCode":"47-1102","languageCode":"en","title":"Fixture","blocks":[{"blockId":42,"blockNumber":3,"blockText":"Listen."}]}}"#).unwrap();
        let sermon = read_sermon(dir.path(), "47-1102").unwrap();
        assert_eq!(sermon.blocks[0].block_number, 3);
        assert_eq!(sermon.blocks[0].block_text, "Listen.");
    }
}

#[derive(Debug)]
pub struct CanonicalSermon {
    pub key: String,
    pub date_code: String,
    pub title: String,
    pub passages: Vec<CanonicalPassage>,
}

#[derive(Debug)]
pub struct CanonicalPassage {
    pub key: String,
    pub number: u32,
    pub text: String,
    pub spans: Vec<std::ops::Range<u32>>,
}

pub fn canonicalize(mut raw: RawSermon) -> Result<CanonicalSermon, String> {
    if raw.title.trim().is_empty() {
        return Err("expected a sermon title".into());
    }
    raw.blocks.sort_by_key(|block| block.block_number);
    let mut passages = Vec::with_capacity(raw.blocks.len());
    for block in raw.blocks {
        if block.block_number == 0 {
            return Err("paragraph numbers start at one".into());
        }
        let (text, spans) = canonical_text(&block.block_text)?;
        if text.trim().is_empty() {
            return Err(format!("paragraph {} has no text", block.block_number));
        }
        passages.push(CanonicalPassage {
            key: block.block_number.to_string(),
            number: block.block_number,
            text,
            spans,
        });
    }
    Ok(CanonicalSermon {
        key: format!("messagehub:en:{}", raw.date_code.to_ascii_uppercase()),
        date_code: raw.date_code,
        title: raw.title,
        passages,
    })
}

fn canonical_text(raw: &str) -> Result<(String, Vec<std::ops::Range<u32>>), String> {
    let mut text = String::with_capacity(raw.len());
    let mut spans = Vec::new();
    let mut offset = 0_u32;
    let mut parts = raw.split('\u{1f}');
    let first = parts.next().unwrap_or_default();
    append_span(&mut text, &mut spans, &mut offset, first)?;
    for part in parts {
        if let Some(part) = part.strip_prefix('\r') {
            text.push('\n');
            offset = offset.checked_add(1).ok_or("paragraph too long")?;
            append_span(&mut text, &mut spans, &mut offset, part)?;
        } else {
            let adjoining = text.chars().next_back().zip(part.chars().next());
            if adjoining
                .is_some_and(|(left, right)| !left.is_whitespace() && !right.is_whitespace())
            {
                text.push(' ');
                offset = offset.checked_add(1).ok_or("paragraph too long")?;
            }
            append_span(&mut text, &mut spans, &mut offset, part)?;
        }
    }
    Ok((text, spans))
}

fn append_span(
    text: &mut String,
    spans: &mut Vec<std::ops::Range<u32>>,
    offset: &mut u32,
    part: &str,
) -> Result<(), String> {
    if !part.is_empty() {
        let size = u32::try_from(part.encode_utf16().count()).map_err(|_| "paragraph too long")?;
        let end = offset.checked_add(size).ok_or("paragraph too long")?;
        text.push_str(part);
        spans.push(*offset..end);
        *offset = end;
    }
    Ok(())
}

#[cfg(test)]
mod canonical_tests {
    use super::*;

    #[test]
    fn preserves_source_numbers_and_exact_utf16_span_slices() {
        let raw = RawSermon {
            date_code: "47-1100x".into(),
            language_code: "en".into(),
            title: "Fixture".into(),
            blocks: vec![
                RawBlock {
                    block_number: 7,
                    block_text: "End.".into(),
                },
                RawBlock {
                    block_number: 2,
                    block_text: "🔔 Listen.\u{1f}\rKeep\u{1f}watch. \u{1f}Again.".into(),
                },
            ],
        };
        let sermon = canonicalize(raw).unwrap();
        assert_eq!(sermon.key, "messagehub:en:47-1100X");
        assert_eq!(sermon.date_code, "47-1100x");
        assert_eq!(sermon.title, "Fixture");
        let [opening, ending] = sermon.passages.as_slice() else {
            panic!("expected two paragraphs")
        };
        assert_eq!((opening.number, opening.key.as_str()), (2, "2"));
        assert_eq!((ending.number, ending.key.as_str()), (7, "7"));
        assert_eq!(opening.text, "🔔 Listen.\nKeep watch. Again.");
        assert_eq!(opening.spans, [0..10, 11..15, 16..23, 23..29]);
        assert_eq!(ending.spans.as_slice(), std::slice::from_ref(&(0..4)));
        let utf16: Vec<_> = opening.text.encode_utf16().collect();
        let slices: Vec<_> = opening
            .spans
            .iter()
            .map(|span| String::from_utf16(&utf16[span.start as usize..span.end as usize]).unwrap())
            .collect();
        assert_eq!(slices, ["🔔 Listen.", "Keep", "watch. ", "Again."]);
    }
}

impl CanonicalSermon {
    pub fn write(
        &self,
        store: &mut message_search::ReadStore,
    ) -> Result<message_search::GuardedWrite, message_search::StoreError> {
        let passages: Vec<_> = self
            .passages
            .iter()
            .map(|passage| message_search::PassageInput {
                source_key: &passage.key,
                passage_number: passage.number,
                text: &passage.text,
                spans: &passage.spans,
            })
            .collect();
        store.write_sermon_guarded(&message_search::SermonInput {
            source_key: &self.key,
            title: &self.title,
            date_code: &self.date_code,
            passages: &passages,
        })
    }
}

#[cfg(test)]
mod refresh_tests {
    use message_search::{GuardedWrite, ParagraphReview, ReadStore};
    use serde_json::{Value, json};

    use super::*;

    fn fixture() -> Value {
        json!({
            "dateCode": "47-1102", "languageCode": "en", "title": "Fixture sermon",
            "blocks": [
                {"blockId": 10, "blockNumber": 1, "blockText": "🔔 Listen.\u{1f}\rKeep watch."},
                {"blockId": 11, "blockNumber": 2, "blockText": "Hope."},
                {"blockId": 12, "blockNumber": 3, "blockText": "Peace."}
            ]
        })
    }

    fn normalized(raw: Value) -> CanonicalSermon {
        canonicalize(serde_json::from_value(raw).unwrap()).unwrap()
    }

    #[test]
    fn flags_missing_truncated_and_duplicate_paragraphs_without_replacing_the_sermon() {
        let mut store = ReadStore::open(":memory:").unwrap();
        let GuardedWrite::Imported(id) = normalized(fixture()).write(&mut store).unwrap() else {
            panic!("initial fixture must import");
        };
        let original = store.sermon(&id).unwrap().unwrap();
        let search = store.search("hope", 20, 0).unwrap();
        for (mutate, missing, duplicate) in [
            ("delete", vec![2], vec![]),
            ("truncate", vec![2, 3], vec![]),
            ("duplicate", vec![2], vec![1]),
            ("empty", vec![1, 2, 3], vec![]),
        ] {
            let mut replacement = fixture();
            replacement["title"] = json!("Replacement title");
            let blocks = replacement["blocks"].as_array_mut().unwrap();
            blocks[0]["blockText"] = json!("A replacement that must never appear in search.");
            match mutate {
                "delete" => {
                    blocks.remove(1);
                }
                "truncate" => blocks.truncate(1),
                "duplicate" => blocks[1]["blockNumber"] = json!(1),
                "empty" => blocks.clear(),
                _ => unreachable!(),
            }
            assert_eq!(
                normalized(replacement).write(&mut store).unwrap(),
                GuardedWrite::NeedsReview(ParagraphReview {
                    missing_numbers: missing,
                    duplicate_numbers: duplicate
                }),
                "{mutate}"
            );
            assert_eq!(store.sermon(&id).unwrap().unwrap(), original);
            assert_eq!(store.search("hope", 20, 0).unwrap(), search);
            assert!(store.search("replacement", 20, 0).unwrap().items.is_empty());
        }
    }

    #[test]
    fn upstream_block_id_churn_keeps_ids_and_corrected_text_gets_a_new_id() {
        let mut store = ReadStore::open(":memory:").unwrap();
        let GuardedWrite::Imported(id) = normalized(fixture()).write(&mut store).unwrap() else {
            panic!("initial fixture must import");
        };
        let original = store.sermon(&id).unwrap().unwrap();
        let mut candidate = fixture();
        candidate["blocks"][0]["blockId"] = json!(999);
        assert_eq!(
            normalized(candidate.clone()).write(&mut store).unwrap(),
            GuardedWrite::Imported(id.clone())
        );
        assert_eq!(store.sermon(&id).unwrap().unwrap(), original);
        assert_eq!(store.search("watch", 20, 0).unwrap().items.len(), 1);

        candidate["blocks"][0]["blockText"] = json!("🔔 Listen.\u{1f}\rKeep vigil.");
        assert_eq!(
            normalized(candidate).write(&mut store).unwrap(),
            GuardedWrite::Imported(id.clone())
        );
        let current = store.sermon(&id).unwrap().unwrap();
        assert_eq!(&current.passages[1..], &original.passages[1..]);
        assert_ne!(
            current.passages[0].citation.passage_id,
            original.passages[0].citation.passage_id
        );
        assert_eq!(
            store
                .passage(&original.passages[0].citation.passage_id)
                .unwrap()
                .unwrap(),
            original.passages[0]
        );
        assert!(store.search("watch", 20, 0).unwrap().items.is_empty());
        let results = store.search("vigil", 20, 0).unwrap();
        assert_eq!(results.items.len(), 1);
        assert_eq!(results.items[0].citation, current.passages[0].citation);
    }
}
