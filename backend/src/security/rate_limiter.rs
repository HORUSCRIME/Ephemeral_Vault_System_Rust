use governor::{
    clock::DefaultClock,
    state::{InMemoryState, NotKeyed},
    Quota, RateLimiter as GovernorRateLimiter,
};
use std::num::NonZeroU32;

pub struct RateLimiter {
    limiter: GovernorRateLimiter<NotKeyed, InMemoryState, DefaultClock>,
}

impl RateLimiter {
    pub fn new(requests_per_second: u32) -> Self {
        let quota = Quota::per_second(NonZeroU32::new(requests_per_second).unwrap());
        let limiter = GovernorRateLimiter::direct(quota);
        
        Self { limiter }
    }

    pub fn check(&self) -> bool {
        self.limiter.check().is_ok()
    }

    pub async fn wait(&self) {
        while self.limiter.check().is_err() {
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new(10)
    }
}
