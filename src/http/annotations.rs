//! HTTP routes for notes and highlights.

use axum::{
    Json, Router,
    extract::{
        Extension, FromRequest, Path, Query, Request, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::{
        HeaderMap, StatusCode,
        header::{CONTENT_TYPE, ORIGIN},
    },
    routing::{get, patch},
};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Number;

use crate::{
    Annotation, AnnotationAnchor, AnnotationKind, AnnotationPatch, AnnotationSort, NewAnnotation,
};

use super::{ApiError, AuthSubject, ServiceState};

pub fn routes() -> Router<ServiceState> {
    Router::new()
        .route("/api/v1/annotations", get(list).post(create))
        .route(
            "/api/v1/annotations/{annotation_id}",
            patch(update).delete(remove),
        )
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreateRequest {
    passage_id: String,
    anchor: Anchor,
    kind: Kind,
    body: Option<String>,
    color: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Note,
    Highlight,
}

#[derive(Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "lowercase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum Anchor {
    Span {
        span_id: String,
    },
    Range {
        start: Number,
        end: Number,
        quote: String,
    },
}

impl TryFrom<Anchor> for AnnotationAnchor {
    type Error = ApiError;

    fn try_from(anchor: Anchor) -> Result<Self, Self::Error> {
        Ok(match anchor {
            Anchor::Span { span_id } => Self::Span { span_id },
            Anchor::Range { start, end, quote } => Self::Range {
                start: offset(start)?,
                end: offset(end)?,
                quote,
            },
        })
    }
}

fn offset(number: Number) -> Result<u32, ApiError> {
    let number = number.as_str();
    if number.contains(['.', 'e', 'E']) {
        return Err(ApiError::invalid_request("Range offsets must be integers."));
    }
    number.parse::<u32>().map_err(|_| {
        ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_anchor",
            "Range offset is out of bounds.",
        )
    })
}

impl From<AnnotationAnchor> for Anchor {
    fn from(anchor: AnnotationAnchor) -> Self {
        match anchor {
            AnnotationAnchor::Span { span_id } => Self::Span { span_id },
            AnnotationAnchor::Range { start, end, quote } => Self::Range {
                start: start.into(),
                end: end.into(),
                quote,
            },
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AnnotationResponse {
    annotation_id: String,
    passage_id: String,
    anchor: Anchor,
    kind: Kind,
    body: Option<String>,
    color: Option<String>,
    created_at: String,
    updated_at: String,
}

impl From<Annotation> for AnnotationResponse {
    fn from(annotation: Annotation) -> Self {
        Self {
            annotation_id: annotation.annotation_id,
            passage_id: annotation.passage_id,
            anchor: annotation.anchor.into(),
            kind: match annotation.kind {
                AnnotationKind::Note => Kind::Note,
                AnnotationKind::Highlight => Kind::Highlight,
            },
            body: annotation.body,
            color: annotation.color,
            created_at: annotation.created_at,
            updated_at: annotation.updated_at,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListQuery {
    passage_id: Option<String>,
    #[serde(default)]
    sort: Sort,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Sort {
    #[default]
    Created,
    Sermon,
}

async fn create(
    State(state): State<ServiceState>,
    subject: Option<Extension<AuthSubject>>,
    request: Request,
) -> Result<(StatusCode, Json<AnnotationResponse>), ApiError> {
    let request: CreateRequest = write_json(&state, request).await?;
    let input = NewAnnotation {
        passage_id: request.passage_id,
        anchor: request.anchor.try_into()?,
        kind: match request.kind {
            Kind::Note => AnnotationKind::Note,
            Kind::Highlight => AnnotationKind::Highlight,
        },
        body: request.body,
        color: request.color,
    };
    let annotation = state
        .with_store(move |store| {
            store.create_annotation_for_owner(
                input,
                subject.as_ref().map(|Extension(user)| user.0.as_str()),
            )
        })
        .await?;
    Ok((StatusCode::CREATED, Json(annotation.into())))
}

async fn list(
    State(state): State<ServiceState>,
    subject: Option<Extension<AuthSubject>>,
    query: Result<Query<ListQuery>, QueryRejection>,
) -> Result<Json<Vec<AnnotationResponse>>, ApiError> {
    let Query(query) =
        query.map_err(|_| ApiError::invalid_request("Invalid annotation query parameters."))?;
    let sort = match query.sort {
        Sort::Created => AnnotationSort::Created,
        Sort::Sermon => AnnotationSort::Sermon,
    };
    let annotations = state
        .with_store(move |store| {
            store.list_annotations_for_owner(
                query.passage_id.as_deref(),
                sort,
                subject.as_ref().map(|Extension(user)| user.0.as_str()),
            )
        })
        .await?;
    Ok(Json(annotations.into_iter().map(Into::into).collect()))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PatchRequest {
    #[serde(default, deserialize_with = "present")]
    anchor: Option<Anchor>,
    #[serde(default, deserialize_with = "present")]
    body: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    color: Option<Option<String>>,
}

// Serde uses the field default when omitted and calls this only for a supplied field.
fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

async fn update(
    State(state): State<ServiceState>,
    subject: Option<Extension<AuthSubject>>,
    id: Result<Path<String>, PathRejection>,
    request: Request,
) -> Result<Json<AnnotationResponse>, ApiError> {
    let request: PatchRequest = write_json(&state, request).await?;
    let id = annotation_id(id)?;
    let patch = AnnotationPatch {
        anchor: request.anchor.map(TryInto::try_into).transpose()?,
        body: request.body,
        color: request.color,
    };
    let annotation = state
        .with_store(move |store| {
            store.update_annotation_for_owner(
                &id,
                patch,
                subject.as_ref().map(|Extension(user)| user.0.as_str()),
            )
        })
        .await?;
    Ok(Json(annotation.into()))
}

async fn remove(
    State(state): State<ServiceState>,
    subject: Option<Extension<AuthSubject>>,
    id: Result<Path<String>, PathRejection>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    check_origin(&state, &headers)?;
    let id = annotation_id(id)?;
    state
        .with_store(move |store| {
            store.delete_annotation_for_owner(
                &id,
                subject.as_ref().map(|Extension(user)| user.0.as_str()),
            )
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

fn annotation_id(id: Result<Path<String>, PathRejection>) -> Result<String, ApiError> {
    id.map(|Path(id)| id)
        .map_err(|_| ApiError::invalid_request("Invalid annotation ID."))
}

fn check_origin(state: &ServiceState, headers: &HeaderMap) -> Result<(), ApiError> {
    let mut origins = headers.get_all(ORIGIN).iter();
    if origins
        .next()
        .is_some_and(|origin| origin != state.origin() || origins.next().is_some())
    {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "forbidden_origin",
            "Annotation writes require the local service origin.",
        ));
    }
    Ok(())
}

async fn write_json<T>(state: &ServiceState, request: Request) -> Result<T, ApiError>
where
    T: serde::de::DeserializeOwned,
{
    check_origin(state, request.headers())?;
    let json_media_type = request
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|header| header.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("application/json"));
    if !json_media_type {
        return Err(ApiError::invalid_request(
            "Annotation writes require Content-Type: application/json.",
        ));
    }
    let Json(payload) = Json::<T>::from_request(request, state)
        .await
        .map_err(|_| ApiError::invalid_request("Invalid annotation JSON."))?;
    Ok(payload)
}
