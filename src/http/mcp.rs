//! Stateless MCP endpoint for ChatGPT and other remote clients.

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{query::SearchMode, reading::Citation};

use super::{ApiError, ServiceState};

const PROTOCOL_VERSION: &str = "2025-06-18";

pub fn routes() -> Router<ServiceState> {
    Router::new().route("/mcp", post(handle))
}

#[derive(Deserialize)]
struct RpcRequest {
    #[serde(default)]
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

#[derive(Serialize)]
struct RpcResponse {
    jsonrpc: &'static str,
    id: Value,
    result: Value,
}

async fn handle(
    State(state): State<ServiceState>,
    request: Result<Json<RpcRequest>, axum::extract::rejection::JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(request) =
        request.map_err(|_| ApiError::invalid_request("Invalid MCP JSON-RPC request."))?;
    let Some(id) = request.id else {
        return Ok(StatusCode::ACCEPTED.into_response());
    };
    let result = match request.method.as_str() {
        "initialize" => initialize(request.params),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": tools()})),
        "tools/call" => call_tool(&state, request.params).await,
        _ => Err((-32601, "Method not found.".to_owned())),
    };
    let response = match result {
        Ok(result) => json!(RpcResponse {
            jsonrpc: "2.0",
            id,
            result
        }),
        Err((code, message)) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": {"code": code, "message": message}
        }),
    };
    Ok((StatusCode::OK, Json(response)).into_response())
}

fn initialize(params: Value) -> Result<Value, (i32, String)> {
    let requested = params
        .get("protocolVersion")
        .and_then(Value::as_str)
        .ok_or((-32602, "Missing MCP protocolVersion.".to_owned()))?;
    let protocol_version = match requested {
        "2024-11-05" | "2025-03-26" | "2025-06-18" | "2025-11-25" => requested,
        _ => PROTOCOL_VERSION,
    };
    Ok(json!({
        "protocolVersion": protocol_version,
        "capabilities": {"tools": {"listChanged": false}},
        "serverInfo": {"name": "message-search", "version": env!("CARGO_PKG_VERSION")}
    }))
}

fn tools() -> Value {
    json!([
        {
            "name": "search_passages",
            "description": "Search sermon passages. Use mode=boolean for explicit AND, OR, NOT, parentheses, and quoted phrases. Results include citation IDs; call get_passage before quoting.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": {"type": "string", "description": "Words, phrase, or Boolean expression to search."},
                    "mode": {"type": "string", "enum": ["plain", "boolean"], "default": "plain"},
                    "limit": {"type": "integer", "minimum": 1, "maximum": 100, "default": 20},
                    "offset": {"type": "integer", "minimum": 0, "default": 0},
                    "includeText": {"type": "boolean", "default": false}
                },
                "required": ["query"],
                "additionalProperties": false
            }
        },
        {
            "name": "get_passage",
            "description": "Retrieve exact canonical passage text, citation metadata, and span IDs by passage ID. This includes historical passage versions.",
            "inputSchema": {"type": "object", "properties": {"passageId": {"type": "string"}}, "required": ["passageId"], "additionalProperties": false}
        },
        {
            "name": "get_sermon",
            "description": "Retrieve a sermon and its current passages in reading order by sermon ID.",
            "inputSchema": {"type": "object", "properties": {"sermonId": {"type": "string"}}, "required": ["sermonId"], "additionalProperties": false}
        },
        {
            "name": "lookup_vocabulary",
            "description": "Find likely spelling alternatives for one word in the indexed sermon vocabulary.",
            "inputSchema": {"type": "object", "properties": {"term": {"type": "string"}, "limit": {"type": "integer", "minimum": 1, "maximum": 20, "default": 10}}, "required": ["term"], "additionalProperties": false}
        }
    ])
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ToolCall {
    name: String,
    #[serde(default)]
    arguments: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SearchArgs {
    query: String,
    #[serde(default)]
    mode: SearchModeArg,
    #[serde(default = "default_limit")]
    limit: u32,
    #[serde(default)]
    offset: i64,
    #[serde(default, rename = "includeText")]
    include_text: bool,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum SearchModeArg {
    #[default]
    Plain,
    Boolean,
}

fn default_limit() -> u32 {
    20
}

async fn call_tool(state: &ServiceState, params: Value) -> Result<Value, (i32, String)> {
    let call: ToolCall = serde_json::from_value(params)
        .map_err(|_| (-32602, "Invalid tool call parameters.".to_owned()))?;
    let value = match call.name.as_str() {
        "search_passages" => {
            let args: SearchArgs = serde_json::from_value(call.arguments)
                .map_err(|_| (-32602, "Invalid search_passages arguments.".to_owned()))?;
            let mode = match args.mode {
                SearchModeArg::Plain => SearchMode::Plain,
                SearchModeArg::Boolean => SearchMode::Boolean,
            };
            state
                .with_store(move |store| {
                    let page = store.search_with_options(
                        &args.query,
                        mode,
                        args.limit,
                        args.offset,
                        args.include_text,
                    )?;
                    Ok(json!({
                        "items": page.items.into_iter().map(|hit| json!({
                            "snippet": hit.snippet,
                            "text": hit.text,
                            "citation": citation(hit.citation)
                        })).collect::<Vec<_>>(),
                        "limit": page.limit,
                        "offset": page.offset,
                        "nextOffset": page.next_offset
                    }))
                })
                .await
                .map_err(|error| (-32000, format!("{error:?}")))?
        }
        "get_passage" => {
            let args: PassageIdArg = serde_json::from_value(call.arguments)
                .map_err(|_| (-32602, "Invalid get_passage arguments.".to_owned()))?;
            state.with_store(move |store| {
                let (passage, current_id) = store.passage_with_current(&args.passage_id)?.ok_or(crate::StoreError::NotFound("passage not found"))?;
                Ok(json!({
                    "text": passage.text,
                    "citation": citation(passage.citation),
                    "spans": passage.spans.into_iter().map(|span| json!({"spanId": span.span_id, "start": span.start, "end": span.end})).collect::<Vec<_>>(),
                    "currentPassageId": current_id
                }))
            }).await.map_err(|error| (-32000, format!("{error:?}")))?
        }
        "get_sermon" => {
            let args: SermonIdArg = serde_json::from_value(call.arguments)
                .map_err(|_| (-32602, "Invalid get_sermon arguments.".to_owned()))?;
            state.with_store(move |store| {
                let sermon = store.sermon(&args.sermon_id)?.ok_or(crate::StoreError::NotFound("sermon not found"))?;
                Ok(json!({
                    "sermonId": sermon.sermon_id,
                    "title": sermon.title,
                    "dateCode": sermon.date_code,
                    "passages": sermon.passages.into_iter().map(|passage| json!({"text": passage.text, "citation": citation(passage.citation), "spans": passage.spans.into_iter().map(|span| json!({"spanId": span.span_id, "start": span.start, "end": span.end})).collect::<Vec<_>>()})).collect::<Vec<_>>()
                }))
            }).await.map_err(|error| (-32000, format!("{error:?}")))?
        }
        "lookup_vocabulary" => {
            let args: VocabularyArgs = serde_json::from_value(call.arguments)
                .map_err(|_| (-32602, "Invalid lookup_vocabulary arguments.".to_owned()))?;
            state.with_store(move |store| {
                let result = store.lookup_vocabulary(&args.term, args.limit)?;
                Ok(json!({
                    "term": result.term,
                    "passageCount": result.passage_count,
                    "suggestions": result.suggestions.into_iter().map(|suggestion| json!({"term": suggestion.term, "passageCount": suggestion.passage_count, "distance": suggestion.distance})).collect::<Vec<_>>()
                }))
            }).await.map_err(|error| (-32000, format!("{error:?}")))?
        }
        _ => return Err((-32602, "Unknown tool.".to_owned())),
    };
    let text = serde_json::to_string(&value)
        .map_err(|_| (-32603, "Could not encode tool result.".to_owned()))?;
    Ok(
        json!({"content": [{"type": "text", "text": text}], "structuredContent": value, "isError": false}),
    )
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PassageIdArg {
    passage_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SermonIdArg {
    sermon_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VocabularyArgs {
    term: String,
    #[serde(default = "default_vocabulary_limit")]
    limit: u32,
}

fn default_vocabulary_limit() -> u32 {
    10
}

fn citation(citation: Citation) -> Value {
    json!({
        "sermonId": citation.sermon_id,
        "passageId": citation.passage_id,
        "title": citation.title,
        "dateCode": citation.date_code,
        "passageNumber": citation.passage_number
    })
}
