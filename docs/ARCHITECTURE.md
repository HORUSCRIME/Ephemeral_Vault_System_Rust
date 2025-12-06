# Ephemeral Vault System - Architecture Documentation

## System Overview

The Ephemeral Vault System enables gasless trading on a dark pool perpetual futures DEX through temporary, session-based wallets. The system creates ephemeral wallets that receive delegated authority from parent wallets, allowing high-frequency trading without constant user signing.

## Architecture Components

### 1. Solana Smart Contract (Anchor Program)

**Program ID**: `Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS`

#### Core Instructions

1. **create_ephemeral_vault**
   - Creates PDA-based vault account
   - Initializes session parameters
   - Sets spending limits
   - Emits VaultCreated event

2. **approve_delegate**
   - Grants trading permissions to ephemeral wallet
   - Creates delegation record
   - Validates parent wallet signature

3. **auto_deposit_for_trade**
   - Transfers SOL from parent to vault
   - Tracks deposits against approved amount
   - Prevents over-depositing

4. **execute_trade**
   - Verifies ephemeral wallet authorization
   - Checks session expiry
   - Enforces spending limits
   - Deducts fees from vault

5. **revoke_access**
   - Parent wallet revokes delegation
   - Returns remaining funds
   - Deactivates session

6. **cleanup_vault**
   - Anyone can call after expiry
   - Returns funds to parent
   - Rewards cleanup caller
   - Closes vault account

7. **create_hierarchical_vault**
   - Creates child vaults from parent vaults
   - Enables multi-level delegation
   - Inherits spending limits

8. **update_spending_limit**
   - Modifies vault spending limits
   - Requires parent wallet signature

#### Account Structures

```rust
EphemeralVault {
    parent_wallet: Pubkey,
    ephemeral_wallet: Pubkey,
    session_start: i64,
    session_expiry: i64,
    last_activity: i64,
    approved_amount: u64,
    spending_limit: u64,
    used_amount: u64,
    available_amount: u64,
    is_active: bool,
    is_delegated: bool,
    total_deposited: u64,
    total_spent: u64,
    bump: u8,
    parent_vault: Option<Pubkey>,
}

VaultDelegation {
    vault: Pubkey,
    delegate: Pubkey,
    approved_at: i64,
    revoked_at: Option<i64>,
    bump: u8,
}
```

### 2. Backend Service (Rust/Axum)

#### Session Manager
- Generates ephemeral keypairs using secure entropy
- Encrypts keys with AES-256-GCM
- Stores encrypted keys in PostgreSQL
- Manages session lifecycle
- Automatic cleanup of expired sessions

#### Vault Monitor
- Real-time monitoring of active vaults
- Balance tracking
- Spending pattern analysis
- Abandoned vault detection
- Anomaly alerting

#### Auto-Deposit Calculator
- Estimates transaction fees
- Calculates optimal deposit amounts
- Prevents over-depositing
- Triggers automatic top-ups

#### Delegation Manager
- Handles parent wallet signatures
- Builds delegation transactions
- Tracks delegation lifecycle
- Manages revocations

#### Transaction Signer
- Signs transactions with ephemeral keys
- Retry logic with exponential backoff
- Priority fee management
- Transaction confirmation tracking

### 3. Database Schema (PostgreSQL)

#### Core Tables

**sessions**
- Tracks active ephemeral sessions
- Links user wallets to ephemeral wallets
- Stores session expiry and activity

**encrypted_keys**
- Stores AES-encrypted ephemeral keypairs
- One-to-one with sessions
- Cascade delete on session removal

**vault_transactions**
- Records all vault operations
- Tracks deposits, trades, fees
- Maintains transaction signatures

**delegations**
- Delegation history
- Approval and revocation timestamps
- Links vaults to delegates

**spending_limits**
- Per-vault spending caps
- Real-time usage tracking
- Updated on each trade

**anomaly_logs**
- Security event logging
- Unusual activity detection
- Severity classification

### 4. Security Architecture

#### Encryption
- AES-256-GCM for key encryption
- Unique nonce per encryption
- Environment-based master key
- Secure key derivation

#### Access Control
- Parent wallet verification for all critical operations
- Ephemeral wallet limited to trading only
- No withdrawal rights for ephemeral wallets
- Session-based authorization

#### Rate Limiting
- Per-user request limits
- Configurable thresholds
- Token bucket algorithm
- DDoS protection

#### Anomaly Detection
- High spending alerts
- Unusual request patterns
- Failed attempt tracking
- Abandoned vault detection

### 5. API Layer

#### REST Endpoints

```
POST   /session/create         - Create new ephemeral session
POST   /session/approve        - Approve delegation
GET    /session/status         - Get session info
POST   /session/deposit        - Trigger auto-deposit
DELETE /session/revoke         - Revoke and cleanup
POST   /session/refresh        - Extend session duration
POST   /session/limit          - Update spending limit
POST   /vault/hierarchy        - Create hierarchical vault
GET    /vault/analytics        - Get vault statistics
GET    /health                 - Health check
GET    /ws                     - WebSocket connection
```

#### WebSocket Events

- Session state updates
- Balance changes
- Transaction notifications
- Expiry warnings
- Anomaly alerts

## Session Lifecycle

```
1. User connects parent wallet
2. Backend generates ephemeral keypair
3. Backend encrypts and stores keypair
4. Smart contract creates vault PDA
5. Parent wallet approves delegation
6. Auto-deposit funds vault
7. Ephemeral wallet executes trades
8. Session expires or user revokes
9. Funds return to parent wallet
10. Vault account closed
```

## Fund Flow

```
Parent Wallet
    ↓ (approve delegation)
Vault PDA
    ↓ (auto-deposit)
Vault Balance
    ↓ (execute trades)
Trading Operations
    ↓ (session end)
Parent Wallet (return funds)
```

## Security Model

### Threat Mitigation

1. **Key Compromise**
   - Limited session duration
   - Spending limits
   - Parent wallet can revoke anytime

2. **Unauthorized Access**
   - Encrypted key storage
   - Parent wallet verification
   - IP whitelisting support

3. **Fund Loss**
   - Automatic fund return on expiry
   - Cleanup rewards incentivize recovery
   - No withdrawal rights for ephemeral wallets

4. **Session Hijacking**
   - Device fingerprinting
   - IP validation
   - Anomaly detection

## Performance Characteristics

- **Session Creation**: < 500ms
- **Transaction Signing**: < 50ms
- **Concurrent Sessions**: 1000+
- **Database Queries**: < 100ms
- **WebSocket Latency**: < 50ms

## Scalability

- Horizontal scaling of backend services
- Database connection pooling (100 connections)
- Async/await throughout
- Batch vault cleanup
- Efficient PDA derivation

## Monitoring & Analytics

- Active session count
- Total trading volume
- Fee collection
- Session duration statistics
- Vault utilization metrics
- Anomaly frequency
- Cleanup efficiency

## Deployment Architecture

```
┌─────────────────┐
│   Load Balancer │
└────────┬────────┘
         │
    ┌────┴────┐
    │         │
┌───▼───┐ ┌──▼────┐
│Backend│ │Backend│
│Node 1 │ │Node 2 │
└───┬───┘ └──┬────┘
    │        │
    └────┬───┘
         │
    ┌────▼────────┐
    │  PostgreSQL │
    │   Cluster   │
    └─────────────┘
         │
    ┌────▼────────┐
    │   Solana    │
    │   RPC Node  │
    └─────────────┘
```

## Future Enhancements

1. Multi-signature parent wallets
2. Hardware security module integration
3. Cross-chain vault support
4. Advanced spending rules
5. Machine learning anomaly detection
6. Mobile SDK
7. Biometric authentication
8. Zero-knowledge proofs for privacy
