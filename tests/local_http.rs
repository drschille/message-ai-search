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
async fn annotation_reads_are_public_across_owners_and_keep_filters_and_sorting() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("annotations.sqlite");
    let (_, passages) = seed_annotation_targets(&database);
    let mut store = message_search::ReadStore::open(&database).unwrap();
    for (owner, passage, body) in [
        ("auth0|alice", &passages[0], "First passage"),
        ("auth0|bob", &passages[1], "Second passage"),
    ] {
        store
            .create_annotation_for_owner(
                message_search::NewAnnotation {
                    passage_id: passage.citation.passage_id.clone(),
                    anchor: message_search::AnnotationAnchor::Span {
                        span_id: passage.spans[0].span_id.clone(),
                    },
                    kind: message_search::AnnotationKind::Note,
                    body: Some(body.to_owned()),
                    color: None,
                },
                Some(owner),
            )
            .unwrap();
    }
    drop(store);
    let server = Server::start(&database, annotation_routes()).await;
    let all = server.get(ANNOTATIONS, 200).await;
    assert_eq!(all.as_array().unwrap().len(), 2);
    let mut bodies: Vec<_> = all
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["body"].as_str().unwrap())
        .collect();
    bodies.sort_unstable();
    assert_eq!(bodies, ["First passage", "Second passage"]);
    assert_eq!(
        server.get(&format!("{ANNOTATIONS}?sort=sermon"), 200).await[0]["body"],
        "First passage"
    );
    assert_eq!(
        server
            .get(
                &format!(
                    "{ANNOTATIONS}?passageId={}",
                    passages[1].citation.passage_id
                ),
                200,
            )
            .await
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test]
async fn annotation_mutations_are_unavailable_without_auth0() {
    use reqwest::Method;

    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("annotations.sqlite");
    let (_, passages) = seed_annotation_targets(&database);
    let mut store = message_search::ReadStore::open(&database).unwrap();
    let original = store
        .create_annotation(message_search::NewAnnotation {
            passage_id: passages[0].citation.passage_id.clone(),
            anchor: message_search::AnnotationAnchor::Span {
                span_id: passages[0].spans[0].span_id.clone(),
            },
            kind: message_search::AnnotationKind::Note,
            body: Some("Return to this line.".into()),
            color: None,
        })
        .unwrap();
    drop(store);
    let server = Server::start(&database, annotation_routes()).await;
    let route = format!("{ANNOTATIONS}/{}", original.annotation_id);
    let create = server
        .request(Method::POST, ANNOTATIONS)
        .json(&note_for(&passages[1]))
        .send()
        .await
        .unwrap();
    assert_eq!(create.status(), 401);
    for request in [
        server
            .request(Method::PATCH, &route)
            .json(&json!({"body":"Anonymous edit"})),
        server.request(Method::DELETE, &route),
    ] {
        assert_eq!(request.send().await.unwrap().status(), 401);
    }
    assert_eq!(
        server.get(ANNOTATIONS, 200).await[0]["body"],
        "Return to this line."
    );
}
