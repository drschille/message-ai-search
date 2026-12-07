//! Same-origin assets for the local browser reader.

use axum::{Router, http::header, routing::get};

use super::ServiceState;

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
}
