use axum::{
    extract::{Extension, Json, Path},
    routing::{get, post},
    Router,
};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;
use tokio::sync::broadcast;
use uuid::Uuid;

use crate::domain::agent::RicardoBrain;
use crate::domain::ubl::LedgerService;
use crate::domain::io::Sandbox;
use crate::error::AppError;
use crate::api::websocket::handle_websocket;

#[derive(Deserialize)]
pub struct ChatRequest {
    pub project_id: String,
    pub user_id: String,
    pub message: String,
}

#[derive(Deserialize)]
pub struct ProjectRequest {
    pub project_id: String,
}

pub fn create_router(
    brain: Arc<RicardoBrain>,
    ledger: Arc<LedgerService>,
    sandbox: Arc<Sandbox>,
    ws_tx: broadcast::Sender<serde_json::Value>,
) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/api/chat", post(handle_chat))
        .route("/api/projects/:project_id/events", get(get_events))
        .route("/api/projects/:project_id/handover", post(generate_handover))
        .route("/ws", get(handle_websocket))
        .layer(Extension(brain))
        .layer(Extension(ledger))
        .layer(Extension(sandbox))
        .layer(Extension(ws_tx))
}

async fn health_check() -> &'static str {
    "Ricardo System: ONLINE"
}

async fn handle_chat(
    Extension(brain): Extension<Arc<RicardoBrain>>,
    Extension(ws_tx): Extension<broadcast::Sender<serde_json::Value>>,
    Json(payload): Json<ChatRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let uid = Uuid::parse_str(&payload.user_id)
        .map_err(|_| AppError::Validation("Invalid UUID".into()))?;

    let response = brain
        .process_interaction(&payload.project_id, payload.message.clone(), uid)
        .await?;

    // Broadcast para WebSocket
    let _ = ws_tx.send(json!({
        "type": "chat_response",
        "project_id": payload.project_id,
        "user_id": payload.user_id,
        "message": payload.message,
        "response": response.clone(),
    }));

    Ok(Json(json!({
        "status": "success",
        "reply": response
    })))
}

async fn get_events(
    Extension(ledger): Extension<Arc<LedgerService>>,
    Path(project_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let events = ledger.fetch_context(&project_id, 100).await?;
    
    let events_json: Vec<serde_json::Value> = events
        .into_iter()
        .map(|e| json!({
            "sequence_id": e.sequence_id,
            "project_id": e.project_id,
            "actor_id": e.actor_id,
            "role": format!("{:?}", e.role),
            "event_type": format!("{:?}", e.event_type),
            "payload": e.payload,
            "created_at": e.created_at.to_rfc3339(),
        }))
        .collect();

    Ok(Json(json!({
        "status": "success",
        "events": events_json
    })))
}

async fn generate_handover(
    Extension(brain): Extension<Arc<RicardoBrain>>,
    Path(project_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let summary = brain.generate_handover(&project_id).await?;
    
    Ok(Json(json!({
        "status": "success",
        "handover": summary
    })))
}

