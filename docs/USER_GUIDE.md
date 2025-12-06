# User Guide - Ephemeral Vault System

## Introduction

The Ephemeral Vault System allows you to trade on the dark pool DEX without signing every transaction. Instead, you create a temporary session with a spending limit, and the system handles transaction signing automatically.

## How It Works

### 1. Session-Based Trading

Instead of signing 100+ transactions manually, you:
1. Create one session (1 signature)
2. Approve delegation (1 signature)
3. Trade freely within limits (0 signatures)
4. Session expires or you revoke it

### 2. Your Control

You maintain full control:
- Set spending limits
- Set session duration
- Revoke access anytime
- Funds automatically return on expiry

### 3. Security

Your funds are protected by:
- Limited delegation (trading only, no withdrawals)
- Spending caps enforced on-chain
- Time-based session expiry
- Parent wallet can revoke anytime

---

## Getting Started

### Prerequisites

- Solana wallet (Phantom, Solflare, etc.)
- SOL for transaction fees
- Understanding of trading risks

### Step 1: Connect Wallet

1. Visit the trading platform
2. Click "Connect Wallet"
3. Select your wallet provider
4. Approve connection

### Step 2: Create Session

1. Click "Create Trading Session"
2. Set parameters:
   - **Session Duration**: How long the session lasts (e.g., 1 hour)
   - **Approved Amount**: Maximum SOL for fees (e.g., 0.1 SOL)
   - **Spending Limit**: Maximum trading volume (e.g., 1000 USDT)
3. Review and confirm
4. Sign transaction with your wallet

**What happens**:
- System generates temporary wallet
- Creates vault on Solana blockchain
- Encrypts and stores temporary keys
- Returns session details

### Step 3: Approve Delegation

1. Review delegation details:
   - Temporary wallet address
   - Spending limit
   - Session expiry time
2. Click "Approve Delegation"
3. Sign transaction with your wallet

**What happens**:
- Your wallet grants trading permission to temporary wallet
- Delegation recorded on-chain
- Session becomes active

### Step 4: Deposit Fees

The system automatically deposits SOL for transaction fees, or you can manually trigger:

1. Click "Deposit Fees"
2. System calculates required amount
3. Confirm deposit
4. Sign transaction with your wallet

**What happens**:
- SOL transferred from your wallet to vault
- Vault balance updated
- Ready for trading

### Step 5: Trade

Now you can trade without signing each transaction:

1. Place orders as usual
2. System signs transactions automatically
3. Trades execute instantly
4. No wallet popups

**Monitoring**:
- View session status in dashboard
- Check remaining balance
- Monitor spending against limit
- See time until expiry

### Step 6: End Session

When done trading, you have two options:

**Option A: Manual Revoke**
1. Click "Revoke Session"
2. Confirm revocation
3. Sign transaction with your wallet
4. Remaining funds return to your wallet

**Option B: Automatic Expiry**
- Session expires after duration
- Funds automatically return
- Anyone can trigger cleanup (incentivized)

---

## Session Management

### Checking Session Status

View your active session:
- **Vault Balance**: Remaining SOL for fees
- **Spending Used**: Amount traded so far
- **Spending Remaining**: Available trading capacity
- **Time Remaining**: Until session expires
- **Last Activity**: Most recent trade

### Extending Session

If you need more time:
1. Click "Extend Session"
2. Choose extension duration
3. Confirm and sign

**Note**: Cannot extend beyond maximum duration (7 days)

### Updating Spending Limit

If you need higher limits:
1. Click "Update Limit"
2. Enter new limit
3. Confirm and sign

**Note**: New limit must be higher than current usage

### Multiple Sessions

You can have multiple sessions:
- One per trading strategy
- Different spending limits
- Different durations
- Manage independently

---

## Advanced Features

### Hierarchical Vaults

Create sub-sessions from main session:

**Use Case**: Separate strategies with different limits

1. Create parent session (e.g., 1000 USDT limit)
2. Create child sessions:
   - Child A: 300 USDT for scalping
   - Child B: 500 USDT for swing trades
   - Child C: 200 USDT for testing

**Benefits**:
- Better risk management
- Strategy isolation
- Granular control

### Device Synchronization

Access your session from multiple devices:

1. Create session on desktop
2. Scan QR code with mobile
3. Session syncs across devices
4. Trade from anywhere

**Security**: Device fingerprinting ensures authorized devices only

### Spending Analytics

Track your trading performance:
- Total trades executed
- Total volume traded
- Total fees paid
- Average trade size
- Session efficiency

---

## Best Practices

### Security

1. **Use Reasonable Limits**
   - Don't approve more than you plan to trade
   - Start with lower limits, increase if needed

2. **Monitor Sessions**
   - Check session status regularly
   - Review spending patterns
   - Watch for unusual activity

3. **Revoke When Done**
   - Don't leave sessions active unnecessarily
   - Revoke immediately after trading
   - Recover unused funds

4. **Secure Your Device**
   - Use trusted devices only
   - Keep software updated
   - Use antivirus protection

### Performance

1. **Optimal Session Duration**
   - Match your trading timeframe
   - Too short: Frequent renewals
   - Too long: Unnecessary exposure

2. **Appropriate Deposits**
   - Deposit enough for expected trades
   - Avoid over-depositing
   - System suggests optimal amount

3. **Spending Limits**
   - Set realistic limits
   - Consider market volatility
   - Leave buffer for unexpected opportunities

### Cost Management

1. **Fee Estimation**
   - System estimates fees before deposit
   - Typical trade: 0.000005 SOL
   - 100 trades: ~0.0005 SOL

2. **Minimize Deposits**
   - Only deposit what you need
   - Unused funds return automatically
   - No penalty for early revocation

---

## Troubleshooting

### Session Won't Create

**Problem**: Error creating session

**Solutions**:
- Check wallet connection
- Ensure sufficient SOL balance
- Verify network connection
- Try refreshing page

### Delegation Fails

**Problem**: Cannot approve delegation

**Solutions**:
- Confirm you're using parent wallet
- Check transaction signature
- Verify session is active
- Contact support if persists

### Trades Not Executing

**Problem**: Orders not filling

**Solutions**:
- Check vault balance (may need deposit)
- Verify spending limit not exceeded
- Confirm session not expired
- Check market conditions

### Session Expired

**Problem**: Session expired during trading

**Solutions**:
- Create new session
- Or extend before expiry (proactive)
- Set longer duration next time

### Funds Not Returned

**Problem**: Funds didn't return after revocation

**Solutions**:
- Check transaction status on explorer
- Wait for blockchain confirmation (30-60 seconds)
- Trigger manual cleanup if needed
- Contact support if delayed

---

## Safety & Warnings

### Important Reminders

⚠️ **Never Share**:
- Your wallet seed phrase
- Your wallet private key
- Session credentials

⚠️ **Always Verify**:
- Contract addresses
- Transaction details
- Spending limits
- Session parameters

⚠️ **Be Aware**:
- Trading involves risk
- Spending limits are maximums, not guarantees
- Market conditions can change rapidly
- System cannot prevent trading losses

### Emergency Procedures

**If You Suspect Compromise**:
1. Revoke session immediately
2. Disconnect wallet
3. Check transaction history
4. Contact support
5. Consider new wallet if needed

**If System Unavailable**:
1. Sessions expire automatically
2. Funds return to parent wallet
3. No action required from you
4. Check status page for updates

---

## Support

### Getting Help

**Documentation**:
- Architecture: Technical system design
- API Reference: Developer documentation
- Security: Security analysis
- Deployment: Setup instructions

**Contact**:
- Email: support@goquant.io
- Discord: [Community link]
- Twitter: @GoQuant
- Status: status.goquant.io

**Response Times**:
- Critical issues: 1 hour
- General support: 24 hours
- Feature requests: 48 hours

### Reporting Issues

When reporting problems, include:
1. Session ID
2. Wallet address (public key only)
3. Error message
4. Steps to reproduce
5. Screenshots if applicable

---

## FAQ

**Q: How much does it cost?**
A: Only Solana transaction fees (~0.000005 SOL per trade). No platform fees for session management.

**Q: What happens if I lose internet connection?**
A: Session remains active. Reconnect and continue trading. Session expires based on blockchain time, not your connection.

**Q: Can someone else use my session?**
A: No. Sessions are tied to your device fingerprint and IP address. Anomaly detection alerts on suspicious activity.

**Q: What if I want to withdraw funds?**
A: Ephemeral wallet cannot withdraw. Only your parent wallet can withdraw. This is a security feature.

**Q: How many trades can I make?**
A: Unlimited trades within your spending limit and session duration. System handles 100+ trades easily.

**Q: Can I cancel a trade?**
A: Yes, cancel orders as usual. Session only affects transaction signing, not order management.

**Q: What happens to unused fees?**
A: Automatically returned to your parent wallet when session ends. No fees lost.

**Q: Is my private key safe?**
A: Your parent wallet private key never leaves your wallet. Temporary keys are encrypted and automatically deleted.

---

## Glossary

**Parent Wallet**: Your main Solana wallet with full control

**Ephemeral Wallet**: Temporary wallet created for session

**Vault**: On-chain account holding session funds

**Delegation**: Permission granted to ephemeral wallet

**Spending Limit**: Maximum trading volume allowed

**Session Duration**: How long session remains active

**PDA**: Program Derived Address (Solana account type)

**Cleanup**: Process of closing expired vaults

---

## Updates & Changelog

### Version 1.0.0 (Current)
- Initial release
- Core session management
- Spending limits
- Hierarchical vaults
- Real-time monitoring

### Planned Features
- Multi-signature parent wallets
- Biometric authentication
- Advanced analytics
- Mobile app
- Cross-chain support

---

**Last Updated**: January 2024

**Version**: 1.0.0

**Feedback**: We welcome your feedback! Email feedback@goquant.io
