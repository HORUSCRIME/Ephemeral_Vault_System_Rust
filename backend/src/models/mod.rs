use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Session {
    pub id: Uuid,
    pub user_wallet: String,
    pub ephemeral_wallet: String,
    pub vault_address: String,
    pub session_start: DateTime<Utc>,
    pub session_expiry: DateTime<Utc>,
    pub last_activity: DateTime<Utc>,
    pub is_active: bool,
    pub device_fingerprint: Option<String>,
    pub ip_address: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct VaultTransaction {
    pub id: Uuid,
    pub vault_address: String,
    pub transaction_type: String,
    pub amount: i64,
    pub signature: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Delegation {
    pub id: Uuid,
    pub vault_address: String,
    pub delegate_wallet: String,
    pub approved_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CleanupEvent {
    pub id: Uuid,
    pub vault_address: String,
    pub returned_amount: i64,
    pub cleanup_reward: i64,
    pub cleanup_caller: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SessionAnalytics {
    pub id: Uuid,
    pub session_id: Uuid,
    pub total_trades: i32,
    pub total_volume: i64,
    pub total_fees: i64,
    pub session_duration: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct HierarchicalVault {
    pub id: Uuid,
    pub parent_vault: String,
    pub child_vault: String,
    pub approved_amount: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SpendingLimit {
    pub id: Uuid,
    pub vault_address: String,
    pub limit_amount: i64,
    pub used_amount: i64,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DeviceFingerprint {
    pub id: Uuid,
    pub user_wallet: String,
    pub fingerprint: String,
    pub device_info: serde_json::Value,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct IpLog {
    pub id: Uuid,
    pub user_wallet: String,
    pub ip_address: String,
    pub country: Option<String>,
    pub is_whitelisted: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AnomalyLog {
    pub id: Uuid,
    pub vault_address: String,
    pub anomaly_type: String,
    pub severity: String,
    pub details: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSessionRequest {
    pub user_wallet: String,
    pub session_duration: i64,
    pub approved_amount: u64,
    pub spending_limit: u64,
    pub device_fingerprint: Option<String>,
    pub ip_address: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSessionResponse {
    pub session_id: Uuid,
    pub ephemeral_wallet: String,
    pub vault_address: String,
    pub session_expiry: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApproveDelegationRequest {
    pub session_id: Uuid,
    pub signature: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionStatusResponse {
    pub session: Session,
    pub vault_balance: u64,
    pub spending_limit: u64,
    pub used_amount: u64,
    pub time_remaining: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepositRequest {
    pub session_id: Uuid,
    pub amount: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebSocketMessage {
    pub message_type: String,
    pub session_id: Uuid,
    pub data: serde_json::Value,
    pub timestamp: DateTime<Utc>,
}
