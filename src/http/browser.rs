//! Same-origin assets for the local browser reader.

use axum::{Router, http::header, routing::get};

use super::ServiceState;

const SKILL_ZIP: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/message-search.zip"));

pub fn routes() -> Router<ServiceState> {
    Router::new()
        .route(
            "/",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
                    include_str!("../../browser/index.html"),
                )
            }),
        )
        .route(
            "/reader.css",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
                    include_str!("../../browser/reader.css"),
                )
            }),
        )
        .route(
            "/reader.js",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
                    include_str!("../../browser/reader.js"),
                )
            }),
        )
        .route(
            "/downloads/message-search.zip",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "application/zip"),
                        (
                            header::CONTENT_DISPOSITION,
                            "attachment; filename=message-search.zip",
                        ),
                    ],
                    SKILL_ZIP,
                )
            }),
        )
}
