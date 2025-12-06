use anyhow::Result;

pub struct AutoDepositCalculator {
    base_fee: u64,
    priority_fee: u64,
}

impl AutoDepositCalculator {
    pub fn new() -> Self {
        Self {
            base_fee: 5000,
            priority_fee: 1000,
        }
    }

    pub fn calculate_deposit_amount(&self, estimated_trades: u32) -> u64 {
        let per_trade_cost = self.base_fee + self.priority_fee;
        let total = per_trade_cost * estimated_trades as u64;
        let buffer = (total as f64 * 0.2) as u64;
        total + buffer
    }

    pub fn estimate_trade_fee(&self) -> u64 {
        self.base_fee + self.priority_fee
    }

    pub fn should_top_up(&self, current_balance: u64, estimated_trades: u32) -> bool {
        let required = self.calculate_deposit_amount(estimated_trades);
        current_balance < required / 2
    }

    pub fn calculate_top_up_amount(&self, current_balance: u64, estimated_trades: u32) -> u64 {
        let required = self.calculate_deposit_amount(estimated_trades);
        if current_balance < required {
            required - current_balance
        } else {
            0
        }
    }

    pub fn validate_deposit(&self, amount: u64, approved_amount: u64, current_total: u64) -> Result<()> {
        if amount == 0 {
            anyhow::bail!("Deposit amount must be greater than 0");
        }
        
        if current_total + amount > approved_amount {
            anyhow::bail!("Deposit would exceed approved amount");
        }
        
        Ok(())
    }
}

impl Default for AutoDepositCalculator {
    fn default() -> Self {
        Self::new()
    }
}
