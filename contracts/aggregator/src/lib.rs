//! Aggregator contract — routes vault funds to the highest-yield Stellar liquidity pool.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, vec, Address, Env, Vec};

#[contracttype]
pub enum DataKey {
    Admin,
    Pools,
    Vault,
    ActivePool,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct PoolInfo {
    pub address: Address,
    pub apy_bps: u32,
}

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

    /// Updates the APY estimate for a registered pool. Admin only.
    pub fn update_apy(env: Env, pool: Address, apy_bps: u32) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let mut pools: Vec<PoolInfo> = env
            .storage()
            .instance()
            .get(&DataKey::Pools)
            .unwrap_or(vec![&env]);

        for i in 0..pools.len() {
            let mut p = pools.get(i).unwrap();
            if p.address == pool {
                p.apy_bps = apy_bps;
                pools.set(i, p);
                env.storage().instance().set(&DataKey::Pools, &pools);
                return;
            }
        }
        panic!("pool not found");
    }

    /// Selects the highest-APY pool and moves vault funds there.
    ///
    /// # TODO
    /// 1. Iterate registered pools, find the one with the highest `apy_bps`
    /// 2. If it differs from `ActivePool`, call vault to withdraw from current pool
    /// 3. Deposit into the new best pool and update `ActivePool`
    pub fn rebalance(env: Env) {
        let _ = env;
        todo!("AggregatorContract::rebalance: select best pool and move vault funds")
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Address, Env};

    fn setup() -> (Env, Address, Address, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let vault = Address::generate(&env);
        let contract_id = env.register_contract(None, AggregatorContract);
        let client = AggregatorContractClient::new(&env, &contract_id);
        client.initialize(&admin, &vault);
        (env, contract_id, admin, vault)
    }

    #[test]
    fn test_register_and_get_pools() {
        let (env, contract_id, _admin, _vault) = setup();
        let client = AggregatorContractClient::new(&env, &contract_id);
        let pool = Address::generate(&env);

        client.register_pool(&pool, &500u32);
        let pools = client.get_pools();
        assert_eq!(pools.len(), 1);
        assert_eq!(pools.get(0).unwrap().apy_bps, 500);
    }

    #[test]
    fn test_update_apy() {
        let (env, contract_id, _admin, _vault) = setup();
        let client = AggregatorContractClient::new(&env, &contract_id);
        let pool = Address::generate(&env);

        client.register_pool(&pool, &300u32);
        client.update_apy(&pool, &750u32);

        let pools = client.get_pools();
        assert_eq!(pools.get(0).unwrap().apy_bps, 750);
    }
}
