mod config;
mod error;
mod domain {
    pub mod ubl;
    pub mod agent;
    pub mod io;
    pub mod terminal;
    pub mod context;
    pub mod llm_router;
    pub mod narrator;
    pub mod affordance;
    pub mod handover;
}
mod api {
    pub mod handlers;
    pub mod websocket;
}

use axum::Router;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::Settings;
use crate::domain::agent::RicardoBrain;
use crate::domain::ubl::LedgerService;
use crate::api::handlers::create_router;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    // 1. Load Config & Logs
    dotenv::dotenv().ok();
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "ricardo_engine=debug,tower_http=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let settings = Settings::new().expect("Failed to load config");

    // 2. Database Connection
    let pool = PgPoolOptions::new()
        .max_connections(settings.database.max_connections)
        .connect(&settings.database.url)
        .await
        .expect("Failed to connect to Postgres");

    // 3. Initialize Services
    let ledger = Arc::new(LedgerService::new(pool, &settings.ricardo.private_key_hex)?);
    
    let sandbox = Arc::new(
        crate::domain::io::Sandbox::new(settings.ricardo.workspace_root.clone())
            .with_config(settings.ricardo.clone())
    );
    
    let brain = Arc::new(RicardoBrain::new(
        ledger.clone(),
        sandbox.clone(),
        settings.anthropic.clone(),
        settings.ollama.clone(),
        settings.ricardo.agent_id.clone(),
        settings.openai.context_limit,
    )?);

    // 4. WebSocket broadcast channel para eventos em tempo real
    let (tx, _rx) = broadcast::channel::<serde_json::Value>(100);

    // 5. Build Router
    let app = create_router(brain, ledger.clone(), sandbox, tx.clone());

    // 6. Start Server
    let addr = format!("{}:{}", settings.server.host, settings.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    
    tracing::info!("🚀 Ricardo Engine ouvindo em {}", addr);
    axum::serve(listener, app).await?;

    Ok(())
}

