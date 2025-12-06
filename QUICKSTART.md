# Quick Start Guide

Get the Ephemeral Vault System running in 10 minutes.

## Prerequisites

Ensure you have installed:
- Rust 1.75+ (`rustc --version`)
- Solana CLI 1.17+ (`solana --version`)
- Anchor 0.29+ (`anchor --version`)
- PostgreSQL 14+ (`psql --version`)
- Node.js 18+ (`node --version`)

## Step 1: Install Dependencies (5 minutes)

### Install Rust
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### Install Solana CLI
```bash
sh -c "$(curl -sSfL https://release.solana.com/v1.17.0/install)"
export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
```

### Install Anchor
```bash
cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
avm install 0.29.0
avm use 0.29.0
```

### Install PostgreSQL
```bash
# Ubuntu/Debian
sudo apt update && sudo apt install postgresql postgresql-contrib

# macOS
brew install postgresql@14
brew services start postgresql@14

# Windows
# Download from https://www.postgresql.org/download/windows/
```

## Step 2: Setup Database (2 minutes)

```bash
# Create database
createdb ephemeral_vault

# Or using psql
psql -U postgres
CREATE DATABASE ephemeral_vault;
\q

# Run migrations
cd database
psql ephemeral_vault < migrations/001_initial_schema.sql
```

## Step 3: Configure Environment (1 minute)

```bash
cd backend
cp .env.example .env
```

Edit `.env`:
```env
DATABASE_URL=postgres://postgres:postgres@localhost/ephemeral_vault
SOLANA_RPC_URL=https://api.devnet.solana.com
ENCRYPTION_KEY=$(openssl rand -hex 32)
RUST_LOG=info
```

## Step 4: Build Everything (2 minutes)

```bash
# Build Anchor program
cd anchor-program
anchor build

# Build backend
cd ../backend
cargo build --release
```

## Step 5: Deploy Smart Contract (Optional)

### Deploy to Devnet
```bash
cd anchor-program

# Configure Solana for devnet
solana config set --url devnet

# Create keypair (if needed)
solana-keygen new

# Airdrop SOL
solana airdrop 2

# Deploy
anchor deploy
```

### Or Use Localnet
```bash
# Start local validator
solana-test-validator

# In another terminal
anchor deploy --provider.cluster localnet
```

## Step 6: Start Backend (30 seconds)

```bash
cd backend
cargo run --release
```

Server starts on `http://localhost:3000`

## Step 7: Test It! (30 seconds)

### Health Check
```bash
curl http://localhost:3000/health
```

Expected response:
```json
{
  "status": "healthy",
  "active_sessions": 0,
  "platform_metrics": {
    "total_volume": 0,
    "total_fees": 0
  }
}
```

### Create Session
```bash
curl -X POST http://localhost:3000/session/create \
  -H "Content-Type: application/json" \
  -d '{
    "user_wallet": "7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
    "session_duration": 3600,
    "approved_amount": 1000000000,
    "spending_limit": 500000000
  }'
```

Expected response:
```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440000",
  "ephemeral_wallet": "9xQeWvG816bUx9EPjHmaT23yvVM2ZWbrrpZb9PusVFin",
  "vault_address": "5xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
  "session_expiry": "2024-01-15T12:00:00Z"
}
```

## Step 8: Run Tests (Optional)

### Anchor Tests
```bash
cd anchor-program
anchor test
```

### Backend Tests
```bash
cd backend
cargo test
```

### Integration Tests
```bash
cd tests
cargo test
```

## Common Issues & Solutions

### Issue: Database connection failed
**Solution**: 
```bash
# Check PostgreSQL is running
sudo systemctl status postgresql

# Or on macOS
brew services list

# Restart if needed
sudo systemctl restart postgresql
```

### Issue: Port 3000 already in use
**Solution**:
```bash
# Find process using port 3000
lsof -i :3000

# Kill it
kill -9 <PID>

# Or change port in main.rs
```

### Issue: Anchor build fails
**Solution**:
```bash
# Update Anchor
avm update

# Clean and rebuild
anchor clean
anchor build
```

### Issue: Solana airdrop fails
**Solution**:
```bash
# Use different RPC
solana config set --url https://api.devnet.solana.com

# Or request from faucet
# Visit https://faucet.solana.com
```

## Next Steps

1. **Read Documentation**
   - [Architecture](docs/ARCHITECTURE.md)
   - [API Reference](docs/API_REFERENCE.md)
   - [Security](docs/SECURITY.md)

2. **Explore Features**
   - Create hierarchical vaults
   - Test spending limits
   - Monitor with WebSocket
   - Check analytics

3. **Deploy to Production**
   - Follow [Deployment Guide](docs/DEPLOYMENT.md)
   - Configure SSL/TLS
   - Setup monitoring
   - Configure backups

## Useful Commands

### Development
```bash
# Watch backend logs
cd backend && RUST_LOG=debug cargo run

# Format code
cargo fmt

# Run linter
cargo clippy

# Check for updates
cargo update
```

### Database
```bash
# Connect to database
psql ephemeral_vault

# View sessions
SELECT * FROM sessions;

# View transactions
SELECT * FROM vault_transactions;

# Clear test data
TRUNCATE sessions CASCADE;
```

### Solana
```bash
# Check balance
solana balance

# View program
solana program show <PROGRAM_ID>

# Get logs
solana logs <PROGRAM_ID>
```

## Docker Quick Start (Alternative)

If you prefer Docker:

```bash
# Set environment variables
export DB_PASSWORD=secure_password
export SOLANA_RPC_URL=https://api.devnet.solana.com
export ENCRYPTION_KEY=$(openssl rand -hex 32)

# Start all services
docker-compose up -d

# View logs
docker-compose logs -f backend

# Stop services
docker-compose down
```

## Support

**Issues?** Check:
1. [Troubleshooting](docs/DEPLOYMENT.md#troubleshooting)
2. [User Guide](docs/USER_GUIDE.md)
3. [GitHub Issues](repository-url)

**Contact**:
- Email: support@goquant.io
- Documentation: Full docs in `docs/` folder

---

**Congratulations!** 🎉

You now have a fully functional Ephemeral Vault System running locally.

**Time to complete**: ~10 minutes
**Status**: ✅ Ready to use

Explore the API, run tests, and check out the comprehensive documentation!
