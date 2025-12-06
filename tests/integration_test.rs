use anyhow::Result;
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

#[tokio::test]
async fn test_session_lifecycle() -> Result<()> {
    let pool = setup_test_db().await?;
    
    // Create session
    let session_id = Uuid::new_v4();
    let user_wallet = "7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU";
    let ephemeral_wallet = "9xQeWvG816bUx9EPjHmaT23yvVM2ZWbrrpZb9PusVFin";
    let vault_address = "5xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU";
    
    sqlx::query!(
        r#"
        INSERT INTO sessions (id, user_wallet, ephemeral_wallet, vault_address, 
                            session_start, session_expiry, last_activity, is_active, created_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        "#,
        session_id,
        user_wallet,
        ephemeral_wallet,
        vault_address,
        Utc::now(),
        Utc::now() + chrono::Duration::hours(1),
        Utc::now(),
        true,
        Utc::now()
    )
    .execute(&pool)
    .await?;
    
    // Verify session created
    let session = sqlx::query!(
        r#"
        SELECT id, is_active FROM sessions WHERE id = $1
        "#,
        session_id
    )
    .fetch_one(&pool)
    .await?;
    
    assert_eq!(session.id, session_id);
    assert!(session.is_active);
    
    // Create delegation
    let delegation_id = Uuid::new_v4();
    sqlx::query!(
        r#"
        INSERT INTO delegations (id, vault_address, delegate_wallet, approved_at, created_at)
        VALUES ($1, $2, $3, $4, $5)
        "#,
        delegation_id,
        vault_address,
        ephemeral_wallet,
        Utc::now(),
        Utc::now()
    )
    .execute(&pool)
    .await?;
    
    // Record transaction
    let tx_id = Uuid::new_v4();
    sqlx::query!(
        r#"
        INSERT INTO vault_transactions (id, vault_address, transaction_type, amount, signature, status, created_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        "#,
        tx_id,
        vault_address,
        "deposit",
        1000000i64,
        "test_signature",
        "confirmed",
        Utc::now()
    )
    .execute(&pool)
    .await?;
    
    // Verify transaction
    let tx = sqlx::query!(
        r#"
        SELECT amount FROM vault_transactions WHERE id = $1
        "#,
        tx_id
    )
    .fetch_one(&pool)
    .await?;
    
    assert_eq!(tx.amount, 1000000);
    
    // Deactivate session
    sqlx::query!(
        r#"
        UPDATE sessions SET is_active = false WHERE id = $1
        "#,
        session_id
    )
    .execute(&pool)
    .await?;
    
    // Verify deactivation
    let session = sqlx::query!(
        r#"
        SELECT is_active FROM sessions WHERE id = $1
        "#,
        session_id
    )
    .fetch_one(&pool)
    .await?;
    
    assert!(!session.is_active);
    
    cleanup_test_db(&pool).await?;
    Ok(())
}

#[tokio::test]
async fn test_spending_limits() -> Result<()> {
    let pool = setup_test_db().await?;
    
    let vault_address = "5xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU";
    let limit_id = Uuid::new_v4();
    
    // Create spending limit
    sqlx::query!(
        r#"
        INSERT INTO spending_limits (id, vault_address, limit_amount, used_amount, updated_at)
        VALUES ($1, $2, $3, $4, $5)
        "#,
        limit_id,
        vault_address,
        500000000i64,
        0i64,
        Utc::now()
    )
    .execute(&pool)
    .await?;
    
    // Simulate spending
    sqlx::query!(
        r#"
        UPDATE spending_limits SET used_amount = used_amount + $1 WHERE vault_address = $2
        "#,
        100000000i64,
        vault_address
    )
    .execute(&pool)
    .await?;
    
    // Verify spending
    let limit = sqlx::query!(
        r#"
        SELECT limit_amount, used_amount FROM spending_limits WHERE vault_address = $1
        "#,
        vault_address
    )
    .fetch_one(&pool)
    .await?;
    
    assert_eq!(limit.used_amount, 100000000);
    assert!(limit.used_amount < limit.limit_amount);
    
    cleanup_test_db(&pool).await?;
    Ok(())
}

#[tokio::test]
async fn test_anomaly_logging() -> Result<()> {
    let pool = setup_test_db().await?;
    
    let vault_address = "5xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU";
    let anomaly_id = Uuid::new_v4();
    
    sqlx::query!(
        r#"
        INSERT INTO anomaly_logs (id, vault_address, anomaly_type, severity, details, created_at)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
        anomaly_id,
        vault_address,
        "high_spending",
        "warning",
        serde_json::json!({"usage_percent": 95.0}),
        Utc::now()
    )
    .execute(&pool)
    .await?;
    
    let anomaly = sqlx::query!(
        r#"
        SELECT anomaly_type, severity FROM anomaly_logs WHERE id = $1
        "#,
        anomaly_id
    )
    .fetch_one(&pool)
    .await?;
    
    assert_eq!(anomaly.anomaly_type, "high_spending");
    assert_eq!(anomaly.severity, "warning");
    
    cleanup_test_db(&pool).await?;
    Ok(())
}

async fn setup_test_db() -> Result<PgPool> {
    let database_url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost/ephemeral_vault_test".to_string());
    
    let pool = PgPool::connect(&database_url).await?;
    
    // Run migrations
    sqlx::migrate!("../database/migrations").run(&pool).await?;
    
    Ok(pool)
}

async fn cleanup_test_db(pool: &PgPool) -> Result<()> {
    sqlx::query!("TRUNCATE sessions, encrypted_keys, vault_transactions, delegations, spending_limits, anomaly_logs CASCADE")
        .execute(pool)
        .await?;
    Ok(())
}
