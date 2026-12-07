use std::path::Path;

use axum::{Router, extract::State, routing::get};
use message_search::http::{LocalService, ServiceState};
use reqwest::Client;
use serde_json::{Value, json};
use tokio::task::JoinHandle;

struct Server {
    origin: String,
    client: Client,
    task: JoinHandle<std::io::Result<()>>,
}

impl Server {
    async fn start(database: &Path, routes: Router<ServiceState>) -> Self {
        let service = LocalService::bind(database, 0).await.unwrap();
        let origin = service.origin().to_owned();
        let client = Client::builder()
            .no_proxy()
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .unwrap();
        let task = tokio::spawn(service.serve(routes));
        Self {
            origin,
            client,
            task,
        }
    }

    async fn get(&self, route: &str, expected_status: u16) -> Value {
        let response = self
            .client
            .get(format!("{}{route}", self.origin))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status().as_u16(), expected_status);
        assert_eq!(response.headers()["content-type"], "application/json");
        assert!(
            !response
                .headers()
                .contains_key("access-control-allow-origin")
        );
        response.json().await.unwrap()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}

#[tokio::test]
async fn serves_composable_routes_on_loopback_with_a_shared_origin() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("missing").join("sermons.sqlite");
    let routes = Router::new().route(
        "/test/origin",
        get(|State(state): State<ServiceState>| async move {
            axum::Json(json!({"origin": state.origin()}))
        }),
    );
    let server = Server::start(&database, routes).await;
    let address = reqwest::Url::parse(&server.origin).unwrap();
    assert_eq!(address.host_str(), Some("127.0.0.1"));
    assert_ne!(address.port(), Some(0));
    assert_eq!(
        server.get("/test/origin", 200).await,
        json!({"origin": server.origin})
    );
    assert_eq!(
        server.get("/api/v1/unknown", 404).await,
        json!({"error": {"code": "not_found", "message": "Route not found."}})
    );
    assert!(!database.exists());
}

#[tokio::test]
async fn health_recovers_on_the_same_listener_when_database_access_is_restored() {
    let dir = tempfile::tempdir().unwrap();
    let parent = dir.path().join("corpus");
    let database = parent.join("sermons.sqlite");
    let read_routes = Router::new().route(
        "/test/read",
        get(|State(state): State<ServiceState>| async move {
            state
                .with_store(|store| store.sermon("fixture"))
                .await
                .map(|sermon| axum::Json(json!({"exists": sermon.is_some()})))
        }),
    );
    let server = Server::start(&database, read_routes).await;
    for route in ["/api/v1/health", "/test/read"] {
        assert_eq!(server.get(route, 503).await["error"]["code"], "unavailable");
    }
    std::fs::create_dir(parent).unwrap();
    assert_eq!(
        server.get("/api/v1/health", 200).await,
        json!({"status": "ok"})
    );
    assert_eq!(
        server.get("/test/read", 200).await,
        json!({"exists": false})
    );
    assert!(database.is_file());

    let writer = rusqlite::Connection::open(&database).unwrap();
    writer.execute_batch("BEGIN EXCLUSIVE").unwrap();
    assert_eq!(
        server.get("/api/v1/health", 503).await["error"]["code"],
        "unavailable"
    );
    writer.execute_batch("ROLLBACK").unwrap();
    assert_eq!(
        server.get("/api/v1/health", 200).await,
        json!({"status": "ok"})
    );
    assert_eq!(
        server.get("/test/read", 200).await,
        json!({"exists": false})
    );
}

fn write_fixture(
    store: &mut message_search::ReadStore,
    key: &str,
    paragraphs: &[(u32, &str, &[std::ops::Range<u32>])],
) -> String {
    let keys: Vec<_> = paragraphs
        .iter()
        .map(|(number, _, _)| number.to_string())
        .collect();
    let passages: Vec<_> = paragraphs
        .iter()
        .zip(&keys)
        .map(
            |((number, text, spans), key)| message_search::PassageInput {
                source_key: key,
                passage_number: *number,
                text,
                spans,
            },
        )
        .collect();
    store
        .write_sermon(&message_search::SermonInput {
            source_key: key,
            title: "A fictional sermon",
            date_code: "00-0000",
            passages: &passages,
        })
        .unwrap()
}

#[tokio::test]
async fn search_exposes_ranked_pages_and_structured_validation_errors() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("sermons.sqlite");
    let mut store = message_search::ReadStore::open(&database).unwrap();
    write_fixture(
        &mut store,
        "fixture",
        &[
            (1, "Keep watch. Listen today now.", &[]),
            (2, "Keep watch. Keep watch. Listen.", &[]),
            (3, "Keep a watch. Listen.", &[]),
        ],
    );
    drop(store);
    let server = Server::start(&database, Router::new()).await;
    let query = "/api/v1/search?q=%22KEEP%20watch%22%20listen";
    let all = server.get(query, 200).await;
    assert_eq!(all["limit"], 20);
    assert_eq!(all["offset"], 0);
    assert!(all["nextOffset"].is_null());
    assert_eq!(all["items"].as_array().unwrap().len(), 2);
    let first = &all["items"][0];
    assert_eq!(first["snippet"], "Keep watch. Keep watch. Listen.");
    assert_eq!(first["citation"]["passageNumber"], 2);
    assert_eq!(first["citation"]["dateCode"], "00-0000");
    assert_eq!(first["citation"]["title"], "A fictional sermon");
    for key in ["passageId", "sermonId"] {
        assert!(first["citation"][key].is_string());
    }

    let page1 = server.get(&format!("{query}&limit=1"), 200).await;
    assert_eq!(page1["items"], json!([first]));
    assert_eq!(page1["nextOffset"], 1);
    let page2 = server.get(&format!("{query}&limit=1&offset=1"), 200).await;
    assert_eq!(page2["items"], json!([all["items"][1]]));
    assert_eq!(page2["offset"], 1);
    assert!(page2["nextOffset"].is_null());
    assert_eq!(
        server.get("/api/v1/search?q=unmatched", 200).await,
        json!({"items": [], "limit": 20, "offset": 0, "nextOffset": null})
    );

    for query in [
        "",
        "?q=%20",
        "?q=watch&limit=bogus",
        "?q=watch&limit=101",
        "?q=watch&offset=-1",
        "?q=%22watch",
    ] {
        let error = server.get(&format!("/api/v1/search{query}"), 400).await;
        assert_eq!(error["error"]["code"], "invalid_request");
        assert!(error["error"]["message"].is_string());
    }
}

#[tokio::test]
async fn reads_current_sermon_and_keeps_the_original_citation_resolvable_after_correction() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("sermons.sqlite");
    let mut store = message_search::ReadStore::open(&database).unwrap();
    let sermon_id = write_fixture(
        &mut store,
        "fixture",
        &[
            (4, "🔔 Listen.\nKeep watch.", &[0..10, 11..22]),
            (8, "Another passage.", &[]),
        ],
    );
    let server = Server::start(&database, Router::new()).await;
    let search = server.get("/api/v1/search?q=watch", 200).await;
    let citation = &search["items"][0]["citation"];
    let passage_id = citation["passageId"].as_str().unwrap();
    let sermon_url = format!("/api/v1/sermons/{sermon_id}");
    let passage_url = format!("/api/v1/passages/{passage_id}");
    let original = server.get(&passage_url, 200).await;
    assert_eq!(&original["citation"], citation);
    assert_eq!(original["text"], "🔔 Listen.\nKeep watch.");
    let span = &original["spans"][1];
    assert!(span["spanId"].is_string());
    let units: Vec<_> = original["text"].as_str().unwrap().encode_utf16().collect();
    let start = span["start"].as_u64().unwrap() as usize;
    let end = span["end"].as_u64().unwrap() as usize;
    assert_eq!((start, end), (11, 22));
    assert_eq!(
        String::from_utf16(&units[start..end]).unwrap(),
        "Keep watch."
    );
    let sermon = server.get(&sermon_url, 200).await;
    assert_eq!(sermon["sermonId"], sermon_id);
    assert_eq!(sermon["dateCode"], "00-0000");
    assert_eq!(sermon["title"], "A fictional sermon");
    assert_eq!(sermon["passages"][0], original);
    assert_eq!(sermon["passages"][1]["citation"]["passageNumber"], 8);

    write_fixture(
        &mut store,
        "fixture",
        &[
            (4, "🔔 Listen.\nKeep vigil.", &[0..10, 11..22]),
            (8, "Another passage.", &[]),
        ],
    );
    let current = server.get(&sermon_url, 200).await;
    assert_eq!(current["passages"][0]["text"], "🔔 Listen.\nKeep vigil.");
    assert_ne!(current["passages"][0]["citation"]["passageId"], passage_id);
    assert_eq!(server.get(&passage_url, 200).await, original);
    assert_eq!(
        server.get("/api/v1/search?q=watch", 200).await["items"],
        json!([])
    );
    for route in [
        "/api/v1/sermons/unknown",
        "/api/v1/passages/unknown",
        "/api/v1/passages/unknown%2Fpart",
    ] {
        assert_eq!(server.get(route, 404).await["error"]["code"], "not_found");
    }
    assert_eq!(
        server.get("/api/v1/passages/%FF", 400).await["error"]["code"],
        "invalid_request"
    );
}
