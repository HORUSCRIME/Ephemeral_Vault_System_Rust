use anyhow::Result;
use chrono::Utc;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

pub struct AnalyticsService {
    db: PgPool,
}

impl AnalyticsService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn log_anomaly(
        &self,
        vault_address: &str,
        anomaly_type: &str,
        severity: &str,
        details: Value,
    ) -> Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO anomaly_logs (id, vault_address, anomaly_type, severity, details, created_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
            Uuid::new_v4(),
            vault_address,
            anomaly_type,
            severity,
            details,
            Utc::now()
        )
        .execute(&self.db)
        .await?;

        Ok(())
    }

    pub async fn record_session_analytics(
        &self,
        session_id: Uuid,
        total_trades: i32,
        total_volume: i64,
        total_fees: i64,
        session_duration: i32,
    ) -> Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO session_analytics (id, session_id, total_trades, total_volume, total_fees, session_duration, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
            Uuid::new_v4(),
            session_id,
            total_trades,
            total_volume,
            total_fees,
            session_duration,
            Utc::now()
        )
        .execute(&self.db)
        .await?;

        Ok(())
    }

    pub async fn get_vault_statistics(&self, vault_address: &str) -> Result<VaultStats> {
        let trades = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*) as "count!"
            FROM vault_transactions
            WHERE vault_address = $1 AND transaction_type = 'trade'
            "#,
            vault_address
        )
        .fetch_one(&self.db)
        .await?;

        let volume = sqlx::query_scalar!(
            r#"
            SELECT COALESCE(SUM(amount), 0) as "total!"
            FROM vault_transactions
            WHERE vault_address = $1 AND transaction_type = 'trade'
            "#,
            vault_address
        )
        .fetch_one(&self.db)
        .await?;

        let fees = sqlx::query_scalar!(
            r#"
            SELECT COALESCE(SUM(amount), 0) as "total!"
            FROM vault_transactions
            WHERE vault_address = $1 AND transaction_type = 'fee'
            "#,
            vault_address
        )
        .fetch_one(&self.db)
        .await?;

        Ok(VaultStats {
            total_trades: trades as u32,
            total_volume: volume as u64,
            total_fees: fees as u64,
        })
    }

    pub async fn get_platform_metrics(&self) -> Result<PlatformMetrics> {
        let active_sessions = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*) as "count!"
            FROM sessions
            WHERE is_active = true
            "#
        )
        .fetch_one(&self.db)
        .await?;

        let total_volume = sqlx::query_scalar!(
            r#"
            SELECT COALESCE(SUM(amount), 0) as "total!"
            FROM vault_transactions
            WHERE transaction_type = 'trade'
            "#
        )
        .fetch_one(&self.db)
        .await?;

        let total_fees = sqlx::query_scalar!(
            r#"
            SELECT COALESCE(SUM(amount), 0) as "total!"
            FROM vault_transactions
            WHERE transaction_type = 'fee'
            "#
        )
        .fetch_one(&self.db)
        .await?;

        Ok(PlatformMetrics {
            active_sessions: active_sessions as u32,
            total_volume: total_volume as u64,
            total_fees: total_fees as u64,
        })
    }
}

#[derive(Debug)]
pub struct VaultStats {
    pub total_trades: u32,
    pub total_volume: u64,
    pub total_fees: u64,
}

#[derive(Debug)]
pub struct PlatformMetrics {
    pub active_sessions: u32,
    pub total_volume: u64,
    pub total_fees: u64,
}
