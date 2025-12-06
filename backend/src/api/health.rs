use crate::AppState;
use axum::{extract::State, http::StatusCode, Json};
use std::sync::Arc;

pub async fn health_check(
    State(state): State<Arc<AppState>>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let active_sessions = state
        .session_manager
        .get_active_sessions_count()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let platform_metrics = state
        .analytics_service
        .get_platform_metrics()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(serde_json::json!({
        "status": "healthy",
        "active_sessions": active_sessions,
        "platform_metrics": {
            "total_volume": platform_metrics.total_volume,
            "total_fees": platform_metrics.total_fees
        }
    })))
}
