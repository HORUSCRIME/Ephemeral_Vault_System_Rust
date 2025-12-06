use crate::models::*;
use crate::AppState;
use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use serde::Deserialize;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct SessionQuery {
    session_id: Uuid,
}

pub async fn create_session(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateSessionRequest>,
) -> Result<Json<CreateSessionResponse>, (StatusCode, String)> {
    let response = state
        .session_manager
        .create_session(request)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(response))
}

pub async fn approve_delegation(
    State(state): State<Arc<AppState>>,
    Json(request): Json<ApproveDelegationRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let session = state
        .session_manager
        .get_session(request.session_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "Session not found".to_string()))?;

    state
        .delegation_manager
        .create_delegation(&session.vault_address, &session.ephemeral_wallet)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(serde_json::json!({
        "success": true,
        "message": "Delegation approved"
    })))
}

pub async fn get_session_status(
    State(state): State<Arc<AppState>>,
    Query(query): Query<SessionQuery>,
) -> Result<Json<SessionStatusResponse>, (StatusCode, String)> {
    let session = state
        .session_manager
        .get_session(query.session_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "Session not found".to_string()))?;

    let vault_balance = state
        .vault_monitor
        .get_vault_balance(&session.vault_address)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let limit = sqlx::query_scalar!(
        r#"
        SELECT limit_amount
        FROM spending_limits
        WHERE vault_address = $1
        "#,
        session.vault_address
    )
    .fetch_one(&state.db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let used = sqlx::query_scalar!(
        r#"
        SELECT used_amount
        FROM spending_limits
        WHERE vault_address = $1
        "#,
        session.vault_address
    )
    .fetch_one(&state.db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let time_remaining = (session.session_expiry - Utc::now()).num_seconds();

    Ok(Json(SessionStatusResponse {
        session,
        vault_balance,
        spending_limit: limit as u64,
        used_amount: used as u64,
        time_remaining,
    }))
}

pub async fn trigger_deposit(
    State(state): State<Arc<AppState>>,
    Json(request): Json<DepositRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let session = state
        .session_manager
        .get_session(request.session_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "Session not found".to_string()))?;

    let amount = request.amount.unwrap_or_else(|| {
        state.auto_deposit_calculator.calculate_deposit_amount(10)
    });

    state
        .vault_monitor
        .record_transaction(&session.vault_address, "deposit", amount as i64, "pending")
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(serde_json::json!({
        "success": true,
        "amount": amount,
        "vault_address": session.vault_address
    })))
}

pub async fn revoke_session(
    State(state): State<Arc<AppState>>,
    Query(query): Query<SessionQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let session = state
        .session_manager
        .get_session(query.session_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "Session not found".to_string()))?;

    state
        .session_manager
        .deactivate_session(query.session_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    state
        .delegation_manager
        .revoke_delegation(&session.vault_address)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(serde_json::json!({
        "success": true,
        "message": "Session revoked"
    })))
}

pub async fn refresh_session(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let session_id: Uuid = payload["session_id"]
        .as_str()
        .and_then(|s| s.parse().ok())
        .ok_or((StatusCode::BAD_REQUEST, "Invalid session_id".to_string()))?;

    let extension: i64 = payload["extension_seconds"]
        .as_i64()
        .unwrap_or(3600);

    let new_expiry = state
        .session_manager
        .refresh_session(session_id, extension)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(serde_json::json!({
        "success": true,
        "new_expiry": new_expiry
    })))
}

pub async fn update_spending_limit(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let vault_address = payload["vault_address"]
        .as_str()
        .ok_or((StatusCode::BAD_REQUEST, "Missing vault_address".to_string()))?;

    let new_limit = payload["new_limit"]
        .as_u64()
        .ok_or((StatusCode::BAD_REQUEST, "Missing new_limit".to_string()))?;

    sqlx::query!(
        r#"
        UPDATE spending_limits
        SET limit_amount = $1, updated_at = $2
        WHERE vault_address = $3
        "#,
        new_limit as i64,
        Utc::now(),
        vault_address
    )
    .execute(&state.db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(serde_json::json!({
        "success": true,
        "new_limit": new_limit
    })))
}
