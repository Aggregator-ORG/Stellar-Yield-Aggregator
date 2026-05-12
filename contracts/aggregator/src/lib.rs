//! Aggregator contract — routes vault funds to the highest-yield Stellar liquidity pool.
//!
//! The aggregator reads APY estimates from registered pools, selects the best one,
//! and moves the vault's funds there. It is the only contract authorised to call
//! `vault.rebalance`.
//!
//! # Roles
//! - **Admin** — registers/removes pools, sets rebalance threshold
//! - **Keeper** — calls `rebalance` (can be automated via a cron job)

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, vec, Address, Env, Vec};

// ---------------------------------------------------------------------------
// Storage keys
// ---------------------------------------------------------------------------

#[contracttype]
pub enum DataKey {
    /// Admin address.
    Admin,
    /// Registered pool addresses.
    Pools,
    /// The vault contract address.
    Vault,
    /// Address of the currently active pool.
    ActivePool,
}

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

/// A registered liquidity pool with its last known APY (basis points, e.g. 500 = 5%).
#[contracttype]
#[derive(Clone, Debug)]
pub struct PoolInfo {
    pub address: Address,
    pub apy_bps: u32,
}

// ---------------------------------------------------------------------------
// Contract
// ---------------------------------------------------------------------------

#[contract]
pub struct AggregatorContract;

#[contractimpl]
impl AggregatorContract {
    /// Initialises the aggregator with the admin and vault addresses.
    pub fn initialize(env: Env, admin: Address, vault: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Vault, &vault);
        env.storage()
            .instance()
            .set(&DataKey::Pools, &Vec::<PoolInfo>::new(&env));
    }

    /// Registers a new liquidity pool. Admin only.
    pub fn register_pool(env: Env, pool: Address, apy_bps: u32) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let mut pools: Vec<PoolInfo> = env
            .storage()
            .instance()
            .get(&DataKey::Pools)
            .unwrap_or(vec![&env]);

        pools.push_back(PoolInfo {
            address: pool,
            apy_bps,
        });
        env.storage().instance().set(&DataKey::Pools, &pools);
    }

    /// Returns all registered pools.
    pub fn get_pools(env: Env) -> Vec<PoolInfo> {
        env.storage()
            .instance()
            .get(&DataKey::Pools)
            .unwrap_or(vec![&env])
    }

    /// Selects the highest-APY pool and moves vault funds there if it differs
    /// from the currently active pool.
    ///
    /// # TODO
    /// 1. Iterate registered pools, find the one with the highest `apy_bps`
    /// 2. If it differs from `ActivePool`, call vault to withdraw from current pool
    /// 3. Deposit into the new best pool
    /// 4. Update `ActivePool`
    pub fn rebalance(env: Env) {
        // TODO: select best pool and rebalance vault funds
        let _ = env;
        todo!("AggregatorContract::rebalance: select best pool and move vault funds")
    }

    /// Updates the APY estimate for a registered pool. Admin only.
    ///
    /// # TODO
    /// Find the pool by address in the `Pools` vec and update its `apy_bps`.
    pub fn update_apy(env: Env, pool: Address, apy_bps: u32) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        let _ = (pool, apy_bps);
        todo!("AggregatorContract::update_apy: find pool and update apy_bps")
    }
}
