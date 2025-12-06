use crate::AppState;
use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use std::sync::Arc;

#[derive(Deserialize)]
pub struct VaultQuery {
    vault_address: String,
}

pub async fn create_hierarchical_vault(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let parent_vault = payload["parent_vault"]
        .as_str()
        .ok_or((StatusCode::BAD_REQUEST, "Missing parent_vault".to_string()))?;

    let approved_amount = payload["approved_amount"]
        .as_u64()
        .ok_or((StatusCode::BAD_REQUEST, "Missing approved_amount".to_string()))?;

    Ok(Json(serde_json::json!({
        "success": true,
        "parent_vault": parent_vault,
        "approved_amount": approved_amount,
        "message": "Hierarchical vault creation initiated"
    })))
}

pub async fn get_vault_analytics(
    State(state): State<Arc<AppState>>,
    Query(query): Query<VaultQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let stats = state
        .analytics_service
        .get_vault_statistics(&query.vault_address)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(serde_json::json!({
        "vault_address": query.vault_address,
        "total_trades": stats.total_trades,
        "total_volume": stats.total_volume,
        "total_fees": stats.total_fees
    })))
}
