//! Shared loopback HTTP service for the local v1 API.

pub mod annotations;
pub mod browser;
mod database;
mod error;
pub mod mcp;
mod reads;

pub use error::ApiError;

use std::{
    io,
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{
    Json, Router,
    extract::State,
    http::{Method, Request, StatusCode, header::AUTHORIZATION},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, jwk::JwkSet};
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;
use tokio::sync::RwLock;

use crate::{ReadStore, StoreError};

use database::Database;

pub const DEFAULT_PORT: u16 = 8987;

/// Shared state for read routes and separately mounted application routes.
#[derive(Clone)]
pub struct ServiceState {
    origin: Arc<str>,
    database: Arc<Database>,
    auth: Option<Auth0Config>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Auth0Config {
    domain: String,
    audience: String,
    client_id: String,
    #[serde(skip)]
    issuer: String,
    #[serde(skip)]
    jwks_uri: String,
    #[serde(skip)]
    client: reqwest::Client,
    #[serde(skip)]
    jwks: Arc<RwLock<Option<(Instant, JwkSet)>>>,
}

impl Auth0Config {
    fn from_env() -> io::Result<Option<Self>> {
        Self::from_values(
            std::env::var("AUTH0_DOMAIN").ok(),
            std::env::var("AUTH0_AUDIENCE").ok(),
            std::env::var("AUTH0_CLIENT_ID").ok(),
        )
    }

    fn from_values(
        domain: Option<String>,
        audience: Option<String>,
        client_id: Option<String>,
    ) -> io::Result<Option<Self>> {
        match (domain, audience, client_id) {
            (None, None, None) => Ok(None),
            (Some(domain), Some(audience), Some(client_id))
                if !domain.trim().is_empty()
                    && !audience.trim().is_empty()
                    && !client_id.trim().is_empty() =>
            {
                let domain = domain.trim().trim_end_matches('/').to_owned();
                let audience = audience.trim().to_owned();
                let client_id = client_id.trim().to_owned();
                let issuer = format!("https://{domain}/");
                let jwks_uri = format!("https://{domain}/.well-known/jwks.json");
                Ok(Some(Self {
                    domain,
                    audience,
                    client_id,
                    issuer,
                    jwks_uri,
                    client: reqwest::Client::builder()
                        .timeout(Duration::from_secs(5))
                        .build()
                        .map_err(|_| io::Error::other("Could not initialize Auth0 HTTPS client"))?,
                    jwks: Arc::new(RwLock::new(None)),
                }))
            }
            _ => Ok(None),
        }
    }
}

#[derive(Deserialize)]
struct TokenClaims {
    sub: String,
}

impl Auth0Config {
    async fn decoding_key(&self, kid: &str) -> Result<DecodingKey, ()> {
        if let Some((created, set)) = self.jwks.read().await.as_ref()
            && created.elapsed() < Duration::from_secs(3600)
        {
            if let Some(key) = set.find(kid) {
                return DecodingKey::from_jwk(key).map_err(|_| ());
            }
            if created.elapsed() < Duration::from_secs(30) {
                return Err(());
            }
        }
        let set = self
            .client
            .get(&self.jwks_uri)
            .send()
            .await
            .map_err(|_| ())?
            .error_for_status()
            .map_err(|_| ())?
            .json::<JwkSet>()
            .await
            .map_err(|_| ())?;
        let decoding_key = match set.find(kid) {
            Some(key) => DecodingKey::from_jwk(key).map_err(|_| ())?,
            None => {
                *self.jwks.write().await = Some((Instant::now(), set));
                return Err(());
            }
        };
        *self.jwks.write().await = Some((Instant::now(), set));
        Ok(decoding_key)
    }

    async fn validate(&self, token: &str) -> Result<TokenClaims, ()> {
        let header = jsonwebtoken::decode_header(token).map_err(|_| ())?;
        if header.alg != Algorithm::RS256 {
            return Err(());
        }
        let key = self.decoding_key(header.kid.as_deref().ok_or(())?).await?;
        self.validate_with_key(token, &key)
    }

    fn validate_with_key(&self, token: &str, key: &DecodingKey) -> Result<TokenClaims, ()> {
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_issuer(&[&self.issuer]);
        validation.set_audience(&[&self.audience]);
        decode::<TokenClaims>(token, &key, &validation)
            .map(|data| data.claims)
            .map_err(|_| ())
    }
}

impl ServiceState {
    pub fn origin(&self) -> &str {
        &self.origin
    }

    /// Run a synchronous store operation on the shared database connection.
    pub async fn with_store<T, F>(&self, operation: F) -> Result<T, ApiError>
    where
        T: Send + 'static,
        F: FnOnce(&mut ReadStore) -> Result<T, StoreError> + Send + 'static,
    {
        self.database.run(operation).await
    }
}

pub struct LocalService {
    listener: TcpListener,
    state: ServiceState,
}

impl LocalService {
    /// Start listening on IPv4 loopback. Port zero selects a free port.
    pub async fn bind(database: impl Into<PathBuf>, port: u16) -> io::Result<Self> {
        Self::bind_on(database, loopback(port).into()).await
    }

    /// Start listening on the supplied address.
    pub async fn bind_on(database: impl Into<PathBuf>, address: SocketAddr) -> io::Result<Self> {
        let auth = Auth0Config::from_env()?;
        Self::bind_on_with_auth(database, address, auth).await
    }

    async fn bind_on_with_auth(
        database: impl Into<PathBuf>,
        address: SocketAddr,
        auth: Option<Auth0Config>,
    ) -> io::Result<Self> {
        let listener = TcpListener::bind(address).await?;
        let origin = format!("http://{}", listener.local_addr()?);
        let database = Arc::new(Database::new(database.into()));
        let state = ServiceState {
            origin: origin.into(),
            database,
            auth,
        };
        Ok(Self { listener, state })
    }

    pub fn origin(&self) -> &str {
        self.state.origin()
    }

    /// Serve the API and any additional routes using the same service state.
    pub async fn serve(self, additional_routes: Router<ServiceState>) -> io::Result<()> {
        let auth_state = self.state.clone();
        let app = reads::routes()
            .merge(mcp::routes())
            .route("/auth/config", get(auth_config))
            .merge(additional_routes)
            .fallback(|| async { ApiError::not_found("Route not found.") })
            .method_not_allowed_fallback(|| async { ApiError::method_not_allowed() })
            .with_state(self.state)
            .layer(middleware::from_fn_with_state(auth_state, authenticate));
        axum::serve(self.listener, app).await
    }
}

async fn authenticate(
    State(state): State<ServiceState>,
    mut request: Request<axum::body::Body>,
    next: Next,
) -> Response {
    if !requires_auth(request.method(), request.uri().path()) {
        return next.run(request).await;
    }
    let token = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "));
    let claims = match (state.auth.as_ref(), token) {
        (Some(auth), Some(token)) => auth.validate(token).await.ok(),
        _ => None,
    };
    if let Some(claims) = claims {
        request.extensions_mut().insert(AuthSubject(claims.sub));
        next.run(request).await
    } else {
        (StatusCode::UNAUTHORIZED, Json(serde_json::json!({
            "error": { "code": "unauthorized", "message": "A valid bearer access token is required." }
        }))).into_response()
    }
}

fn requires_auth(method: &Method, path: &str) -> bool {
    match path {
        "/api/v1/annotations" => *method == Method::POST,
        "/api/v1/ai" => true,
        _ if path.starts_with("/api/v1/annotations/") => {
            *method == Method::PATCH || *method == Method::DELETE
        }
        _ if path.starts_with("/api/v1/ai/") => true,
        _ => false,
    }
}

#[derive(Clone, Debug)]
pub(super) struct AuthSubject(pub String);

async fn auth_config(
    axum::extract::State(state): axum::extract::State<ServiceState>,
) -> Json<Option<Auth0Config>> {
    Json(state.auth)
}

fn loopback(port: u16) -> SocketAddrV4 {
    SocketAddrV4::new(Ipv4Addr::LOCALHOST, port)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_address_is_ipv4_loopback_on_the_contract_port() {
        assert_eq!(loopback(DEFAULT_PORT).to_string(), "127.0.0.1:8987");
    }

    #[test]
    fn auth0_configuration_is_disabled_when_settings_are_absent_or_incomplete() {
        assert!(
            Auth0Config::from_values(None, None, None)
                .unwrap()
                .is_none()
        );
        assert!(
            Auth0Config::from_values(
                Some("example.auth0.com".into()),
                Some("https://sermons.example/api".into()),
                Some("client-id".into()),
            )
            .unwrap()
            .is_some()
        );
        assert!(
            Auth0Config::from_values(
                Some("example.auth0.com".into()),
                None,
                Some("client-id".into()),
            )
            .unwrap()
            .is_none()
        );
        assert!(
            Auth0Config::from_values(
                Some(" ".into()),
                Some("audience".into()),
                Some("client-id".into()),
            )
            .unwrap()
            .is_none()
        );
    }

    #[test]
    fn only_annotation_writes_and_ai_routes_are_protected() {
        assert!(!requires_auth(&Method::GET, "/api/v1/search"));
        assert!(!requires_auth(&Method::GET, "/api/v1/annotations"));
        assert!(requires_auth(&Method::POST, "/api/v1/annotations"));
        assert!(requires_auth(&Method::PATCH, "/api/v1/annotations/id"));
        assert!(requires_auth(&Method::DELETE, "/api/v1/annotations/id"));
        assert!(requires_auth(&Method::POST, "/api/v1/ai/answer"));
        assert!(!requires_auth(&Method::GET, "/api/v1/health"));
    }

    #[tokio::test]
    async fn network_listener_without_auth0_serves_public_reads_and_rejects_writes() {
        let directory = tempfile::tempdir().unwrap();
        let database = directory.path().join("search.sqlite");
        let mut store = ReadStore::open(&database).unwrap();
        let spans = [0..7];
        let sermon_id = store
            .write_sermon(&crate::SermonInput {
                source_key: "fixture",
                title: "Title",
                date_code: "00-0000",
                passages: &[crate::PassageInput {
                    source_key: "passage",
                    passage_number: 1,
                    text: "Attend watch.",
                    spans: &spans,
                }],
            })
            .unwrap();
        let passage = store
            .sermon(&sermon_id)
            .unwrap()
            .unwrap()
            .passages
            .remove(0);
        store
            .create_annotation_for_owner(
                crate::NewAnnotation {
                    passage_id: passage.citation.passage_id.clone(),
                    anchor: crate::AnnotationAnchor::Span {
                        span_id: passage.spans[0].span_id.clone(),
                    },
                    kind: crate::AnnotationKind::Note,
                    body: Some("Public note".into()),
                    color: None,
                },
                Some("auth0|alice"),
            )
            .unwrap();
        drop(store);
        let address: SocketAddr = "0.0.0.0:0".parse().unwrap();
        let service = LocalService::bind_on_with_auth(&database, address, None)
            .await
            .unwrap();
        let port = service.origin().rsplit(':').next().unwrap();
        let origin = format!("http://127.0.0.1:{port}");
        let task = tokio::spawn(service.serve(annotations::routes().merge(browser::routes())));
        let client = reqwest::Client::new();
        for path in [
            "/api/v1/health",
            "/api/v1/search?q=watch",
            "/api/v1/search/vocabulary?term=watch",
            &format!("/api/v1/sermons/{sermon_id}"),
            &format!("/api/v1/passages/{}", passage.citation.passage_id),
            "/api/v1/annotations",
        ] {
            assert_eq!(
                client
                    .get(format!("{origin}{path}"))
                    .send()
                    .await
                    .unwrap()
                    .status(),
                StatusCode::OK,
                "{path}"
            );
        }
        let annotations = client
            .get(format!("{origin}/api/v1/annotations"))
            .send()
            .await
            .unwrap()
            .json::<serde_json::Value>()
            .await
            .unwrap();
        assert_eq!(annotations[0]["body"], "Public note");
        let mutation = client
            .post(format!("{origin}/api/v1/annotations"))
            .json(&serde_json::json!({}))
            .send()
            .await
            .unwrap();
        assert_eq!(mutation.status(), StatusCode::UNAUTHORIZED);
        task.abort();
    }

    #[tokio::test]
    async fn rs256_validation_checks_signature_issuer_audience_and_expiration() {
        #[derive(Serialize)]
        struct TestClaims<'a> {
            sub: &'a str,
            iss: &'a str,
            aud: &'a str,
            exp: u64,
        }
        fn signed(issuer: &str, audience: &str, exp: u64) -> String {
            let claims = TestClaims {
                sub: "auth0|tester",
                iss: issuer,
                aud: audience,
                exp,
            };
            let mut header = jsonwebtoken::Header::new(Algorithm::RS256);
            header.kid = Some("fixture-key".into());
            jsonwebtoken::encode(
                &header,
                &claims,
                &jsonwebtoken::EncodingKey::from_rsa_pem(include_bytes!(
                    "../../tests/fixtures/auth-test-private.pem"
                ))
                .unwrap(),
            )
            .unwrap()
        }
        let auth = Auth0Config::from_values(
            Some("tenant.example".into()),
            Some("https://sermons.example/api".into()),
            Some("client-id".into()),
        )
        .unwrap()
        .unwrap();
        let set: JwkSet =
            serde_json::from_str(include_str!("../../tests/fixtures/auth-test-jwks.json")).unwrap();
        *auth.jwks.write().await = Some((Instant::now(), set));
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        assert!(
            auth.validate(&signed(&auth.issuer, &auth.audience, now + 60))
                .await
                .is_ok()
        );
        assert!(
            auth.validate(&signed("https://wrong.example/", &auth.audience, now + 60))
                .await
                .is_err()
        );
        assert!(
            auth.validate(&signed(&auth.issuer, "wrong-audience", now + 60))
                .await
                .is_err()
        );
        assert!(
            auth.validate(&signed(&auth.issuer, &auth.audience, now - 600))
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn keeps_data_reads_public_and_protects_annotation_mutations() {
        let auth = Auth0Config::from_values(
            Some("tenant.example".into()),
            Some("https://sermons.example/api".into()),
            Some("public-client-id".into()),
        )
        .unwrap()
        .unwrap();
        *auth.jwks.write().await = Some((
            Instant::now(),
            serde_json::from_str(include_str!("../../tests/fixtures/auth-test-jwks.json")).unwrap(),
        ));
        let directory = tempfile::tempdir().unwrap();
        let database = directory.path().join("auth.sqlite");
        let mut store = ReadStore::open(&database).unwrap();
        let spans = [0..7];
        let sermon_id = store
            .write_sermon(&crate::SermonInput {
                source_key: "fixture",
                title: "Title",
                date_code: "00-0000",
                passages: &[crate::PassageInput {
                    source_key: "passage",
                    passage_number: 1,
                    text: "Attend.",
                    spans: &spans,
                }],
            })
            .unwrap();
        let passage = store
            .sermon(&sermon_id)
            .unwrap()
            .unwrap()
            .passages
            .remove(0);
        let _legacy = store
            .create_annotation(crate::NewAnnotation {
                passage_id: passage.citation.passage_id.clone(),
                anchor: crate::AnnotationAnchor::Span {
                    span_id: passage.spans[0].span_id.clone(),
                },
                kind: crate::AnnotationKind::Note,
                body: Some("Legacy note".into()),
                color: None,
            })
            .unwrap();
        drop(store);
        let address: SocketAddr = "127.0.0.1:0".parse().unwrap();
        let service = LocalService::bind_on_with_auth(&database, address, Some(auth.clone()))
            .await
            .unwrap();
        let port = service.origin().rsplit(':').next().unwrap();
        let origin = format!("http://127.0.0.1:{port}");
        let server = tokio::spawn(service.serve(annotations::routes().merge(browser::routes())));
        let client = reqwest::Client::new();

        let public_search = client
            .get(format!("{origin}/api/v1/search?q=faith"))
            .send()
            .await
            .unwrap();
        assert_eq!(public_search.status(), StatusCode::OK);
        let health = client
            .get(format!("{origin}/api/v1/health"))
            .send()
            .await
            .unwrap();
        assert_eq!(health.status(), StatusCode::OK);
        let bootstrap = client
            .get(format!("{origin}/auth/config"))
            .send()
            .await
            .unwrap();
        assert_eq!(bootstrap.status(), StatusCode::OK);
        let bootstrap = bootstrap.json::<serde_json::Value>().await.unwrap();
        assert_eq!(bootstrap["domain"], "tenant.example");
        assert_eq!(bootstrap["audience"], "https://sermons.example/api");
        assert_eq!(bootstrap["clientId"], "public-client-id");
        assert_eq!(bootstrap.as_object().unwrap().len(), 3);

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let issue = |subject: &str, issuer: &str, audience: &str, exp: u64| {
            #[derive(Serialize)]
            struct Claims<'a> {
                sub: &'a str,
                iss: &'a str,
                aud: &'a str,
                exp: u64,
            }
            let mut header = jsonwebtoken::Header::new(Algorithm::RS256);
            header.kid = Some("fixture-key".into());
            jsonwebtoken::encode(
                &header,
                &Claims {
                    sub: subject,
                    iss: issuer,
                    aud: audience,
                    exp,
                },
                &jsonwebtoken::EncodingKey::from_rsa_pem(include_bytes!(
                    "../../tests/fixtures/auth-test-private.pem"
                ))
                .unwrap(),
            )
            .unwrap()
        };
        let valid = issue("auth0|tester", &auth.issuer, &auth.audience, now + 60);
        let response = client
            .get(format!("{origin}/api/v1/search?q=faith"))
            .bearer_auth(valid)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        for token in [
            "not-a-jwt".to_owned(),
            issue(
                "auth0|tester",
                "https://wrong.example/",
                &auth.audience,
                now + 60,
            ),
            issue("auth0|tester", &auth.issuer, "wrong-audience", now + 60),
            issue("auth0|tester", &auth.issuer, &auth.audience, now - 600),
        ] {
            let response = client
                .get(format!("{origin}/api/v1/search?q=faith"))
                .bearer_auth(token)
                .send()
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
        }

        let alice = issue("auth0|alice", &auth.issuer, &auth.audience, now + 60);
        let bob = issue("auth0|bob", &auth.issuer, &auth.audience, now + 60);
        let url = format!("{origin}/api/v1/annotations");
        let old_notes = client
            .get(&url)
            .send()
            .await
            .unwrap()
            .json::<serde_json::Value>()
            .await
            .unwrap();
        assert_eq!(old_notes.as_array().unwrap().len(), 1);
        let payload = serde_json::json!({
            "passageId": passage.citation.passage_id,
            "anchor": {"type":"span", "spanId": passage.spans[0].span_id},
            "kind":"note", "body":"Alice note", "color":null
        });
        for request in [
            client.post(&url).json(&payload),
            client.post(&url).bearer_auth("not-a-jwt").json(&payload),
        ] {
            let response = request.send().await.unwrap();
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        }
        let created = client
            .post(&url)
            .bearer_auth(&alice)
            .json(&payload)
            .send()
            .await
            .unwrap();
        assert_eq!(created.status(), StatusCode::CREATED);
        let created = created.json::<serde_json::Value>().await.unwrap();
        let annotation_id = created["annotationId"].as_str().unwrap();
        let unauthorized_update = client
            .patch(format!("{url}/{annotation_id}"))
            .json(&serde_json::json!({"body":"anonymous edit"}))
            .send()
            .await
            .unwrap();
        assert_eq!(unauthorized_update.status(), StatusCode::UNAUTHORIZED);
        let unauthorized_delete = client
            .delete(format!("{url}/{annotation_id}"))
            .send()
            .await
            .unwrap();
        assert_eq!(unauthorized_delete.status(), StatusCode::UNAUTHORIZED);
        let bob_created = client
            .post(&url)
            .bearer_auth(&bob)
            .json(&serde_json::json!({
                "passageId": passage.citation.passage_id,
                "anchor": {"type":"span", "spanId": passage.spans[0].span_id},
                "kind":"note", "body":"Bob note", "color":null
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(bob_created.status(), StatusCode::CREATED);
        let bob_created = bob_created.json::<serde_json::Value>().await.unwrap();
        let public_list = client
            .get(&url)
            .send()
            .await
            .unwrap()
            .json::<serde_json::Value>()
            .await
            .unwrap();
        let other_public_list = client
            .get(&url)
            .bearer_auth("not-a-jwt")
            .send()
            .await
            .unwrap()
            .json::<serde_json::Value>()
            .await
            .unwrap();
        assert_eq!(public_list, other_public_list);
        assert_eq!(public_list.as_array().unwrap().len(), 3);
        assert!(
            public_list
                .as_array()
                .unwrap()
                .iter()
                .any(|item| item["annotationId"] == bob_created["annotationId"])
        );
        let other_update = client
            .patch(format!("{url}/{annotation_id}"))
            .bearer_auth(&bob)
            .json(&serde_json::json!({"body":"stolen"}))
            .send()
            .await
            .unwrap();
        assert_eq!(other_update.status(), StatusCode::NOT_FOUND);
        let other_delete = client
            .delete(format!("{url}/{annotation_id}"))
            .bearer_auth(&bob)
            .send()
            .await
            .unwrap();
        assert_eq!(other_delete.status(), StatusCode::NOT_FOUND);
        let alice_update = client
            .patch(format!("{url}/{annotation_id}"))
            .bearer_auth(&alice)
            .json(&serde_json::json!({"body":"Alice updated"}))
            .send()
            .await
            .unwrap();
        assert_eq!(alice_update.status(), StatusCode::OK);
        let alice_delete = client
            .delete(format!("{url}/{annotation_id}"))
            .bearer_auth(&alice)
            .send()
            .await
            .unwrap();
        assert_eq!(alice_delete.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            client
                .get(&url)
                .send()
                .await
                .unwrap()
                .json::<serde_json::Value>()
                .await
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            2
        );
        let store = ReadStore::open(&database).unwrap();
        assert_eq!(
            store
                .list_annotations(None, crate::AnnotationSort::Created)
                .unwrap()
                .len(),
            2
        );
        server.abort();
    }
}
