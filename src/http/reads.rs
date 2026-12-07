use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    routing::get,
};
use serde::{Deserialize, Serialize};

use crate::{Citation, Passage, Sermon, Span};

use super::{ApiError, ServiceState};

pub(super) fn routes() -> Router<ServiceState> {
    Router::new()
        .route("/api/v1/health", get(health))
        .route("/api/v1/search", get(search))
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
    limit: Option<u32>,
    offset: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SearchResponse {
    items: Vec<SearchItem>,
    limit: u32,
    offset: i64,
    next_offset: Option<i64>,
}

#[derive(Serialize)]
struct SearchItem {
    snippet: String,
    citation: CitationResponse,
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
    let Query(SearchQuery { q, limit, offset }) =
        query.map_err(|_| ApiError::invalid_request("Invalid search query parameters."))?;
    let page = state
        .with_store(move |store| store.search(&q, limit.unwrap_or(20), offset.unwrap_or(0)))
        .await?;
    Ok(Json(SearchResponse {
        items: page
            .items
            .into_iter()
            .map(|item| SearchItem {
                snippet: item.snippet,
                citation: item.citation.into(),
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
