//! Typed client for the Aggregator contract.

use soroban_sdk::{Address, Env};

/// Typed client for interacting with the Aggregator contract.
pub struct AggregatorClient {
    pub env: Env,
    pub address: Address,
}

impl AggregatorClient {
    pub fn new(env: &Env, address: &Address) -> Self {
        Self {
            env: env.clone(),
            address: address.clone(),
        }
    }

    /// Triggers a rebalance — moves vault funds to the highest-APY pool.
    ///
    /// # TODO
    /// Invoke `aggregator.rebalance()` via `env.invoke_contract`.
    pub fn rebalance(&self) {
        todo!("AggregatorClient::rebalance: invoke aggregator contract")
    }

    /// Registers a new liquidity pool. Admin only.
    ///
    /// # TODO
    /// Invoke `aggregator.register_pool(pool, apy_bps)` via `env.invoke_contract`.
    pub fn register_pool(&self, pool: &Address, apy_bps: u32) {
        let _ = (pool, apy_bps);
        todo!("AggregatorClient::register_pool: invoke aggregator contract")
    }
}
