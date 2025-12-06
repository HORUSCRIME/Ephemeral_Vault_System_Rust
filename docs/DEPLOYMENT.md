# Deployment Guide

## Prerequisites

### System Requirements
- **OS**: Linux (Ubuntu 20.04+ recommended) or macOS
- **CPU**: 4+ cores
- **RAM**: 8GB minimum, 16GB recommended
- **Storage**: 50GB SSD
- **Network**: Stable internet connection

### Software Dependencies
- Rust 1.75+
- Solana CLI 1.17+
- Anchor CLI 0.29+
- Node.js 18+
- PostgreSQL 14+
- Docker & Docker Compose (optional)

---

## Local Development Setup

### 1. Install Rust
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
rustup update
```

### 2. Install Solana CLI
```bash
sh -c "$(curl -sSfL https://release.solana.com/v1.17.0/install)"
export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
```

### 3. Install Anchor
```bash
cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
avm install 0.29.0
avm use 0.29.0
```

### 4. Install PostgreSQL
```bash
# Ubuntu/Debian
sudo apt update
sudo apt install postgresql postgresql-contrib

# macOS
brew install postgresql@14
brew services start postgresql@14
```

### 5. Setup Database
```bash
# Create database
createdb ephemeral_vault

# Or using psql
psql -U postgres
CREATE DATABASE ephemeral_vault;
\q
```

### 6. Clone and Build

```bash
# Navigate to project directory
cd EPHEMERAL_VAULT_SYSTEM_GoQuanT

# Build Anchor program
cd anchor-program
anchor build

# Build backend
cd ../backend
cargo build --release
```

### 7. Configure Environment

```bash
cd backend
cp .env.example .env
```

Edit `.env`:
```env
DATABASE_URL=postgres://postgres:postgres@localhost/ephemeral_vault
SOLANA_RPC_URL=https://api.devnet.solana.com
ENCRYPTION_KEY=your_32_byte_hex_key_here
RUST_LOG=info
```

Generate encryption key:
```bash
openssl rand -hex 32
```

### 8. Run Migrations

```bash
cd backend
sqlx migrate run --source ../database/migrations
```

### 9. Deploy Smart Contract (Devnet)

```bash
cd anchor-program

# Configure Solana CLI for devnet
solana config set --url devnet

# Create keypair (if needed)
solana-keygen new

# Airdrop SOL for deployment
solana airdrop 2

# Deploy program
anchor deploy
```

### 10. Start Backend Service

```bash
cd backend
cargo run --release
```

The server will start on `http://localhost:3000`

---

## Production Deployment

### Architecture Overview

```
Internet
    ↓
Load Balancer (Nginx/HAProxy)
    ↓
Backend Services (Multiple instances)
    ↓
PostgreSQL Cluster (Primary + Replicas)
    ↓
Solana RPC Node (Mainnet)
```

### 1. Server Provisioning

**Recommended Specs**:
- **Backend Servers**: 4 vCPU, 16GB RAM, 100GB SSD (2+ instances)
- **Database Server**: 8 vCPU, 32GB RAM, 500GB SSD
- **Load Balancer**: 2 vCPU, 4GB RAM

### 2. Database Setup (Production)

```bash
# Install PostgreSQL
sudo apt update
sudo apt install postgresql-14

# Configure PostgreSQL
sudo nano /etc/postgresql/14/main/postgresql.conf
```

Key configurations:
```conf
max_connections = 200
shared_buffers = 8GB
effective_cache_size = 24GB
maintenance_work_mem = 2GB
checkpoint_completion_target = 0.9
wal_buffers = 16MB
default_statistics_target = 100
random_page_cost = 1.1
effective_io_concurrency = 200
work_mem = 20MB
min_wal_size = 1GB
max_wal_size = 4GB
```

Enable SSL:
```conf
ssl = on
ssl_cert_file = '/path/to/server.crt'
ssl_key_file = '/path/to/server.key'
```

### 3. Build for Production

```bash
# Build Anchor program with optimizations
cd anchor-program
anchor build --verifiable

# Build backend with release profile
cd ../backend
cargo build --release --locked
```

### 4. Deploy Smart Contract (Mainnet)

```bash
# Configure for mainnet
solana config set --url mainnet-beta

# Deploy program
anchor deploy --provider.cluster mainnet

# Verify deployment
solana program show <PROGRAM_ID>
```

### 5. Backend Deployment

#### Using Systemd

Create service file `/etc/systemd/system/ephemeral-vault.service`:

```ini
[Unit]
Description=Ephemeral Vault Backend
After=network.target postgresql.service

[Service]
Type=simple
User=ephemeral-vault
WorkingDirectory=/opt/ephemeral-vault/backend
Environment="DATABASE_URL=postgres://user:pass@localhost/ephemeral_vault"
Environment="SOLANA_RPC_URL=https://api.mainnet-beta.solana.com"
Environment="ENCRYPTION_KEY=your_production_key"
Environment="RUST_LOG=info"
ExecStart=/opt/ephemeral-vault/backend/target/release/ephemeral-vault-backend
Restart=always
RestartSec=10

[Install]
WantedBy=multi-user.target
```

Enable and start:
```bash
sudo systemctl daemon-reload
sudo systemctl enable ephemeral-vault
sudo systemctl start ephemeral-vault
sudo systemctl status ephemeral-vault
```

### 6. Load Balancer Configuration (Nginx)

```nginx
upstream backend {
    least_conn;
    server 10.0.1.10:3000 max_fails=3 fail_timeout=30s;
    server 10.0.1.11:3000 max_fails=3 fail_timeout=30s;
}

server {
    listen 443 ssl http2;
    server_name api.ephemeralvault.com;

    ssl_certificate /etc/ssl/certs/ephemeralvault.crt;
    ssl_certificate_key /etc/ssl/private/ephemeralvault.key;
    ssl_protocols TLSv1.3;
    ssl_ciphers HIGH:!aNULL:!MD5;

    location / {
        proxy_pass http://backend;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        
        proxy_connect_timeout 60s;
        proxy_send_timeout 60s;
        proxy_read_timeout 60s;
    }

    location /ws {
        proxy_pass http://backend;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header Host $host;
        proxy_read_timeout 86400;
    }
}
```

### 7. Monitoring Setup

#### Prometheus Configuration

```yaml
global:
  scrape_interval: 15s

scrape_configs:
  - job_name: 'ephemeral-vault'
    static_configs:
      - targets: ['localhost:3000']
```

#### Grafana Dashboards

Import dashboards for:
- Active sessions
- Transaction volume
- Error rates
- Response times
- Database performance

### 8. Backup Strategy

#### Database Backups

```bash
# Daily backup script
#!/bin/bash
BACKUP_DIR="/backups/postgresql"
DATE=$(date +%Y%m%d_%H%M%S)
pg_dump -U postgres ephemeral_vault | gzip > $BACKUP_DIR/backup_$DATE.sql.gz

# Keep last 30 days
find $BACKUP_DIR -name "backup_*.sql.gz" -mtime +30 -delete
```

Add to crontab:
```bash
0 2 * * * /usr/local/bin/backup-database.sh
```

#### Configuration Backups

```bash
# Backup environment and configs
tar -czf config_backup_$(date +%Y%m%d).tar.gz \
    /opt/ephemeral-vault/backend/.env \
    /etc/systemd/system/ephemeral-vault.service \
    /etc/nginx/sites-available/ephemeral-vault
```

---

## Docker Deployment

### Docker Compose Setup

Create `docker-compose.yml`:

```yaml
version: '3.8'

services:
  postgres:
    image: postgres:14
    environment:
      POSTGRES_DB: ephemeral_vault
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: ${DB_PASSWORD}
    volumes:
      - postgres_data:/var/lib/postgresql/data
      - ./database/migrations:/docker-entrypoint-initdb.d
    ports:
      - "5432:5432"
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U postgres"]
      interval: 10s
      timeout: 5s
      retries: 5

  backend:
    build:
      context: ./backend
      dockerfile: Dockerfile
    environment:
      DATABASE_URL: postgres://postgres:${DB_PASSWORD}@postgres/ephemeral_vault
      SOLANA_RPC_URL: ${SOLANA_RPC_URL}
      ENCRYPTION_KEY: ${ENCRYPTION_KEY}
      RUST_LOG: info
    ports:
      - "3000:3000"
    depends_on:
      postgres:
        condition: service_healthy
    restart: unless-stopped

volumes:
  postgres_data:
```

### Backend Dockerfile

Create `backend/Dockerfile`:

```dockerfile
FROM rust:1.75 as builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/ephemeral-vault-backend /usr/local/bin/

EXPOSE 3000

CMD ["ephemeral-vault-backend"]
```

### Deploy with Docker

```bash
# Set environment variables
export DB_PASSWORD=secure_password
export SOLANA_RPC_URL=https://api.mainnet-beta.solana.com
export ENCRYPTION_KEY=$(openssl rand -hex 32)

# Start services
docker-compose up -d

# View logs
docker-compose logs -f backend

# Scale backend
docker-compose up -d --scale backend=3
```

---

## Security Hardening

### 1. Firewall Configuration

```bash
# Allow SSH
sudo ufw allow 22/tcp

# Allow HTTPS
sudo ufw allow 443/tcp

# Allow PostgreSQL (only from backend servers)
sudo ufw allow from 10.0.1.0/24 to any port 5432

# Enable firewall
sudo ufw enable
```

### 2. SSL/TLS Certificates

```bash
# Using Let's Encrypt
sudo apt install certbot python3-certbot-nginx
sudo certbot --nginx -d api.ephemeralvault.com
```

### 3. Database Security

```sql
-- Create dedicated user
CREATE USER ephemeral_vault_app WITH PASSWORD 'strong_password';

-- Grant minimal permissions
GRANT CONNECT ON DATABASE ephemeral_vault TO ephemeral_vault_app;
GRANT USAGE ON SCHEMA public TO ephemeral_vault_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO ephemeral_vault_app;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO ephemeral_vault_app;
```

### 4. Rate Limiting (Nginx)

```nginx
limit_req_zone $binary_remote_addr zone=api_limit:10m rate=10r/s;

location / {
    limit_req zone=api_limit burst=20 nodelay;
    # ... rest of config
}
```

---

## Monitoring & Maintenance

### Health Checks

```bash
# Check backend health
curl https://api.ephemeralvault.com/health

# Check database
psql -U postgres -c "SELECT COUNT(*) FROM sessions WHERE is_active = true;"

# Check disk space
df -h

# Check memory
free -h
```

### Log Management

```bash
# View backend logs
sudo journalctl -u ephemeral-vault -f

# View Nginx logs
sudo tail -f /var/log/nginx/access.log
sudo tail -f /var/log/nginx/error.log

# View PostgreSQL logs
sudo tail -f /var/log/postgresql/postgresql-14-main.log
```

### Performance Tuning

```bash
# Monitor active connections
psql -U postgres -c "SELECT count(*) FROM pg_stat_activity;"

# Check slow queries
psql -U postgres -c "SELECT query, calls, total_time, mean_time FROM pg_stat_statements ORDER BY mean_time DESC LIMIT 10;"

# Analyze tables
psql -U postgres ephemeral_vault -c "VACUUM ANALYZE;"
```

---

## Rollback Procedures

### Backend Rollback

```bash
# Stop service
sudo systemctl stop ephemeral-vault

# Restore previous version
cd /opt/ephemeral-vault/backend
git checkout previous-tag
cargo build --release

# Start service
sudo systemctl start ephemeral-vault
```

### Database Rollback

```bash
# Restore from backup
gunzip < /backups/postgresql/backup_20240115.sql.gz | psql -U postgres ephemeral_vault
```

### Smart Contract Rollback

Note: Smart contracts cannot be rolled back. Deploy a new version and migrate state if needed.

---

## Troubleshooting

### Backend Won't Start

```bash
# Check logs
sudo journalctl -u ephemeral-vault -n 100

# Verify database connection
psql -U postgres ephemeral_vault -c "SELECT 1;"

# Check port availability
sudo netstat -tlnp | grep 3000
```

### High Memory Usage

```bash
# Check process memory
ps aux | grep ephemeral-vault

# Restart service
sudo systemctl restart ephemeral-vault
```

### Database Connection Issues

```bash
# Check PostgreSQL status
sudo systemctl status postgresql

# Check connections
psql -U postgres -c "SELECT * FROM pg_stat_activity;"

# Restart PostgreSQL
sudo systemctl restart postgresql
```

---

## Support

For deployment assistance:
- Email: support@goquant.io
- Documentation: https://docs.ephemeralvault.com
- Status Page: https://status.ephemeralvault.com
