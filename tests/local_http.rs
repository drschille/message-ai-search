use std::path::Path;

use axum::{Router, extract::State, routing::get};
use message_search::http::{LocalService, ServiceState};
use reqwest::{Client, Method, RequestBuilder};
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

    fn query_search(&self) -> RequestBuilder {
        self.client.request(
            Method::from_bytes(b"QUERY").unwrap(),
            format!("{}/api/v1/search", self.origin),
        )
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
    assert!(first.get("text").is_none());

    let page1 = server.get(&format!("{query}&limit=1"), 200).await;
    assert_eq!(page1["items"], json!([first]));
    assert_eq!(page1["nextOffset"], 1);
    let page2 = server.get(&format!("{query}&limit=1&offset=1"), 200).await;
    assert_eq!(page2["items"], json!([all["items"][1]]));
    assert_eq!(page2["offset"], 1);
    assert!(page2["nextOffset"].is_null());
    let with_text = server.get(&format!("{query}&includeText=true"), 200).await;
    assert_eq!(
        with_text["items"].as_array().unwrap().len(),
        all["items"].as_array().unwrap().len()
    );
    for (default_item, projected_item) in all["items"]
        .as_array()
        .unwrap()
        .iter()
        .zip(with_text["items"].as_array().unwrap())
    {
        assert_eq!(default_item["citation"], projected_item["citation"]);
        assert_eq!(default_item["snippet"], projected_item["snippet"]);
        let passage_id = projected_item["citation"]["passageId"].as_str().unwrap();
        let direct = server
            .get(&format!("/api/v1/passages/{passage_id}"), 200)
            .await;
        assert_eq!(projected_item["text"], direct["text"]);
    }
    let projected_page1 = server
        .get(&format!("{query}&limit=1&includeText=true"), 200)
        .await;
    assert_eq!(
        projected_page1["items"][0]["citation"],
        page1["items"][0]["citation"]
    );
    let query_projected = server
        .query_search()
        .json(&json!({"q": "\"KEEP watch\" listen", "includeText": true}))
        .send()
        .await
        .unwrap();
    assert_eq!(query_projected.status(), 200);
    assert_eq!(query_projected.json::<Value>().await.unwrap(), with_text);
    let empty = server.get("/api/v1/search?q=unmatched", 200).await;
    assert_eq!(
        empty,
        json!({"items": [], "limit": 20, "offset": 0, "nextOffset": null})
    );

    let boolean_query = r#"listen AND (watch OR "what to say") NOT music"#;
    let get_boolean = server
        .get("/api/v1/search?q=listen%20AND%20%28watch%20OR%20%22what%20to%20say%22%29%20NOT%20music&mode=boolean", 200)
        .await;
    assert_eq!(get_boolean["items"].as_array().unwrap().len(), 3);
    let query_response = server
        .query_search()
        .json(&json!({"q": boolean_query, "mode": "boolean"}))
        .send()
        .await
        .unwrap();
    assert_eq!(query_response.status(), 200);
    assert_eq!(query_response.json::<Value>().await.unwrap(), get_boolean);
    assert_eq!(
        server.get("/api/v1/search?q=faith%20OR%20hope", 200).await["items"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        server
            .get("/api/v1/search?q=listen&mode=unknown", 400)
            .await["error"]["code"],
        "invalid_request"
    );

    let vocabulary = server
        .get("/api/v1/search/vocabulary?term=LISTEN", 200)
        .await;
    assert_eq!(vocabulary["term"], "listen");
    assert_eq!(vocabulary["passageCount"], 3);
    let spelling = server
        .get("/api/v1/search/vocabulary?term=litsen&limit=1", 200)
        .await;
    assert_eq!(spelling["passageCount"], 0);
    assert_eq!(spelling["suggestions"].as_array().unwrap().len(), 1);
    assert_eq!(spelling["suggestions"][0]["term"], "listen");
    assert_eq!(spelling["suggestions"][0]["distance"], 1);
    assert_eq!(
        server
            .get("/api/v1/search/vocabulary?term=litsen&limit=1", 200)
            .await,
        spelling
    );
    assert_eq!(
        server
            .get("/api/v1/search/vocabulary?term=zzzzzz", 200)
            .await["suggestions"],
        json!([])
    );
    for route in [
        "/api/v1/search/vocabulary",
        "/api/v1/search/vocabulary?term=two%20words",
        "/api/v1/search/vocabulary?term=listen&limit=0",
        "/api/v1/search/vocabulary?term=listen&limit=21",
    ] {
        assert_eq!(
            server.get(route, 400).await["error"]["code"],
            "invalid_request"
        );
    }

    let phrase = "\"KEEP watch\" listen";
    for (criteria, expected) in [
        (json!({"q": phrase}), all),
        (json!({"q": phrase, "limit": 1}), page1),
        (json!({"q": phrase, "limit": 1, "offset": 1}), page2),
        (json!({"q": "unmatched"}), empty),
    ] {
        let response = server.query_search().json(&criteria).send().await.unwrap();
        assert_eq!(response.status(), 200);
        assert_eq!(response.json::<Value>().await.unwrap(), expected);
    }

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
async fn query_search_returns_json_errors_and_preserves_method_handling() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("sermons.sqlite");
    let server = Server::start(&database, Router::new()).await;

    for body in [
        "{",
        "{}",
        r#"["watch",1,0]"#,
        r#"{"q":" "}"#,
        r#"{"q":"\"watch"}"#,
        r#"{"q":"watch","limit":101}"#,
        r#"{"q":"watch","limit":null}"#,
        r#"{"q":"watch","offset":-1}"#,
        r#"{"q":"watch","mode":"unknown"}"#,
        r#"{"q":"watch","includeText":"yes"}"#,
    ] {
        let response = server
            .query_search()
            .header("content-type", "application/json")
            .body(body)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 400, "{body}");
        let error = response.json::<Value>().await.unwrap();
        assert_eq!(error["error"]["code"], "invalid_request");
        assert!(error["error"]["message"].is_string());
    }

    let response = server
        .query_search()
        .header("content-type", "text/plain")
        .body(r#"{"q":"watch"}"#)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 415);
    assert_eq!(response.headers()["accept-query"], "application/json");
    let error = response.json::<Value>().await.unwrap();
    assert_eq!(error["error"]["code"], "unsupported_media_type");
    assert!(error["error"]["message"].is_string());

    let response = server
        .client
        .post(format!("{}/api/v1/search", server.origin))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 405);
    assert_eq!(response.headers()["allow"], "GET, HEAD, QUERY");
    assert_eq!(
        response.json::<Value>().await.unwrap()["error"]["code"],
        "method_not_allowed"
    );
    assert_eq!(
        server.get("/api/v1/search?q=watch", 200).await["items"],
        json!([])
    );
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
    let mut original = server.get(&passage_url, 200).await;
    assert_eq!(
        original.as_object_mut().unwrap().remove("currentPassageId"),
        Some(json!(passage_id))
    );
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
    let mut historical = server.get(&passage_url, 200).await;
    assert_eq!(
        historical
            .as_object_mut()
            .unwrap()
            .remove("currentPassageId"),
        Some(current["passages"][0]["citation"]["passageId"].clone())
    );
    assert_eq!(historical, original);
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

const ANNOTATIONS: &str = "/api/v1/annotations";

impl Server {
    async fn send_json(&self, request: reqwest::RequestBuilder, expected_status: u16) -> Value {
        let response = request.send().await.unwrap();
        assert_eq!(response.status().as_u16(), expected_status);
        assert_eq!(response.headers()["content-type"], "application/json");
        assert!(
            !response
                .headers()
                .contains_key("access-control-allow-origin")
        );
        response.json().await.unwrap()
    }

    fn request(&self, method: reqwest::Method, route: &str) -> reqwest::RequestBuilder {
        self.client
            .request(method, format!("{}{route}", self.origin))
    }
}

fn annotation_routes() -> Router<ServiceState> {
    message_search::http::annotations::routes()
}

fn seed_annotation_targets(database: &Path) -> (String, Vec<message_search::Passage>) {
    let mut store = message_search::ReadStore::open(database).unwrap();
    let sermon_id = write_fixture(
        &mut store,
        "annotation-fixture",
        &[
            (1, "🔔 Listen.\nKeep watch.", &[0..10, 11..22]),
            (2, "Have patience.", std::slice::from_ref(&(0..14))),
        ],
    );
    let passages = store.sermon(&sermon_id).unwrap().unwrap().passages;
    (sermon_id, passages)
}

fn note_for(passage: &message_search::Passage) -> Value {
    json!({
        "passageId": passage.citation.passage_id,
        "anchor": {"type": "span", "spanId": passage.spans[0].span_id},
        "kind": "note", "body": "Return to this line.", "color": null,
    })
}

#[tokio::test]
async fn creates_and_lists_notes_and_highlights_in_both_orders_across_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("annotations.sqlite");
    let (_, passages) = seed_annotation_targets(&database);
    let server = Server::start(&database, annotation_routes()).await;
    let note = server
        .send_json(
            server
                .request(reqwest::Method::POST, ANNOTATIONS)
                .json(&note_for(&passages[1])),
            201,
        )
        .await;
    let highlight = server
        .send_json(
            server
                .request(reqwest::Method::POST, ANNOTATIONS)
                .json(&json!({
                    "passageId": passages[0].citation.passage_id, "kind": "highlight",
                    "anchor": {"type":"range","start":11,"end":22,"quote":"Keep watch."},
                    "body": null, "color":"#ABCDEF",
                })),
            201,
        )
        .await;
    assert_eq!(note["kind"], "note");
    assert_eq!(note["anchor"]["spanId"], passages[1].spans[0].span_id);
    assert_eq!(note["body"], "Return to this line.");
    assert!(note["color"].is_null());
    assert_eq!(highlight["color"], "#ABCDEF");
    assert_eq!(
        highlight["anchor"],
        json!({"type":"range","start":11,"end":22,"quote":"Keep watch."})
    );
    assert_eq!(highlight["createdAt"], highlight["updatedAt"]);
    assert!(highlight["createdAt"].as_str().unwrap().ends_with('Z'));
    assert!(highlight["annotationId"].is_string());
    assert_eq!(server.get(ANNOTATIONS, 200).await, json!([note, highlight]));
    assert_eq!(
        server.get(&format!("{ANNOTATIONS}?sort=sermon"), 200).await,
        json!([highlight, note])
    );
    drop(server);

    let reopened = Server::start(&database, annotation_routes()).await;
    assert_eq!(
        reopened
            .get(&format!("{ANNOTATIONS}?sort=created"), 200)
            .await,
        json!([note, highlight])
    );
    for sort in ["created", "sermon"] {
        let filter = format!(
            "{ANNOTATIONS}?sort={sort}&passageId={}",
            passages[0].citation.passage_id
        );
        assert_eq!(reopened.get(&filter, 200).await, json!([highlight]));
    }
    assert_eq!(
        reopened
            .get(&format!("{ANNOTATIONS}?sort=other"), 400)
            .await["error"]["code"],
        "invalid_request"
    );
}

#[tokio::test]
async fn patches_present_fields_and_deletes_with_structured_missing_errors() {
    use reqwest::Method;

    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("annotations.sqlite");
    let (_, passages) = seed_annotation_targets(&database);
    let server = Server::start(&database, annotation_routes()).await;
    let original = server
        .send_json(
            server
                .request(Method::POST, ANNOTATIONS)
                .json(&note_for(&passages[0])),
            201,
        )
        .await;
    let route = format!(
        "{ANNOTATIONS}/{}",
        original["annotationId"].as_str().unwrap()
    );
    let changed = server
        .send_json(
            server
                .request(Method::PATCH, &route)
                .json(&json!({"body":"Updated note"})),
            200,
        )
        .await;
    assert_eq!(changed["body"], "Updated note");
    for key in [
        "annotationId",
        "passageId",
        "anchor",
        "kind",
        "color",
        "createdAt",
    ] {
        assert_eq!(changed[key], original[key]);
    }
    assert!(changed["updatedAt"].as_str().unwrap() >= original["updatedAt"].as_str().unwrap());

    for payload in [
        json!({"body":null}),
        json!({"anchor":null}),
        json!({"annotationId":"other"}),
        json!({"passageId":"other"}),
        json!({"kind":"highlight"}),
        json!({"createdAt":"other"}),
    ] {
        let error = server
            .send_json(server.request(Method::PATCH, &route).json(&payload), 400)
            .await;
        assert_eq!(error["error"]["code"], "invalid_request");
    }
    assert_eq!(server.get(ANNOTATIONS, 200).await, json!([changed]));
    let deleted = server.request(Method::DELETE, &route).send().await.unwrap();
    assert_eq!(deleted.status(), 204);
    assert!(deleted.bytes().await.unwrap().is_empty());
    assert_eq!(server.get(ANNOTATIONS, 200).await, json!([]));
    let patch_error = server
        .send_json(
            server
                .request(Method::PATCH, &route)
                .json(&json!({"body":"Missing"})),
            404,
        )
        .await;
    assert_eq!(patch_error["error"]["code"], "not_found");
    let delete_error = server
        .send_json(server.request(Method::DELETE, &route), 404)
        .await;
    assert_eq!(delete_error["error"]["code"], "not_found");
    let mut missing_target = note_for(&passages[0]);
    missing_target["passageId"] = json!("unknown");
    let target_error = server
        .send_json(
            server
                .request(Method::POST, ANNOTATIONS)
                .json(&missing_target),
            404,
        )
        .await;
    assert_eq!(target_error["error"]["code"], "not_found");
}

#[tokio::test]
async fn rejects_foreign_writes_and_non_json_bodies_before_changing_annotations() {
    use reqwest::{
        Method,
        header::{CONTENT_TYPE, HOST, ORIGIN},
    };

    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("annotations.sqlite");
    let (_, passages) = seed_annotation_targets(&database);
    let server = Server::start(&database, annotation_routes()).await;
    let payload = note_for(&passages[0]);
    let original = server
        .send_json(
            server
                .request(Method::POST, ANNOTATIONS)
                .header(ORIGIN, &server.origin)
                .header(CONTENT_TYPE, "application/json; charset=utf-8")
                .body(payload.to_string()),
            201,
        )
        .await;
    let route = format!(
        "{ANNOTATIONS}/{}",
        original["annotationId"].as_str().unwrap()
    );
    for request in [
        server.request(Method::POST, ANNOTATIONS).json(&payload),
        server
            .request(Method::PATCH, &route)
            .json(&json!({"body":"Foreign update"})),
        server.request(Method::DELETE, &route),
    ] {
        let error = server
            .send_json(
                request
                    .header(ORIGIN, "http://foreign.example")
                    .header(HOST, "foreign.example"),
                403,
            )
            .await;
        assert_eq!(error["error"]["code"], "forbidden_origin");
    }
    for request in [
        server
            .request(Method::POST, ANNOTATIONS)
            .header(ORIGIN, "null")
            .body("invalid"),
        server
            .request(Method::POST, ANNOTATIONS)
            .header(ORIGIN, &server.origin)
            .header(ORIGIN, "http://foreign.example")
            .json(&payload),
    ] {
        assert_eq!(
            server.send_json(request, 403).await["error"]["code"],
            "forbidden_origin"
        );
    }
    assert_eq!(server.get(ANNOTATIONS, 200).await, json!([original]));

    for (method, path, body) in [
        (Method::POST, ANNOTATIONS, payload.to_string()),
        (
            Method::PATCH,
            route.as_str(),
            json!({"body":"Should not persist"}).to_string(),
        ),
    ] {
        let request = server.request(method.clone(), path).body(body.clone());
        assert_eq!(
            server.send_json(request, 400).await["error"]["code"],
            "invalid_request"
        );
        let request = server
            .request(method, path)
            .header(CONTENT_TYPE, "text/plain")
            .body(body);
        assert_eq!(
            server.send_json(request, 400).await["error"]["code"],
            "invalid_request"
        );
    }
    assert_eq!(server.get(ANNOTATIONS, 200).await, json!([original]));
    let local = server
        .send_json(
            server
                .request(Method::PATCH, &route)
                .json(&json!({"body":"Agent edit"})),
            200,
        )
        .await;
    assert_eq!(local["body"], "Agent edit");
    let deleted = server
        .request(Method::DELETE, &route)
        .header(ORIGIN, &server.origin)
        .send()
        .await
        .unwrap();
    assert_eq!(deleted.status(), 204);
    assert_eq!(server.get(ANNOTATIONS, 200).await, json!([]));
}

#[tokio::test]
async fn keeps_historical_annotations_readable_and_rejects_invalid_anchors() {
    use reqwest::Method;

    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("annotations.sqlite");
    let (sermon_id, passages) = seed_annotation_targets(&database);
    let server = Server::start(&database, annotation_routes()).await;
    let target = &passages[0];
    let mut note = note_for(target);
    for anchor in [
        json!({"type":"range","start":1,"end":2,"quote":"🔔"}),
        json!({"type":"range","start":11,"end":100,"quote":"Keep watch."}),
        json!({"type":"range","start":11,"end":22,"quote":"Keep vigil."}),
        json!({"type":"span","spanId":passages[1].spans[0].span_id}),
    ] {
        note["anchor"] = anchor;
        let error = server
            .send_json(server.request(Method::POST, ANNOTATIONS).json(&note), 422)
            .await;
        assert_eq!(error["error"]["code"], "invalid_anchor");
    }
    assert_eq!(server.get(ANNOTATIONS, 200).await, json!([]));

    note["anchor"] = json!({"type":"range","start":11,"end":22,"quote":"Keep watch."});
    let historical = server
        .send_json(server.request(Method::POST, ANNOTATIONS).json(&note), 201)
        .await;
    let mut writer = message_search::ReadStore::open(&database).unwrap();
    assert_eq!(
        write_fixture(
            &mut writer,
            "annotation-fixture",
            &[
                (1, "🔔 Listen.\nKeep vigil.", &[0..10, 11..22]),
                (2, "Have patience.", std::slice::from_ref(&(0..14))),
            ]
        ),
        sermon_id
    );
    let current = writer
        .sermon(&sermon_id)
        .unwrap()
        .unwrap()
        .passages
        .remove(0);
    assert_ne!(current.citation.passage_id, target.citation.passage_id);
    let filtered = format!("{ANNOTATIONS}?passageId={}", target.citation.passage_id);
    assert_eq!(server.get(&filtered, 200).await, json!([historical]));
    let route = format!(
        "{ANNOTATIONS}/{}",
        historical["annotationId"].as_str().unwrap()
    );
    let edited = server
        .send_json(
            server
                .request(Method::PATCH, &route)
                .json(&json!({"body":"Edited after correction"})),
            200,
        )
        .await;
    assert_eq!(edited["passageId"], historical["passageId"]);
    assert_eq!(edited["anchor"], historical["anchor"]);

    let span = json!({"type":"span","spanId":target.spans[0].span_id});
    let reanchor = server
        .send_json(
            server
                .request(Method::PATCH, &route)
                .json(&json!({"anchor":span})),
            422,
        )
        .await;
    assert_eq!(reanchor["error"]["code"], "invalid_anchor");
    let create = server
        .send_json(server.request(Method::POST, ANNOTATIONS).json(&note), 422)
        .await;
    assert_eq!(create["error"]["code"], "invalid_anchor");
    assert_eq!(server.get(ANNOTATIONS, 200).await, json!([edited]));

    note["passageId"] = json!(current.citation.passage_id);
    note["anchor"]["quote"] = json!("Keep vigil.");
    let new_note = server
        .send_json(server.request(Method::POST, ANNOTATIONS).json(&note), 201)
        .await;
    assert_eq!(new_note["anchor"]["quote"], "Keep vigil.");
    assert_eq!(new_note["passageId"], current.citation.passage_id);
}

#[tokio::test]
async fn distinguishes_out_of_bounds_integer_offsets_from_invalid_json_fields() {
    use reqwest::Method;

    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("annotations.sqlite");
    let (_, passages) = seed_annotation_targets(&database);
    let server = Server::start(&database, annotation_routes()).await;
    let original = server
        .send_json(
            server
                .request(Method::POST, ANNOTATIONS)
                .json(&note_for(&passages[0])),
            201,
        )
        .await;
    let route = format!(
        "{ANNOTATIONS}/{}",
        original["annotationId"].as_str().unwrap()
    );
    for (start, end, status, code) in [
        ("-1", "9", 422, "invalid_anchor"),
        ("0", "4294967296", 422, "invalid_anchor"),
        ("0", "18446744073709551616", 422, "invalid_anchor"),
        ("0", "1.5", 400, "invalid_request"),
        ("0", "\"9\"", 400, "invalid_request"),
    ] {
        let anchor: Value = serde_json::from_str(&format!(
            r#"{{"type":"range","start":{start},"end":{end},"quote":"Listen."}}"#
        ))
        .unwrap();
        let mut create = note_for(&passages[0]);
        create["anchor"] = anchor.clone();
        for request in [
            server.request(Method::POST, ANNOTATIONS).json(&create),
            server
                .request(Method::PATCH, &route)
                .json(&json!({"anchor": anchor})),
        ] {
            assert_eq!(
                server.send_json(request, status).await["error"]["code"],
                code
            );
        }
    }
    assert_eq!(server.get(ANNOTATIONS, 200).await, json!([original]));
}
