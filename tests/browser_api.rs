use std::{
    io::{BufRead, BufReader},
    path::Path,
    process::{Child, Command, Stdio},
};

use message_search::{PassageInput, ReadStore, SermonInput};
use reqwest::Client;
use serde_json::Value;

struct LiveServer {
    child: Child,
    origin: String,
    client: Client,
}

impl LiveServer {
    fn start(database: &Path, workdir: &Path) -> Self {
        let child = Command::new(env!("CARGO_BIN_EXE_serve-message-search"))
            .args([database.as_os_str(), "0".as_ref()])
            .current_dir(workdir)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut server = Self {
            child,
            origin: String::new(),
            client: Client::builder().no_proxy().build().unwrap(),
        };
        let mut line = String::new();
        BufReader::new(server.child.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        server.origin = line
            .trim()
            .strip_prefix("Message Search API at ")
            .unwrap()
            .into();
        server
    }

    async fn get(&self, path: &str) -> reqwest::Response {
        self.client
            .get(format!("{}{path}", self.origin))
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap()
    }

    async fn json(&self, path: &str) -> Value {
        self.get(path).await.json().await.unwrap()
    }
}

impl Drop for LiveServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn write_fixture(store: &mut ReadStore, passages: &[PassageInput<'_>]) -> String {
    store
        .write_sermon(&SermonInput {
            source_key: "fixture",
            title: "Fixture sermon",
            date_code: "60-0101",
            passages,
        })
        .unwrap()
}

#[tokio::test]
async fn serves_browser_assets_and_live_citations_from_another_working_directory() {
    let directory = tempfile::tempdir().unwrap();
    let db = directory.path().join("corpus.sqlite");
    let mut store = ReadStore::open(&db).unwrap();
    let sermon_id = write_fixture(
        &mut store,
        &[PassageInput {
            source_key: "opening",
            passage_number: 1,
            text: "Keep watch.",
            spans: &[],
        }],
    );
    let server = LiveServer::start(&db, directory.path());
    let page = server.json("/api/v1/search?q=watch").await;
    let citation = &page["items"][0]["citation"];
    let passage_id = citation["passageId"].as_str().unwrap();
    for (path, content_type) in [
        (
            format!("/?passage={passage_id}"),
            "text/html; charset=utf-8",
        ),
        ("/reader.css".to_owned(), "text/css; charset=utf-8"),
        ("/reader.js".to_owned(), "text/javascript; charset=utf-8"),
    ] {
        let response = server.get(&path).await;
        assert_eq!(response.headers()["content-type"], content_type);
        assert!(!response.bytes().await.unwrap().is_empty());
    }
    let passage = server.json(&format!("/api/v1/passages/{passage_id}")).await;
    assert_eq!(passage["text"], "Keep watch.");
    assert_eq!(&passage["citation"], citation);
    let sermon = server.json(&format!("/api/v1/sermons/{sermon_id}")).await;
    let mut passage = passage;
    assert_eq!(
        passage
            .as_object_mut()
            .unwrap()
            .remove("currentPassageId")
            .unwrap(),
        passage_id
    );
    assert_eq!(sermon["passages"][0], passage);
}

#[tokio::test]
async fn direct_passage_points_to_its_current_version_even_after_renumbering_or_removal() {
    let directory = tempfile::tempdir().unwrap();
    let db = directory.path().join("corpus.sqlite");
    let mut store = ReadStore::open(&db).unwrap();
    let sermon_id = write_fixture(
        &mut store,
        &[PassageInput {
            source_key: "opening",
            passage_number: 1,
            text: "🔔 Listen.",
            spans: std::slice::from_ref(&(0..10)),
        }],
    );
    let first = store
        .sermon(&sermon_id)
        .unwrap()
        .unwrap()
        .passages
        .remove(0);
    let server = LiveServer::start(&db, directory.path());
    let old_url = format!("/api/v1/passages/{}", first.citation.passage_id);
    let original = server.json(&old_url).await;
    assert_eq!(original["currentPassageId"], first.citation.passage_id);
    assert_eq!(original["spans"][0]["end"], 10);
    write_fixture(
        &mut store,
        &[PassageInput {
            source_key: "opening",
            passage_number: 8,
            text: "Please listen.",
            spans: &[],
        }],
    );
    let current = store
        .sermon(&sermon_id)
        .unwrap()
        .unwrap()
        .passages
        .remove(0);
    assert_ne!(current.citation.passage_id, first.citation.passage_id);
    let historical = server.json(&old_url).await;
    for field in ["text", "citation", "spans"] {
        assert_eq!(historical[field], original[field]);
    }
    assert_eq!(historical["currentPassageId"], current.citation.passage_id);
    let current_url = format!("/api/v1/passages/{}", current.citation.passage_id);
    let updated = server.json(&current_url).await;
    assert_eq!(updated["citation"]["passageNumber"], 8);
    assert_eq!(updated["currentPassageId"], current.citation.passage_id);
    write_fixture(&mut store, &[]);
    let removed = server.json(&old_url).await;
    assert!(removed.get("currentPassageId").unwrap().is_null());
    assert_eq!(removed["text"], original["text"]);
}
