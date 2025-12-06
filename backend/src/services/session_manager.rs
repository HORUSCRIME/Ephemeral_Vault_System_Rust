use crate::models::*;
use crate::security::encryption::EncryptionService;
use anyhow::Result;
use chrono::{Duration, Utc};
use ed25519_dalek::SigningKey;
use rand::rngs::OsRng;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Keypair;
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

pub struct SessionManager {
    db: PgPool,
    encryption_service: Arc<EncryptionService>,
}

impl SessionManager {
    pub fn new(db: PgPool, encryption_service: Arc<EncryptionService>) -> Self {
        Self {
            db,
            encryption_service,
        }
    }

    pub async fn create_session(
        &self,
        request: CreateSessionRequest,
    ) -> Result<CreateSessionResponse> {
        let ephemeral_keypair = Keypair::new();
        let ephemeral_wallet = ephemeral_keypair.pubkey().to_string();
        
        let encrypted_key = self.encryption_service.encrypt_keypair(&ephemeral_keypair)?;
        
        let user_pubkey = request.user_wallet.parse::<Pubkey>()?;
        let vault_address = Pubkey::find_program_address(
            &[b"vault", user_pubkey.as_ref()],
            &crate::PROGRAM_ID,
        ).0.to_string();

        let session_id = Uuid::new_v4();
        let now = Utc::now();
        let expiry = now + Duration::seconds(request.session_duration);

        sqlx::query!(
            r#"
            INSERT INTO sessions (id, user_wallet, ephemeral_wallet, vault_address, 
                                session_start, session_expiry, last_activity, is_active,
                                device_fingerprint, ip_address, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            "#,
            session_id,
            request.user_wallet,
            ephemeral_wallet,
            vault_address,
            now,
            expiry,
            now,
            true,
            request.device_fingerprint,
            request.ip_address,
            now
        )
        .execute(&self.db)
        .await?;

        sqlx::query!(
            r#"
            INSERT INTO encrypted_keys (session_id, encrypted_key, created_at)
            VALUES ($1, $2, $3)
            "#,
            session_id,
            encrypted_key,
            now
        )
        .execute(&self.db)
        .await?;

        sqlx::query!(
            r#"
            INSERT INTO spending_limits (id, vault_address, limit_amount, used_amount, updated_at)
            VALUES ($1, $2, $3, $4, $5)
            "#,
            Uuid::new_v4(),
            vault_address,
            request.spending_limit as i64,
            0i64,
            now
        )
        .execute(&self.db)
        .await?;

        Ok(CreateSessionResponse {
            session_id,
            ephemeral_wallet,
            vault_address,
            session_expiry: expiry,
        })
    }

    pub async fn get_session(&self, session_id: Uuid) -> Result<Option<Session>> {
        let session = sqlx::query_as!(
            Session,
            r#"
            SELECT id, user_wallet, ephemeral_wallet, vault_address,
                   session_start, session_expiry, last_activity, is_active,
                   device_fingerprint, ip_address, created_at
            FROM sessions
            WHERE id = $1
            "#,
            session_id
        )
        .fetch_optional(&self.db)
        .await?;

        Ok(session)
    }

    pub async fn update_activity(&self, session_id: Uuid) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE sessions
            SET last_activity = $1
            WHERE id = $2
            "#,
            Utc::now(),
            session_id
        )
        .execute(&self.db)
        .await?;

        Ok(())
    }

    pub async fn deactivate_session(&self, session_id: Uuid) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE sessions
            SET is_active = false
            WHERE id = $1
            "#,
            session_id
        )
        .execute(&self.db)
        .await?;

        Ok(())
    }

    pub async fn get_ephemeral_keypair(&self, session_id: Uuid) -> Result<Keypair> {
        let row = sqlx::query!(
            r#"
            SELECT encrypted_key
            FROM encrypted_keys
            WHERE session_id = $1
            "#,
            session_id
        )
        .fetch_one(&self.db)
        .await?;

        self.encryption_service.decrypt_keypair(&row.encrypted_key)
    }

    pub async fn start_cleanup_task(&self) {
        let db = self.db.clone();
        
        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(300)).await;
            
            if let Err(e) = Self::cleanup_expired_sessions(&db).await {
                tracing::error!("Cleanup task error: {}", e);
            }
        }
    }

    async fn cleanup_expired_sessions(db: &PgPool) -> Result<()> {
        let expired = sqlx::query_as!(
            Session,
            r#"
            SELECT id, user_wallet, ephemeral_wallet, vault_address,
                   session_start, session_expiry, last_activity, is_active,
                   device_fingerprint, ip_address, created_at
            FROM sessions
            WHERE is_active = true AND session_expiry < $1
            "#,
            Utc::now()
        )
        .fetch_all(db)
        .await?;

        for session in expired {
            sqlx::query!(
                r#"
                UPDATE sessions
                SET is_active = false
                WHERE id = $1
                "#,
                session.id
            )
            .execute(db)
            .await?;

            tracing::info!("Cleaned up expired session: {}", session.id);
        }

        Ok(())
    }

    pub async fn refresh_session(&self, session_id: Uuid, extension: i64) -> Result<DateTime<Utc>> {
        let new_expiry = Utc::now() + Duration::seconds(extension);
        
        sqlx::query!(
            r#"
            UPDATE sessions
            SET session_expiry = $1, last_activity = $2
            WHERE id = $3
            "#,
            new_expiry,
            Utc::now(),
            session_id
        )
        .execute(&self.db)
        .await?;

        Ok(new_expiry)
    }

    pub async fn get_active_sessions_count(&self) -> Result<i64> {
        let count = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*) as "count!"
            FROM sessions
            WHERE is_active = true
            "#
        )
        .fetch_one(&self.db)
        .await?;

        Ok(count)
    }
}

const PROGRAM_ID: Pubkey = solana_sdk::pubkey!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");
