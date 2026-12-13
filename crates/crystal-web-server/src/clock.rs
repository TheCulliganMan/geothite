//! Shared clock endpoint for the hosted and offline browser players.

use std::time::{SystemTime, UNIX_EPOCH};

use axum::Json;
use axum::http::StatusCode;
use axum::http::header::CACHE_CONTROL;
use axum::response::{IntoResponse, Response};

/// Returns the host clock in UTC milliseconds, or 503 for a pre-epoch clock.
pub async fn server_clock() -> Response {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(now) => (
            [(CACHE_CONTROL, "no-store")],
            Json(serde_json::json!({ "unixMillis": now.as_millis() as u64, "timeZone": "UTC" })),
        )
            .into_response(),
        Err(_) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}
