use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::get,
    Router,
};
use std::sync::{Arc, Mutex};
use tower_http::cors::CorsLayer;

use crate::metrics::Snapshot;

#[derive(Clone)]
pub struct AppState {
    pub latest_snapshot: Arc<Mutex<Option<Snapshot>>>,
}

pub async fn get_metrics(State(state): State<AppState>) -> Result<Json<Snapshot>, StatusCode> {
    let snapshot = state.latest_snapshot.lock().unwrap();
    match snapshot.as_ref() {
        Some(snap) => Ok(Json(snap.clone())),
        None => Err(StatusCode::SERVICE_UNAVAILABLE),
    }
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/api/metrics", get(get_metrics))
        .layer(CorsLayer::permissive())
        .with_state(state)
}
