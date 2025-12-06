# API Reference

## Base URL
```
http://localhost:3000
```

## Authentication
All endpoints require valid session tokens or wallet signatures.

---

## Session Management

### Create Session
Creates a new ephemeral vault session.

**Endpoint**: `POST /session/create`

**Request Body**:
```json
{
  "user_wallet": "7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
  "session_duration": 3600,
  "approved_amount": 1000000000,
  "spending_limit": 500000000,
  "device_fingerprint": "abc123...",
  "ip_address": "192.168.1.1"
}
```

**Response**:
```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440000",
  "ephemeral_wallet": "9xQeWvG816bUx9EPjHmaT23yvVM2ZWbrrpZb9PusVFin",
  "vault_address": "5xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
  "session_expiry": "2024-01-15T12:00:00Z"
}
```

**Status Codes**:
- `200 OK`: Session created successfully
- `400 Bad Request`: Invalid parameters
- `500 Internal Server Error`: Server error

---

### Approve Delegation
Approves ephemeral wallet to trade on behalf of parent wallet.

**Endpoint**: `POST /session/approve`

**Request Body**:
```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440000",
  "signature": "base58_encoded_signature"
}
```

**Response**:
```json
{
  "success": true,
  "message": "Delegation approved"
}
```

---

### Get Session Status
Retrieves current session information and vault balance.

**Endpoint**: `GET /session/status?session_id={uuid}`

**Query Parameters**:
- `session_id` (required): UUID of the session

**Response**:
```json
{
  "session": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "user_wallet": "7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
    "ephemeral_wallet": "9xQeWvG816bUx9EPjHmaT23yvVM2ZWbrrpZb9PusVFin",
    "vault_address": "5xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
    "session_start": "2024-01-15T11:00:00Z",
    "session_expiry": "2024-01-15T12:00:00Z",
    "last_activity": "2024-01-15T11:30:00Z",
    "is_active": true
  },
  "vault_balance": 950000000,
  "spending_limit": 500000000,
  "used_amount": 50000000,
  "time_remaining": 1800
}
```

---

### Trigger Deposit
Initiates an auto-deposit to the vault.

**Endpoint**: `POST /session/deposit`

**Request Body**:
```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440000",
  "amount": 100000000
}
```

**Response**:
```json
{
  "success": true,
  "amount": 100000000,
  "vault_address": "5xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU"
}
```

---

### Revoke Session
Revokes delegation and returns funds to parent wallet.

**Endpoint**: `DELETE /session/revoke?session_id={uuid}`

**Query Parameters**:
- `session_id` (required): UUID of the session

**Response**:
```json
{
  "success": true,
  "message": "Session revoked"
}
```

---

### Refresh Session
Extends session duration.

**Endpoint**: `POST /session/refresh`

**Request Body**:
```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440000",
  "extension_seconds": 3600
}
```

**Response**:
```json
{
  "success": true,
  "new_expiry": "2024-01-15T13:00:00Z"
}
```

---

### Update Spending Limit
Modifies vault spending limit.

**Endpoint**: `POST /session/limit`

**Request Body**:
```json
{
  "vault_address": "5xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
  "new_limit": 750000000
}
```

**Response**:
```json
{
  "success": true,
  "new_limit": 750000000
}
```

---

## Vault Management

### Create Hierarchical Vault
Creates a child vault from a parent vault.

**Endpoint**: `POST /vault/hierarchy`

**Request Body**:
```json
{
  "parent_vault": "5xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
  "approved_amount": 250000000
}
```

**Response**:
```json
{
  "success": true,
  "parent_vault": "5xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
  "approved_amount": 250000000,
  "message": "Hierarchical vault creation initiated"
}
```

---

### Get Vault Analytics
Retrieves vault statistics and metrics.

**Endpoint**: `GET /vault/analytics?vault_address={address}`

**Query Parameters**:
- `vault_address` (required): Solana address of the vault

**Response**:
```json
{
  "vault_address": "5xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
  "total_trades": 150,
  "total_volume": 5000000000,
  "total_fees": 25000000
}
```

---

## System

### Health Check
Returns system health and metrics.

**Endpoint**: `GET /health`

**Response**:
```json
{
  "status": "healthy",
  "active_sessions": 342,
  "platform_metrics": {
    "total_volume": 50000000000,
    "total_fees": 250000000
  }
}
```

---

## WebSocket

### Connect
Establishes WebSocket connection for real-time updates.

**Endpoint**: `GET /ws`

**Protocol**: WebSocket

**Messages Received**:

```json
{
  "type": "session_update",
  "active_sessions": 342,
  "timestamp": "2024-01-15T11:30:00Z"
}
```

```json
{
  "type": "balance_change",
  "session_id": "550e8400-e29b-41d4-a716-446655440000",
  "new_balance": 900000000,
  "timestamp": "2024-01-15T11:30:00Z"
}
```

```json
{
  "type": "expiry_warning",
  "session_id": "550e8400-e29b-41d4-a716-446655440000",
  "time_remaining": 300,
  "timestamp": "2024-01-15T11:55:00Z"
}
```

**Messages Sent**:

```json
{
  "type": "ping"
}
```

**Response**:
```json
{
  "type": "pong"
}
```

---

## Error Responses

All endpoints may return error responses in the following format:

```json
{
  "error": "Error message description",
  "code": "ERROR_CODE"
}
```

**Common Error Codes**:
- `INVALID_SESSION`: Session not found or expired
- `UNAUTHORIZED`: Invalid authentication
- `INSUFFICIENT_FUNDS`: Vault balance too low
- `SPENDING_LIMIT_EXCEEDED`: Transaction exceeds spending limit
- `RATE_LIMIT_EXCEEDED`: Too many requests
- `INTERNAL_ERROR`: Server error

---

## Rate Limits

- Session creation: 10 requests per minute per IP
- General API: 100 requests per minute per user
- WebSocket: 1 connection per session

---

## Best Practices

1. **Session Management**
   - Always check session status before operations
   - Refresh sessions proactively before expiry
   - Revoke sessions when done trading

2. **Error Handling**
   - Implement exponential backoff for retries
   - Handle rate limit errors gracefully
   - Log all errors for debugging

3. **Security**
   - Never expose ephemeral private keys
   - Validate all signatures
   - Use HTTPS in production
   - Implement request signing

4. **Performance**
   - Use WebSocket for real-time updates
   - Cache session status locally
   - Batch operations when possible

5. **Monitoring**
   - Track session usage
   - Monitor spending patterns
   - Set up alerts for anomalies
