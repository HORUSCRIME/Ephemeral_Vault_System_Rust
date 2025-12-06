use anyhow::Result;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct AnomalyMetrics {
    pub request_count: u32,
    pub failed_attempts: u32,
    pub total_spent: u64,
    pub last_activity: i64,
}

pub struct AnomalyDetector {
    metrics: Arc<Mutex<HashMap<String, AnomalyMetrics>>>,
    thresholds: AnomalyThresholds,
}

#[derive(Debug, Clone)]
pub struct AnomalyThresholds {
    pub max_requests_per_minute: u32,
    pub max_failed_attempts: u32,
    pub unusual_spending_multiplier: f64,
}

impl Default for AnomalyThresholds {
    fn default() -> Self {
        Self {
            max_requests_per_minute: 100,
            max_failed_attempts: 5,
            unusual_spending_multiplier: 3.0,
        }
    }
}

impl AnomalyDetector {
    pub fn new() -> Self {
        Self {
            metrics: Arc::new(Mutex::new(HashMap::new())),
            thresholds: AnomalyThresholds::default(),
        }
    }

    pub fn record_request(&self, user: &str) -> Result<()> {
        let mut metrics = self.metrics.lock().unwrap();
        let entry = metrics.entry(user.to_string()).or_insert(AnomalyMetrics {
            request_count: 0,
            failed_attempts: 0,
            total_spent: 0,
            last_activity: chrono::Utc::now().timestamp(),
        });
        
        entry.request_count += 1;
        entry.last_activity = chrono::Utc::now().timestamp();
        
        Ok(())
    }

    pub fn record_failed_attempt(&self, user: &str) -> Result<()> {
        let mut metrics = self.metrics.lock().unwrap();
        let entry = metrics.entry(user.to_string()).or_insert(AnomalyMetrics {
            request_count: 0,
            failed_attempts: 0,
            total_spent: 0,
            last_activity: chrono::Utc::now().timestamp(),
        });
        
        entry.failed_attempts += 1;
        
        Ok(())
    }

    pub fn record_spending(&self, user: &str, amount: u64) -> Result<()> {
        let mut metrics = self.metrics.lock().unwrap();
        let entry = metrics.entry(user.to_string()).or_insert(AnomalyMetrics {
            request_count: 0,
            failed_attempts: 0,
            total_spent: 0,
            last_activity: chrono::Utc::now().timestamp(),
        });
        
        entry.total_spent += amount;
        
        Ok(())
    }

    pub fn check_anomalies(&self, user: &str) -> Vec<String> {
        let metrics = self.metrics.lock().unwrap();
        let mut anomalies = Vec::new();
        
        if let Some(entry) = metrics.get(user) {
            if entry.request_count > self.thresholds.max_requests_per_minute {
                anomalies.push(format!("High request rate: {} requests", entry.request_count));
            }
            
            if entry.failed_attempts > self.thresholds.max_failed_attempts {
                anomalies.push(format!("Multiple failed attempts: {}", entry.failed_attempts));
            }
        }
        
        anomalies
    }

    pub fn reset_metrics(&self, user: &str) {
        let mut metrics = self.metrics.lock().unwrap();
        metrics.remove(user);
    }
}

impl Default for AnomalyDetector {
    fn default() -> Self {
        Self::new()
    }
}
