-- Sessions table
CREATE TABLE IF NOT EXISTS sessions (
    id UUID PRIMARY KEY,
    user_wallet VARCHAR(44) NOT NULL,
    ephemeral_wallet VARCHAR(44) NOT NULL,
    vault_address VARCHAR(44) NOT NULL,
    session_start TIMESTAMPTZ NOT NULL,
    session_expiry TIMESTAMPTZ NOT NULL,
    last_activity TIMESTAMPTZ NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT true,
    device_fingerprint TEXT,
    ip_address VARCHAR(45),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_sessions_user_wallet ON sessions(user_wallet);
CREATE INDEX idx_sessions_vault_address ON sessions(vault_address);
CREATE INDEX idx_sessions_is_active ON sessions(is_active);
CREATE INDEX idx_sessions_expiry ON sessions(session_expiry);

-- Encrypted keys table
CREATE TABLE IF NOT EXISTS encrypted_keys (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id UUID NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    encrypted_key BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_encrypted_keys_session ON encrypted_keys(session_id);

-- Vault transactions table
CREATE TABLE IF NOT EXISTS vault_transactions (
    id UUID PRIMARY KEY,
    vault_address VARCHAR(44) NOT NULL,
    transaction_type VARCHAR(20) NOT NULL,
    amount BIGINT NOT NULL,
    signature VARCHAR(88) NOT NULL,
    status VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_vault_transactions_vault ON vault_transactions(vault_address);
CREATE INDEX idx_vault_transactions_type ON vault_transactions(transaction_type);
CREATE INDEX idx_vault_transactions_created ON vault_transactions(created_at);

-- Delegations table
CREATE TABLE IF NOT EXISTS delegations (
    id UUID PRIMARY KEY,
    vault_address VARCHAR(44) NOT NULL,
    delegate_wallet VARCHAR(44) NOT NULL,
    approved_at TIMESTAMPTZ NOT NULL,
    revoked_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_delegations_vault ON delegations(vault_address);
CREATE INDEX idx_delegations_delegate ON delegations(delegate_wallet);
CREATE INDEX idx_delegations_revoked ON delegations(revoked_at);

-- Cleanup events table
CREATE TABLE IF NOT EXISTS cleanup_events (
    id UUID PRIMARY KEY,
    vault_address VARCHAR(44) NOT NULL,
    returned_amount BIGINT NOT NULL,
    cleanup_reward BIGINT NOT NULL,
    cleanup_caller VARCHAR(44) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_cleanup_events_vault ON cleanup_events(vault_address);
CREATE INDEX idx_cleanup_events_created ON cleanup_events(created_at);

-- Session analytics table
CREATE TABLE IF NOT EXISTS session_analytics (
    id UUID PRIMARY KEY,
    session_id UUID NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    total_trades INTEGER NOT NULL,
    total_volume BIGINT NOT NULL,
    total_fees BIGINT NOT NULL,
    session_duration INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_session_analytics_session ON session_analytics(session_id);

-- Hierarchical vaults table
CREATE TABLE IF NOT EXISTS hierarchical_vaults (
    id UUID PRIMARY KEY,
    parent_vault VARCHAR(44) NOT NULL,
    child_vault VARCHAR(44) NOT NULL,
    approved_amount BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_hierarchical_vaults_parent ON hierarchical_vaults(parent_vault);
CREATE INDEX idx_hierarchical_vaults_child ON hierarchical_vaults(child_vault);

-- Spending limits table
CREATE TABLE IF NOT EXISTS spending_limits (
    id UUID PRIMARY KEY,
    vault_address VARCHAR(44) NOT NULL UNIQUE,
    limit_amount BIGINT NOT NULL,
    used_amount BIGINT NOT NULL DEFAULT 0,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_spending_limits_vault ON spending_limits(vault_address);

-- Device fingerprints table
CREATE TABLE IF NOT EXISTS device_fingerprints (
    id UUID PRIMARY KEY,
    user_wallet VARCHAR(44) NOT NULL,
    fingerprint VARCHAR(64) NOT NULL,
    device_info JSONB NOT NULL,
    first_seen TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_seen TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_device_fingerprints_user ON device_fingerprints(user_wallet);
CREATE INDEX idx_device_fingerprints_fingerprint ON device_fingerprints(fingerprint);

-- IP logs table
CREATE TABLE IF NOT EXISTS ip_logs (
    id UUID PRIMARY KEY,
    user_wallet VARCHAR(44) NOT NULL,
    ip_address VARCHAR(45) NOT NULL,
    country VARCHAR(2),
    is_whitelisted BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_ip_logs_user ON ip_logs(user_wallet);
CREATE INDEX idx_ip_logs_ip ON ip_logs(ip_address);

-- Anomaly logs table
CREATE TABLE IF NOT EXISTS anomaly_logs (
    id UUID PRIMARY KEY,
    vault_address VARCHAR(44) NOT NULL,
    anomaly_type VARCHAR(50) NOT NULL,
    severity VARCHAR(20) NOT NULL,
    details JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_anomaly_logs_vault ON anomaly_logs(vault_address);
CREATE INDEX idx_anomaly_logs_type ON anomaly_logs(anomaly_type);
CREATE INDEX idx_anomaly_logs_severity ON anomaly_logs(severity);
CREATE INDEX idx_anomaly_logs_created ON anomaly_logs(created_at);
