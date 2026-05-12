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

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

// ---------------------------------------------------------------------------
// Storage keys
// ---------------------------------------------------------------------------

#[contracttype]
pub enum DataKey {
    /// Total shares outstanding.
    TotalShares,
    /// Share balance for a given user.
    Shares(Address),
    /// The stablecoin token contract address.
    Token,
    /// The authorised aggregator contract address.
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
    ///
    /// Must be called once before any other function.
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
    /// Shares minted = (amount / total_assets) * total_shares
    /// On first deposit, shares minted = amount (1:1).
    ///
    /// # TODO
    /// 1. Call `token.transfer_from(depositor, env.current_contract_address(), amount)`
    /// 2. Calculate shares using current NAV
    /// 3. Update `Shares(depositor)` and `TotalShares`
    pub fn deposit(env: Env, depositor: Address, amount: i128) -> i128 {
        depositor.require_auth();
        let _ = (env, amount);
        todo!("VaultContract::deposit: transfer token, calculate and mint shares")
    }

    /// Burns `shares` from `withdrawer` and returns the underlying stablecoin amount.
    ///
    /// # TODO
    /// 1. Verify withdrawer has sufficient shares
    /// 2. Calculate underlying amount = (shares / total_shares) * total_assets
    /// 3. Burn shares, transfer stablecoin back to withdrawer
    pub fn withdraw(env: Env, withdrawer: Address, shares: i128) -> i128 {
        withdrawer.require_auth();
        let _ = (env, shares);
        todo!("VaultContract::withdraw: burn shares, transfer underlying stablecoin")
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
