use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod ephemeral_vault {
    use super::*;

    pub fn create_ephemeral_vault(
        ctx: Context<CreateEphemeralVault>,
        session_duration: i64,
        approved_amount: u64,
        spending_limit: u64,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let clock = Clock::get()?;
        
        require!(session_duration > 0 && session_duration <= 86400 * 7, VaultError::InvalidSessionDuration);
        require!(approved_amount > 0, VaultError::InvalidAmount);
        
        vault.parent_wallet = ctx.accounts.parent.key();
        vault.ephemeral_wallet = Pubkey::default();
        vault.session_start = clock.unix_timestamp;
        vault.session_expiry = clock.unix_timestamp + session_duration;
        vault.last_activity = clock.unix_timestamp;
        vault.approved_amount = approved_amount;
        vault.spending_limit = spending_limit;
        vault.used_amount = 0;
        vault.available_amount = 0;
        vault.is_active = true;
        vault.is_delegated = false;
        vault.total_deposited = 0;
        vault.total_spent = 0;
        vault.bump = ctx.bumps.vault;
        vault.parent_vault = None;
        
        emit!(VaultCreated {
            parent: ctx.accounts.parent.key(),
            vault: ctx.accounts.vault.key(),
            approved_amount,
            spending_limit,
            session_expiry: vault.session_expiry,
            timestamp: clock.unix_timestamp,
        });
        
        Ok(())
    }

    pub fn approve_delegate(
        ctx: Context<ApproveDelegate>,
        ephemeral_wallet: Pubkey,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let delegation = &mut ctx.accounts.delegation;
        let clock = Clock::get()?;
        
        require!(vault.is_active, VaultError::VaultInactive);
        require!(clock.unix_timestamp < vault.session_expiry, VaultError::SessionExpired);
        require!(!vault.is_delegated, VaultError::AlreadyDelegated);
        
        vault.ephemeral_wallet = ephemeral_wallet;
        vault.is_delegated = true;
        vault.last_activity = clock.unix_timestamp;
        
        delegation.vault = ctx.accounts.vault.key();
        delegation.delegate = ephemeral_wallet;
        delegation.approved_at = clock.unix_timestamp;
        delegation.revoked_at = None;
        delegation.bump = ctx.bumps.delegation;
        
        emit!(DelegateApproved {
            vault: ctx.accounts.vault.key(),
            delegate: ephemeral_wallet,
            timestamp: clock.unix_timestamp,
        });
        
        Ok(())
    }

    pub fn auto_deposit_for_trade(
        ctx: Context<AutoDeposit>,
        amount: u64,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let clock = Clock::get()?;
        
        require!(vault.is_active, VaultError::VaultInactive);
        require!(clock.unix_timestamp < vault.session_expiry, VaultError::SessionExpired);
        require!(amount > 0, VaultError::InvalidAmount);
        
        let new_total = vault.total_deposited.checked_add(amount)
            .ok_or(VaultError::Overflow)?;
        require!(new_total <= vault.approved_amount, VaultError::ExceedsApprovedAmount);
        
        transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.parent.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                },
            ),
            amount,
        )?;
        
        vault.total_deposited = new_total;
        vault.available_amount = vault.available_amount.checked_add(amount)
            .ok_or(VaultError::Overflow)?;
        vault.last_activity = clock.unix_timestamp;
        
        emit!(DepositMade {
            vault: ctx.accounts.vault.key(),
            amount,
            total_deposited: vault.total_deposited,
            timestamp: clock.unix_timestamp,
        });
        
        Ok(())
    }

    pub fn execute_trade(
        ctx: Context<ExecuteTrade>,
        trade_amount: u64,
        fee_amount: u64,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let clock = Clock::get()?;
        
        require!(vault.is_active, VaultError::VaultInactive);
        require!(vault.is_delegated, VaultError::NotDelegated);
        require!(clock.unix_timestamp < vault.session_expiry, VaultError::SessionExpired);
        require!(
            ctx.accounts.ephemeral_signer.key() == vault.ephemeral_wallet,
            VaultError::UnauthorizedDelegate
        );
        
        let total_cost = trade_amount.checked_add(fee_amount)
            .ok_or(VaultError::Overflow)?;
        require!(vault.available_amount >= total_cost, VaultError::InsufficientFunds);
        
        let new_spent = vault.total_spent.checked_add(total_cost)
            .ok_or(VaultError::Overflow)?;
        require!(new_spent <= vault.spending_limit, VaultError::SpendingLimitExceeded);
        
        vault.available_amount = vault.available_amount.checked_sub(total_cost)
            .ok_or(VaultError::Underflow)?;
        vault.used_amount = vault.used_amount.checked_add(trade_amount)
            .ok_or(VaultError::Overflow)?;
        vault.total_spent = new_spent;
        vault.last_activity = clock.unix_timestamp;
        
        emit!(TradeExecuted {
            vault: ctx.accounts.vault.key(),
            ephemeral_wallet: vault.ephemeral_wallet,
            trade_amount,
            fee_amount,
            timestamp: clock.unix_timestamp,
        });
        
        Ok(())
    }

    pub fn revoke_access(ctx: Context<RevokeAccess>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let delegation = &mut ctx.accounts.delegation;
        let clock = Clock::get()?;
        
        require!(vault.is_active, VaultError::VaultInactive);
        
        let remaining = vault.available_amount;
        if remaining > 0 {
            **ctx.accounts.vault.to_account_info().try_borrow_mut_lamports()? -= remaining;
            **ctx.accounts.parent.to_account_info().try_borrow_mut_lamports()? += remaining;
        }
        
        vault.is_active = false;
        vault.is_delegated = false;
        vault.available_amount = 0;
        delegation.revoked_at = Some(clock.unix_timestamp);
        
        emit!(AccessRevoked {
            vault: ctx.accounts.vault.key(),
            returned_amount: remaining,
            timestamp: clock.unix_timestamp,
        });
        
        Ok(())
    }

    pub fn cleanup_vault(ctx: Context<CleanupVault>) -> Result<()> {
        let vault = &ctx.accounts.vault;
        let clock = Clock::get()?;
        
        require!(
            clock.unix_timestamp >= vault.session_expiry || !vault.is_active,
            VaultError::SessionNotExpired
        );
        
        let remaining = vault.available_amount;
        let cleanup_reward = 5000u64; // 0.000005 SOL reward
        
        if remaining > cleanup_reward {
            let return_amount = remaining - cleanup_reward;
            **ctx.accounts.vault.to_account_info().try_borrow_mut_lamports()? -= remaining;
            **ctx.accounts.parent.to_account_info().try_borrow_mut_lamports()? += return_amount;
            **ctx.accounts.cleanup_caller.to_account_info().try_borrow_mut_lamports()? += cleanup_reward;
        }
        
        emit!(VaultCleaned {
            vault: ctx.accounts.vault.key(),
            parent: vault.parent_wallet,
            returned_amount: remaining.saturating_sub(cleanup_reward),
            cleanup_reward,
            timestamp: clock.unix_timestamp,
        });
        
        Ok(())
    }

    pub fn create_hierarchical_vault(
        ctx: Context<CreateHierarchicalVault>,
        session_duration: i64,
        approved_amount: u64,
        spending_limit: u64,
    ) -> Result<()> {
        let parent_vault = &ctx.accounts.parent_vault;
        let child_vault = &mut ctx.accounts.child_vault;
        let clock = Clock::get()?;
        
        require!(parent_vault.is_active, VaultError::VaultInactive);
        require!(approved_amount <= parent_vault.available_amount, VaultError::InsufficientFunds);
        
        child_vault.parent_wallet = parent_vault.parent_wallet;
        child_vault.ephemeral_wallet = Pubkey::default();
        child_vault.session_start = clock.unix_timestamp;
        child_vault.session_expiry = clock.unix_timestamp + session_duration;
        child_vault.last_activity = clock.unix_timestamp;
        child_vault.approved_amount = approved_amount;
        child_vault.spending_limit = spending_limit;
        child_vault.used_amount = 0;
        child_vault.available_amount = 0;
        child_vault.is_active = true;
        child_vault.is_delegated = false;
        child_vault.total_deposited = 0;
        child_vault.total_spent = 0;
        child_vault.bump = ctx.bumps.child_vault;
        child_vault.parent_vault = Some(ctx.accounts.parent_vault.key());
        
        emit!(HierarchicalVaultCreated {
            parent_vault: ctx.accounts.parent_vault.key(),
            child_vault: ctx.accounts.child_vault.key(),
            approved_amount,
            timestamp: clock.unix_timestamp,
        });
        
        Ok(())
    }

    pub fn update_spending_limit(
        ctx: Context<UpdateSpendingLimit>,
        new_limit: u64,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let clock = Clock::get()?;
        
        require!(vault.is_active, VaultError::VaultInactive);
        require!(new_limit >= vault.total_spent, VaultError::InvalidSpendingLimit);
        
        vault.spending_limit = new_limit;
        vault.last_activity = clock.unix_timestamp;
        
        emit!(SpendingLimitUpdated {
            vault: ctx.accounts.vault.key(),
            new_limit,
            timestamp: clock.unix_timestamp,
        });
        
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateEphemeralVault<'info> {
    #[account(mut)]
    pub parent: Signer<'info>,
    
    #[account(
        init,
        payer = parent,
        space = 8 + EphemeralVault::INIT_SPACE,
        seeds = [b"vault", parent.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, EphemeralVault>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ApproveDelegate<'info> {
    #[account(mut)]
    pub parent: Signer<'info>,
    
    #[account(
        mut,
        seeds = [b"vault", parent.key().as_ref()],
        bump = vault.bump,
        constraint = vault.parent_wallet == parent.key() @ VaultError::Unauthorized
    )]
    pub vault: Account<'info, EphemeralVault>,
    
    #[account(
        init,
        payer = parent,
        space = 8 + VaultDelegation::INIT_SPACE,
        seeds = [b"delegation", vault.key().as_ref()],
        bump
    )]
    pub delegation: Account<'info, VaultDelegation>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AutoDeposit<'info> {
    #[account(mut)]
    pub parent: Signer<'info>,
    
    #[account(
        mut,
        seeds = [b"vault", parent.key().as_ref()],
        bump = vault.bump,
        constraint = vault.parent_wallet == parent.key() @ VaultError::Unauthorized
    )]
    pub vault: Account<'info, EphemeralVault>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ExecuteTrade<'info> {
    pub ephemeral_signer: Signer<'info>,
    
    #[account(
        mut,
        constraint = vault.is_delegated @ VaultError::NotDelegated,
        constraint = vault.ephemeral_wallet == ephemeral_signer.key() @ VaultError::UnauthorizedDelegate
    )]
    pub vault: Account<'info, EphemeralVault>,
}

#[derive(Accounts)]
pub struct RevokeAccess<'info> {
    #[account(mut)]
    pub parent: Signer<'info>,
    
    #[account(
        mut,
        seeds = [b"vault", parent.key().as_ref()],
        bump = vault.bump,
        constraint = vault.parent_wallet == parent.key() @ VaultError::Unauthorized
    )]
    pub vault: Account<'info, EphemeralVault>,
    
    #[account(
        mut,
        seeds = [b"delegation", vault.key().as_ref()],
        bump = delegation.bump
    )]
    pub delegation: Account<'info, VaultDelegation>,
}

#[derive(Accounts)]
pub struct CleanupVault<'info> {
    /// CHECK: Can be anyone
    #[account(mut)]
    pub cleanup_caller: AccountInfo<'info>,
    
    /// CHECK: Parent wallet to return funds
    #[account(mut)]
    pub parent: AccountInfo<'info>,
    
    #[account(
        mut,
        close = cleanup_caller,
        constraint = vault.parent_wallet == parent.key() @ VaultError::Unauthorized
    )]
    pub vault: Account<'info, EphemeralVault>,
}

#[derive(Accounts)]
pub struct CreateHierarchicalVault<'info> {
    #[account(mut)]
    pub parent: Signer<'info>,
    
    #[account(
        mut,
        constraint = parent_vault.parent_wallet == parent.key() @ VaultError::Unauthorized
    )]
    pub parent_vault: Account<'info, EphemeralVault>,
    
    #[account(
        init,
        payer = parent,
        space = 8 + EphemeralVault::INIT_SPACE,
        seeds = [b"child_vault", parent_vault.key().as_ref(), parent.key().as_ref()],
        bump
    )]
    pub child_vault: Account<'info, EphemeralVault>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateSpendingLimit<'info> {
    #[account(mut)]
    pub parent: Signer<'info>,
    
    #[account(
        mut,
        seeds = [b"vault", parent.key().as_ref()],
        bump = vault.bump,
        constraint = vault.parent_wallet == parent.key() @ VaultError::Unauthorized
    )]
    pub vault: Account<'info, EphemeralVault>,
}

#[account]
#[derive(InitSpace)]
pub struct EphemeralVault {
    pub parent_wallet: Pubkey,
    pub ephemeral_wallet: Pubkey,
    pub session_start: i64,
    pub session_expiry: i64,
    pub last_activity: i64,
    pub approved_amount: u64,
    pub spending_limit: u64,
    pub used_amount: u64,
    pub available_amount: u64,
    pub is_active: bool,
    pub is_delegated: bool,
    pub total_deposited: u64,
    pub total_spent: u64,
    pub bump: u8,
    #[max_len(0)]
    pub parent_vault: Option<Pubkey>,
}

#[account]
#[derive(InitSpace)]
pub struct VaultDelegation {
    pub vault: Pubkey,
    pub delegate: Pubkey,
    pub approved_at: i64,
    #[max_len(0)]
    pub revoked_at: Option<i64>,
    pub bump: u8,
}

#[event]
pub struct VaultCreated {
    pub parent: Pubkey,
    pub vault: Pubkey,
    pub approved_amount: u64,
    pub spending_limit: u64,
    pub session_expiry: i64,
    pub timestamp: i64,
}

#[event]
pub struct DelegateApproved {
    pub vault: Pubkey,
    pub delegate: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct DepositMade {
    pub vault: Pubkey,
    pub amount: u64,
    pub total_deposited: u64,
    pub timestamp: i64,
}

#[event]
pub struct TradeExecuted {
    pub vault: Pubkey,
    pub ephemeral_wallet: Pubkey,
    pub trade_amount: u64,
    pub fee_amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct AccessRevoked {
    pub vault: Pubkey,
    pub returned_amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct VaultCleaned {
    pub vault: Pubkey,
    pub parent: Pubkey,
    pub returned_amount: u64,
    pub cleanup_reward: u64,
    pub timestamp: i64,
}

#[event]
pub struct HierarchicalVaultCreated {
    pub parent_vault: Pubkey,
    pub child_vault: Pubkey,
    pub approved_amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct SpendingLimitUpdated {
    pub vault: Pubkey,
    pub new_limit: u64,
    pub timestamp: i64,
}

#[error_code]
pub enum VaultError {
    #[msg("Invalid session duration")]
    InvalidSessionDuration,
    #[msg("Invalid amount")]
    InvalidAmount,
    #[msg("Vault is inactive")]
    VaultInactive,
    #[msg("Session has expired")]
    SessionExpired,
    #[msg("Already delegated")]
    AlreadyDelegated,
    #[msg("Not delegated")]
    NotDelegated,
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Unauthorized delegate")]
    UnauthorizedDelegate,
    #[msg("Exceeds approved amount")]
    ExceedsApprovedAmount,
    #[msg("Insufficient funds")]
    InsufficientFunds,
    #[msg("Spending limit exceeded")]
    SpendingLimitExceeded,
    #[msg("Session not expired")]
    SessionNotExpired,
    #[msg("Overflow")]
    Overflow,
    #[msg("Underflow")]
    Underflow,
    #[msg("Invalid spending limit")]
    InvalidSpendingLimit,
}



