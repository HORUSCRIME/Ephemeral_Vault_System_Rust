use crate::models::*;
use anyhow::Result;
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

pub struct DelegationManager {
    db: PgPool,
}

impl DelegationManager {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn create_delegation(
        &self,
        vault_address: &str,
        delegate_wallet: &str,
    ) -> Result<Uuid> {
        let id = Uuid::new_v4();
        
        sqlx::query!(
            r#"
            INSERT INTO delegations (id, vault_address, delegate_wallet, approved_at, created_at)
            VALUES ($1, $2, $3, $4, $5)
            "#,
            id,
            vault_address,
            delegate_wallet,
            Utc::now(),
            Utc::now()
        )
        .execute(&self.db)
        .await?;

        Ok(id)
    }

    pub async fn revoke_delegation(&self, vault_address: &str) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE delegations
            SET revoked_at = $1
            WHERE vault_address = $2 AND revoked_at IS NULL
            "#,
            Utc::now(),
            vault_address
        )
        .execute(&self.db)
        .await?;

        Ok(())
    }

    pub async fn is_delegated(&self, vault_address: &str) -> Result<bool> {
        let count = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*) as "count!"
            FROM delegations
            WHERE vault_address = $1 AND revoked_at IS NULL
            "#,
            vault_address
        )
        .fetch_one(&self.db)
        .await?;

        Ok(count > 0)
    }

    pub async fn get_delegation(&self, vault_address: &str) -> Result<Option<Delegation>> {
        let delegation = sqlx::query_as!(
            Delegation,
            r#"
            SELECT id, vault_address, delegate_wallet, approved_at, revoked_at, created_at
            FROM delegations
            WHERE vault_address = $1 AND revoked_at IS NULL
            ORDER BY approved_at DESC
            LIMIT 1
            "#,
            vault_address
        )
        .fetch_optional(&self.db)
        .await?;

        Ok(delegation)
    }
}
