use axum::Json;
use serde_json::{Value, json};

use crate::server;

pub async fn health() -> server::Result<Json<Value>> {
    Ok(Json(json!({
        "status": "ok",
        "version": std::env!("CARGO_PKG_VERSION"),
    })))
}
