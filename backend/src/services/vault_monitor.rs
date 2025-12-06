use crate::models::*;
use crate::monitoring::analytics::AnalyticsService;
use anyhow::Result;
use chrono::Utc;
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

pub struct VaultMonitor {
    db: PgPool,
    analytics: Arc<AnalyticsService>,
}

impl VaultMonitor {
    pub fn new(db: PgPool, analytics: Arc<AnalyticsService>) -> Self {
        Self { db, analytics }
    }

    pub async fn start_monitoring(&self) {
        let db = self.db.clone();
        let analytics = self.analytics.clone();
        
        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
            
            if let Err(e) = Self::monitor_vaults(&db, &analytics).await {
                tracing::error!("Vault monitoring error: {}", e);
            }
        }
    }

    async fn monitor_vaults(db: &PgPool, analytics: &AnalyticsService) -> Result<()> {
        let sessions = sqlx::query_as!(
            Session,
            r#"
            SELECT id, user_wallet, ephemeral_wallet, vault_address,
                   session_start, session_expiry, last_activity, is_active,
                   device_fingerprint, ip_address, created_at
            FROM sessions
            WHERE is_active = true
            "#
        )
        .fetch_all(db)
        .await?;

        for session in sessions {
            if let Err(e) = Self::check_vault_health(db, analytics, &session).await {
                tracing::error!("Health check failed for vault {}: {}", session.vault_address, e);
            }
        }

        Ok(())
    }

    async fn check_vault_health(
        db: &PgPool,
        analytics: &AnalyticsService,
        session: &Session,
    ) -> Result<()> {
        let spending = sqlx::query!(
            r#"
            SELECT COALESCE(SUM(amount), 0) as "total!"
            FROM vault_transactions
            WHERE vault_address = $1 AND transaction_type = 'trade'
            "#,
            session.vault_address
        )
        .fetch_one(db)
        .await?;

        let limit = sqlx::query!(
            r#"
            SELECT limit_amount
            FROM spending_limits
            WHERE vault_address = $1
            "#,
            session.vault_address
        )
        .fetch_optional(db)
        .await?;

        if let Some(limit) = limit {
            let usage_percent = (spending.total as f64 / limit.limit_amount as f64) * 100.0;
            
            if usage_percent > 90.0 {
                analytics.log_anomaly(
                    &session.vault_address,
                    "high_spending",
                    "warning",
                    serde_json::json!({
                        "usage_percent": usage_percent,
                        "total_spent": spending.total,
                        "limit": limit.limit_amount
                    }),
                ).await?;
            }
        }

        let inactive_duration = (Utc::now() - session.last_activity).num_seconds();
        if inactive_duration > 3600 && session.is_active {
            analytics.log_anomaly(
                &session.vault_address,
                "abandoned_vault",
                "info",
                serde_json::json!({
                    "inactive_seconds": inactive_duration,
                    "last_activity": session.last_activity
                }),
            ).await?;
        }

        Ok(())
    }

    pub async fn get_vault_balance(&self, vault_address: &str) -> Result<u64> {
        let deposits = sqlx::query_scalar!(
            r#"
            SELECT COALESCE(SUM(amount), 0) as "total!"
            FROM vault_transactions
            WHERE vault_address = $1 AND transaction_type = 'deposit'
            "#,
            vault_address
        )
        .fetch_one(&self.db)
        .await?;

        let spent = sqlx::query_scalar!(
            r#"
            SELECT COALESCE(SUM(amount), 0) as "total!"
            FROM vault_transactions
            WHERE vault_address = $1 AND (transaction_type = 'trade' OR transaction_type = 'fee')
            "#,
            vault_address
        )
        .fetch_one(&self.db)
        .await?;

        Ok((deposits - spent).max(0) as u64)
    }

    pub async fn record_transaction(
        &self,
        vault_address: &str,
        tx_type: &str,
        amount: i64,
        signature: &str,
    ) -> Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO vault_transactions (id, vault_address, transaction_type, amount, signature, status, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
            Uuid::new_v4(),
            vault_address,
            tx_type,
            amount,
            signature,
            "confirmed",
            Utc::now()
        )
        .execute(&self.db)
        .await?;

        if tx_type == "trade" || tx_type == "fee" {
            sqlx::query!(
                r#"
                UPDATE spending_limits
                SET used_amount = used_amount + $1
                WHERE vault_address = $2
                "#,
                amount,
                vault_address
            )
            .execute(&self.db)
            .await?;
        }

        Ok(())
    }
}
