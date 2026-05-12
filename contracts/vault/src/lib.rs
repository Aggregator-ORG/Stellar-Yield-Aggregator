//! Vault contract — holds user stablecoin deposits and tracks share balances.
//!
//! Users deposit a supported stablecoin (e.g. USDC) and receive vault shares
//! proportional to their deposit. Shares appreciate as yield is harvested and
//! reinvested by the aggregator.
//!
//! # Roles
//! - **User** — deposits and withdraws stablecoins
//! - **Aggregator** — the only address authorised to call `rebalance`

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env};

// ---------------------------------------------------------------------------
// Storage keys
// ---------------------------------------------------------------------------

#[contracttype]
pub enum DataKey {
    TotalShares,
    Shares(Address),
    Token,
    Aggregator,
}

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

#[contracttype]
#[derive(Copy, Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum VaultError {
    NotInitialized = 1,
    AlreadyInitialized = 2,
    Unauthorized = 3,
    ZeroAmount = 4,
    InsufficientShares = 5,
}

// ---------------------------------------------------------------------------
// Contract
// ---------------------------------------------------------------------------

#[contract]
pub struct VaultContract;

#[contractimpl]
impl VaultContract {
    /// Initialises the vault with the stablecoin token and aggregator addresses.
    pub fn initialize(env: Env, token: Address, aggregator: Address) {
        if env.storage().instance().has(&DataKey::Token) {
            panic!("already initialized");
        }
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage()
            .instance()
            .set(&DataKey::Aggregator, &aggregator);
        env.storage().instance().set(&DataKey::TotalShares, &0i128);
    }

    /// Deposits `amount` of the stablecoin and mints shares to `depositor`.
    ///
    /// Shares minted = (amount / total_assets) * total_shares.
    /// On first deposit, shares minted = amount (1:1).
    pub fn deposit(env: Env, depositor: Address, amount: i128) -> i128 {
        depositor.require_auth();
        assert!(amount > 0, "amount must be positive");

        let token_id: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let token = token::Client::new(&env, &token_id);

        // Pull tokens from depositor into the vault
        token.transfer_from(
            &env.current_contract_address(),
            &depositor,
            &env.current_contract_address(),
            &amount,
        );

        // Calculate shares to mint
        let total_shares: i128 = env
            .storage()
            .instance()
            .get(&DataKey::TotalShares)
            .unwrap_or(0);
        let total_assets = token.balance(&env.current_contract_address());

        let shares = if total_shares == 0 {
            amount // first deposit: 1:1
        } else {
            // shares = amount * total_shares / (total_assets - amount)
            // total_assets already includes the deposited amount
            let prior_assets = total_assets - amount;
            if prior_assets == 0 {
                amount
            } else {
                amount * total_shares / prior_assets
            }
        };

        // Update balances
        let current: i128 = env
            .storage()
            .instance()
            .get(&DataKey::Shares(depositor.clone()))
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&DataKey::Shares(depositor), &(current + shares));
        env.storage()
            .instance()
            .set(&DataKey::TotalShares, &(total_shares + shares));

        shares
    }

    /// Burns `shares` from `withdrawer` and returns the underlying stablecoin amount.
    pub fn withdraw(env: Env, withdrawer: Address, shares: i128) -> i128 {
        withdrawer.require_auth();
        assert!(shares > 0, "shares must be positive");

        let current: i128 = env
            .storage()
            .instance()
            .get(&DataKey::Shares(withdrawer.clone()))
            .unwrap_or(0);
        assert!(current >= shares, "insufficient shares");

        let token_id: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let token = token::Client::new(&env, &token_id);

        let total_shares: i128 = env.storage().instance().get(&DataKey::TotalShares).unwrap();
        let total_assets = token.balance(&env.current_contract_address());

        // amount = shares * total_assets / total_shares
        let amount = shares * total_assets / total_shares;

        // Burn shares
        env.storage()
            .instance()
            .set(&DataKey::Shares(withdrawer.clone()), &(current - shares));
        env.storage()
            .instance()
            .set(&DataKey::TotalShares, &(total_shares - shares));

        // Transfer tokens back to withdrawer
        token.transfer(&env.current_contract_address(), &withdrawer, &amount);

        amount
    }

    /// Returns the share balance of `account`.
    pub fn balance(env: Env, account: Address) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::Shares(account))
            .unwrap_or(0)
    }

    /// Returns total shares outstanding.
    pub fn total_shares(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::TotalShares)
            .unwrap_or(0)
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
        let user = Address::generate(&env);

        // Deploy a Stellar asset contract (SAC) as the stablecoin
        let sac = env.register_stellar_asset_contract_v2(admin.clone());
        let token_id = sac.address().clone();
        let token_admin = token::StellarAssetClient::new(&env, &token_id);
        token_admin.mint(&user, &10_000i128);

        // Deploy vault
        let vault_id = env.register_contract(None, VaultContract);
        let vault = VaultContractClient::new(&env, &vault_id);
        vault.initialize(&token_id, &admin);

        // Approve vault to pull tokens from user
        let token = token::Client::new(&env, &token_id);
        token.approve(&user, &vault_id, &10_000i128, &200u32);

        (env, vault_id, token_id, user)
    }

    #[test]
    fn test_deposit_mints_shares() {
        let (env, vault_id, _token_id, user) = setup();
        let vault = VaultContractClient::new(&env, &vault_id);

        let shares = vault.deposit(&user, &1_000i128);
        assert_eq!(shares, 1_000); // first deposit: 1:1
        assert_eq!(vault.balance(&user), 1_000);
        assert_eq!(vault.total_shares(), 1_000);
    }

    #[test]
    fn test_withdraw_returns_tokens() {
        let (env, vault_id, token_id, user) = setup();
        let vault = VaultContractClient::new(&env, &vault_id);
        let token = token::Client::new(&env, &token_id);

        vault.deposit(&user, &1_000i128);
        let returned = vault.withdraw(&user, &500i128);

        assert_eq!(returned, 500);
        assert_eq!(vault.balance(&user), 500);
        assert_eq!(token.balance(&user), 9_500); // 10_000 - 1_000 + 500
    }
}
