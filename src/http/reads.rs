use axum::{
    Json, Router,
    extract::{
        FromRequest, Path, Query, Request, State,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Deserializer, Serialize};

use crate::{Citation, Passage, Sermon, Span, query::SearchMode};

use super::{ApiError, ServiceState};

pub(super) fn routes() -> Router<ServiceState> {
    Router::new()
        .route("/api/v1/health", get(health))
        .route("/api/v1/search", get(search).fallback(query_search))
        .route("/api/v1/search/vocabulary", get(vocabulary))
        .route("/api/v1/sermons/{sermon_id}", get(sermon))
        .route("/api/v1/passages/{passage_id}", get(passage))
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

async fn health(State(state): State<ServiceState>) -> Result<Json<Health>, ApiError> {
    state.with_store(|store| store.check_ready()).await?;
    Ok(Json(Health { status: "ok" }))
}

#[derive(Deserialize)]
struct SearchQuery {
    q: String,
    #[serde(default, deserialize_with = "present_value")]
    limit: Option<u32>,
    #[serde(default, deserialize_with = "present_value")]
    offset: Option<i64>,
    #[serde(default, deserialize_with = "present_value")]
    mode: Option<String>,
    #[serde(rename = "includeText", default, deserialize_with = "present_value")]
    include_text: Option<bool>,
}

fn present_value<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

#[derive(Deserialize)]
struct SearchBody {
    #[serde(flatten)]
    criteria: SearchQuery,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SearchResponse {
    items: Vec<SearchItem>,
    limit: u32,
    offset: i64,
    next_offset: Option<i64>,
}

#[derive(Deserialize)]
struct VocabularyQuery {
    term: String,
    #[serde(default, deserialize_with = "present_value")]
    limit: Option<u32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VocabularyResponse {
    term: String,
    passage_count: u32,
    suggestions: Vec<VocabularySuggestionResponse>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VocabularySuggestionResponse {
    term: String,
    passage_count: u32,
    distance: u8,
}

async fn vocabulary(
    State(state): State<ServiceState>,
    query: Result<Query<VocabularyQuery>, QueryRejection>,
) -> Result<Json<VocabularyResponse>, ApiError> {
    let Query(VocabularyQuery { term, limit }) =
        query.map_err(|_| ApiError::invalid_request("Invalid vocabulary query parameters."))?;
    let result = state
        .with_store(move |store| store.lookup_vocabulary(&term, limit.unwrap_or(10)))
        .await?;
    Ok(Json(VocabularyResponse {
        term: result.term,
        passage_count: result.passage_count,
        suggestions: result
            .suggestions
            .into_iter()
            .map(|item| VocabularySuggestionResponse {
                term: item.term,
                passage_count: item.passage_count,
                distance: item.distance,
            })
            .collect(),
    }))
}

#[derive(Serialize)]
struct SearchItem {
    snippet: String,
    citation: CitationResponse,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CitationResponse {
    sermon_id: String,
    passage_id: String,
    title: String,
    date_code: String,
    passage_number: u32,
}

impl From<Citation> for CitationResponse {
    fn from(citation: Citation) -> Self {
        let Citation {
            sermon_id,
            passage_id,
            title,
            date_code,
            passage_number,
        } = citation;
        Self {
            sermon_id,
            passage_id,
            title,
            date_code,
            passage_number,
        }
    }
}

async fn search(
    State(state): State<ServiceState>,
    query: Result<Query<SearchQuery>, QueryRejection>,
) -> Result<Json<SearchResponse>, ApiError> {
    let Query(criteria) =
        query.map_err(|_| ApiError::invalid_request("Invalid search query parameters."))?;
    run_search(state, criteria).await
}

async fn query_search(State(state): State<ServiceState>, request: Request) -> Response {
    if request.method().as_str() != "QUERY" {
        return (
            [(header::ALLOW, "GET, HEAD, QUERY")],
            ApiError::method_not_allowed(),
        )
            .into_response();
    }

    match Json::<SearchBody>::from_request(request, &state).await {
        Ok(Json(body)) => run_search(state, body.criteria).await.into_response(),
        Err(JsonRejection::MissingJsonContentType(_)) => (
            [("accept-query", "application/json")],
            ApiError::new(
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "unsupported_media_type",
                "Search requires Content-Type: application/json.",
            ),
        )
            .into_response(),
        Err(_) => ApiError::invalid_request("Invalid search JSON body.").into_response(),
    }
}

async fn run_search(
    state: ServiceState,
    SearchQuery {
        q,
        limit,
        offset,
        mode,
        include_text,
    }: SearchQuery,
) -> Result<Json<SearchResponse>, ApiError> {
    let mode = match mode.as_deref().unwrap_or("plain") {
        "plain" => SearchMode::Plain,
        "boolean" => SearchMode::Boolean,
        _ => return Err(ApiError::invalid_request("Invalid search mode.")),
    };
    let page = state
        .with_store(move |store| {
            store.search_with_options(
                &q,
                mode,
                limit.unwrap_or(20),
                offset.unwrap_or(0),
                include_text.unwrap_or(false),
            )
        })
        .await?;
    Ok(Json(SearchResponse {
        items: page
            .items
            .into_iter()
            .map(|item| SearchItem {
                snippet: item.snippet,
                citation: item.citation.into(),
                text: item.text,
            })
            .collect(),
        limit: page.limit,
        offset: page.offset,
        next_offset: page.next_offset,
    }))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SermonResponse {
    sermon_id: String,
    title: String,
    date_code: String,
    passages: Vec<PassageResponse>,
}

impl From<Sermon> for SermonResponse {
    fn from(sermon: Sermon) -> Self {
        Self {
            sermon_id: sermon.sermon_id,
            title: sermon.title,
            date_code: sermon.date_code,
            passages: sermon.passages.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Serialize)]
struct PassageResponse {
    text: String,
    citation: CitationResponse,
    spans: Vec<SpanResponse>,
}

impl From<Passage> for PassageResponse {
    fn from(passage: Passage) -> Self {
        Self {
            text: passage.text,
            citation: passage.citation.into(),
            spans: passage.spans.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SpanResponse {
    span_id: String,
    start: u32,
    end: u32,
}

impl From<Span> for SpanResponse {
    fn from(span: Span) -> Self {
        let Span {
            span_id,
            start,
            end,
        } = span;
        Self {
            span_id,
            start,
            end,
        }
    }
}

async fn sermon(
    State(state): State<ServiceState>,
    id: Result<Path<String>, PathRejection>,
) -> Result<Json<SermonResponse>, ApiError> {
    let Path(id) = id.map_err(|_| ApiError::invalid_request("Invalid sermon ID."))?;
    let sermon = state
        .with_store(move |store| store.sermon(&id))
        .await?
        .ok_or_else(|| ApiError::not_found("Sermon not found."))?;
    Ok(Json(sermon.into()))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DirectPassageResponse {
    #[serde(flatten)]
    passage: PassageResponse,
    current_passage_id: Option<String>,
}

async fn passage(
    State(state): State<ServiceState>,
    id: Result<Path<String>, PathRejection>,
) -> Result<Json<DirectPassageResponse>, ApiError> {
    let Path(id) = id.map_err(|_| ApiError::invalid_request("Invalid passage ID."))?;
    let (passage, current_passage_id) = state
        .with_store(move |store| store.passage_with_current(&id))
        .await?
        .ok_or_else(|| ApiError::not_found("Passage not found."))?;
    Ok(Json(DirectPassageResponse {
        passage: passage.into(),
        current_passage_id,
    }))
}
