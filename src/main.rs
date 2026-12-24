use axum::{
    body::Bytes,
    http::StatusCode,
    response::{Html, IntoResponse, Json},
    routing::get,
    Router,
};
use serde_json::{json, Value};
use std::path::PathBuf;

const INDEX: &str = include_str!("index.html");
const MAX_BYTES: usize = 10 * 1024 * 1024;

fn state_path() -> PathBuf {
    let dir = std::env::var("DATA_DIR").unwrap_or_else(|_| "data".to_string());
    PathBuf::from(dir).join("state.json")
}

async fn index() -> Html<&'static str> {
    Html(INDEX)
}

async fn health() -> Json<Value> {
    Json(json!({"status": "ok", "service": "water-law-prompt"}))
}

async fn get_state() -> impl IntoResponse {
    match tokio::fs::read(state_path()).await {
        Ok(bytes) => (StatusCode::OK, [("content-type", "application/json")], bytes).into_response(),
        Err(_) => (StatusCode::NOT_FOUND, Json(json!({"error": "no state"}))).into_response(),
    }
}

async fn put_state(body: Bytes) -> impl IntoResponse {
    if body.len() > MAX_BYTES {
        return (StatusCode::PAYLOAD_TOO_LARGE, Json(json!({"error": "too large"}))).into_response();
    }
    let value: Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(_) => return (StatusCode::BAD_REQUEST, Json(json!({"error": "invalid json"}))).into_response(),
    };
    // 基本結構驗證：須含 fields 物件，避免寫入任意資料
    let valid = value.get("fields").map(|v| v.is_object()).unwrap_or(false);
    if !valid {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "missing fields"}))).into_response();
    }
    let path = state_path();
    if let Some(parent) = path.parent() {
        let _ = tokio::fs::create_dir_all(parent).await;
    }
    let tmp = path.with_extension("json.tmp");
    if tokio::fs::write(&tmp, &body).await.is_err() || tokio::fs::rename(&tmp, &path).await.is_err() {
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "write failed"}))).into_response();
    }
    (StatusCode::OK, Json(json!({"status": "saved", "bytes": body.len()}))).into_response()
}

async fn delete_state() -> impl IntoResponse {
    let _ = tokio::fs::remove_file(state_path()).await;
    (StatusCode::OK, Json(json!({"status": "cleared"})))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(index))
        .route("/api/health", get(health))
        .route("/api/state", get(get_state).put(put_state).delete(delete_state));
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8897".to_string());
    let listener = tokio::net::TcpListener::bind(&addr).await.expect("bind failed");
    println!("water-law-prompt listening on http://{addr}");
    axum::serve(listener, app).await.expect("server failed");
}
