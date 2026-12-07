use std::{fs, path::Path, process::Command};

use message_search::ReadStore;
use serde_json::{Value, json};

fn write_download(root: &Path, code: &str, paragraphs: &[&str]) {
    let blocks: Vec<_> = paragraphs
        .iter()
        .enumerate()
        .map(|(i, text)| {
            json!({
                "blockId": i + 50,
                "blockNumber": i + 1,
                "blockText": text,
            })
        })
        .collect();
    let response = json!({
        "sermon": {"dateCode": code, "title": code, "languageCode": "en", "blocks": blocks}
    });
    fs::write(
        root.join("sermons").join(format!("{code}.json")),
        response.to_string(),
    )
    .unwrap();
}

fn write_inventory(root: &Path, codes: &[&str]) {
    let rows: Vec<_> = codes
        .iter()
        .map(|code| json!({"dateCode": code, "languageCode": "en"}))
        .collect();
    fs::write(root.join("inventory.json"), json!(rows).to_string()).unwrap();
}

fn import(root: &Path, database: &Path, expected_status: i32) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_import-messagehub"))
        .arg(root)
        .arg(database)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(expected_status),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn commits_valid_updates_and_reports_missing_invalid_and_flagged_sermons() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let database = root.join("sermons.sqlite");
    fs::create_dir(root.join("sermons")).unwrap();
    let flagged = "47-0101";
    let valid = "47-0102";
    let absent = "47-0103";
    let invalid = "47-0104";
    write_inventory(root, &[valid, flagged]);
    write_download(root, flagged, &["First.", "Keep hope."]);
    write_download(root, valid, &["Keep watch."]);
    let initial = import(root, &database, 0);
    let flagged_id = initial["imported"][flagged]["sermon_id"].as_str().unwrap();
    let valid_id = initial["imported"][valid]["sermon_id"].as_str().unwrap();
    let store = ReadStore::open(&database).unwrap();
    let original_flagged = store.sermon(flagged_id).unwrap().unwrap();
    let original_valid = store.sermon(valid_id).unwrap().unwrap();
    drop(store);

    write_inventory(root, &[invalid, absent, valid, flagged, "CAB-01"]);
    write_download(root, flagged, &["This replacement is incomplete."]);
    write_download(root, valid, &["Keep vigil."]);
    fs::write(
        root.join("sermons").join(format!("{invalid}.json")),
        "{ bad json",
    )
    .unwrap();
    let report = import(root, &database, 1);
    assert_eq!(report["expected_count"], 4);
    assert_eq!(report["imported"].as_object().unwrap().len(), 1);
    assert_eq!(report["imported"][valid]["sermon_id"], valid_id);
    assert_eq!(report["missing"], json!([absent]));
    assert!(report["invalid"][invalid].is_string());
    assert!(report["excluded"]["CAB-01"].is_string());
    assert_eq!(report["review"][flagged]["missing_numbers"], json!([2]));

    let store = ReadStore::open(&database).unwrap();
    assert_eq!(store.sermon(flagged_id).unwrap().unwrap(), original_flagged);
    let current = store.sermon(valid_id).unwrap().unwrap();
    assert_eq!(current.passages[0].text, "Keep vigil.");
    assert_eq!(
        store.search("vigil", 20, 0).unwrap().items[0].citation,
        current.passages[0].citation
    );
    assert_eq!(
        store
            .passage(&original_valid.passages[0].citation.passage_id)
            .unwrap()
            .unwrap(),
        original_valid.passages[0]
    );
    assert!(store.search("watch", 20, 0).unwrap().items.is_empty());
    assert_eq!(
        store.search("hope", 20, 0).unwrap().items[0].citation,
        original_flagged.passages[1].citation
    );
    drop(store);

    assert_eq!(import(root, &database, 1), report);
    let reopened = ReadStore::open(&database).unwrap();
    assert_eq!(reopened.sermon(valid_id).unwrap().unwrap(), current);
    assert_eq!(reopened.search("vigil", 20, 0).unwrap().items.len(), 1);
}
