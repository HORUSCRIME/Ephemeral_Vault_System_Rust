use anyhow::Result;
use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    signature::{Keypair, Signature},
    transaction::Transaction,
};
use std::time::Duration;

pub struct TransactionSigner {
    rpc_client: RpcClient,
    max_retries: u32,
}

impl TransactionSigner {
    pub fn new() -> Self {
        let rpc_url = std::env::var("SOLANA_RPC_URL")
            .unwrap_or_else(|_| "https://api.devnet.solana.com".to_string());
        
        Self {
            rpc_client: RpcClient::new_with_commitment(rpc_url, CommitmentConfig::confirmed()),
            max_retries: 3,
        }
    }

    pub async fn sign_and_send_transaction(
        &self,
        transaction: &mut Transaction,
        signers: &[&Keypair],
    ) -> Result<Signature> {
        let recent_blockhash = self.rpc_client.get_latest_blockhash()?;
        transaction.sign(signers, recent_blockhash);

        for attempt in 0..self.max_retries {
            match self.rpc_client.send_and_confirm_transaction(transaction) {
                Ok(signature) => {
                    tracing::info!("Transaction confirmed: {}", signature);
                    return Ok(signature);
                }
                Err(e) => {
                    tracing::warn!("Transaction attempt {} failed: {}", attempt + 1, e);
                    if attempt < self.max_retries - 1 {
                        tokio::time::sleep(Duration::from_millis(500 * (attempt as u64 + 1))).await;
                    } else {
                        return Err(e.into());
                    }
                }
            }
        }

        anyhow::bail!("Transaction failed after {} retries", self.max_retries)
    }

    pub fn estimate_priority_fee(&self, compute_units: u32) -> u64 {
        let base_fee = 1000u64;
        let cu_price = 10u64;
        base_fee + (compute_units as u64 * cu_price / 1_000_000)
    }

    pub async fn confirm_transaction(&self, signature: &Signature) -> Result<bool> {
        for _ in 0..30 {
            match self.rpc_client.confirm_transaction(signature) {
                Ok(confirmed) => return Ok(confirmed),
                Err(_) => tokio::time::sleep(Duration::from_secs(2)).await,
            }
        }
        Ok(false)
    }
}

impl Default for TransactionSigner {
    fn default() -> Self {
        Self::new()
    }
}
