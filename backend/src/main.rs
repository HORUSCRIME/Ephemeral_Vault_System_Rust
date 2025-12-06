mod api;
mod models;
mod security;
mod services;
mod monitoring;

use axum::{
    routing::{delete, get, post},
    Router,
};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::services::{
    session_manager::SessionManager,
    vault_monitor::VaultMonitor,
    delegation_manager::DelegationManager,
    auto_deposit_calculator::AutoDepositCalculator,
    transaction_signer::TransactionSigner,
};
use crate::security::encryption::EncryptionService;
use crate::monitoring::analytics::AnalyticsService;

pub struct AppState {
    pub db: sqlx::PgPool,
    pub session_manager: Arc<SessionManager>,
    pub vault_monitor: Arc<VaultMonitor>,
    pub delegation_manager: Arc<DelegationManager>,
    pub auto_deposit_calculator: Arc<AutoDepositCalculator>,
    pub transaction_signer: Arc<TransactionSigner>,
    pub encryption_service: Arc<EncryptionService>,
    pub analytics_service: Arc<AnalyticsService>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "ephemeral_vault_backend=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost/ephemeral_vault".to_string());
    
    let db = PgPoolOptions::new()
        .max_connections(100)
        .connect(&database_url)
        .await?;

    sqlx::migrate!("../database/migrations").run(&db).await?;

    let encryption_service = Arc::new(EncryptionService::new()?);
    let analytics_service = Arc::new(AnalyticsService::new(db.clone()));
    let session_manager = Arc::new(SessionManager::new(db.clone(), encryption_service.clone()));
    let vault_monitor = Arc::new(VaultMonitor::new(db.clone(), analytics_service.clone()));
    let delegation_manager = Arc::new(DelegationManager::new(db.clone()));
    let auto_deposit_calculator = Arc::new(AutoDepositCalculator::new());
    let transaction_signer = Arc::new(TransactionSigner::new());

    let state = Arc::new(AppState {
        db: db.clone(),
        session_manager: session_manager.clone(),
        vault_monitor: vault_monitor.clone(),
        delegation_manager,
        auto_deposit_calculator,
        transaction_signer,
        encryption_service,
        analytics_service,
    });

    tokio::spawn(async move {
        vault_monitor.start_monitoring().await;
    });

    tokio::spawn(async move {
        session_manager.start_cleanup_task().await;
    });

    let app = Router::new()
        .route("/session/create", post(api::session::create_session))
        .route("/session/approve", post(api::session::approve_delegation))
        .route("/session/status", get(api::session::get_session_status))
        .route("/session/deposit", post(api::session::trigger_deposit))
        .route("/session/revoke", delete(api::session::revoke_session))
        .route("/session/refresh", post(api::session::refresh_session))
        .route("/session/limit", post(api::session::update_spending_limit))
        .route("/vault/hierarchy", post(api::vault::create_hierarchical_vault))
        .route("/vault/analytics", get(api::vault::get_vault_analytics))
        .route("/health", get(api::health::health_check))
        .route("/ws", get(api::websocket::websocket_handler))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    tracing::info!("Server listening on {}", listener.local_addr()?);
    
    axum::serve(listener, app).await?;

    Ok(())
}
