//! Typed client for the Vault contract.

use soroban_sdk::{Address, Env};

/// Typed client for interacting with the Vault contract.
pub struct VaultClient {
    pub env: Env,
    pub address: Address,
}

impl VaultClient {
    pub fn new(env: &Env, address: &Address) -> Self {
        Self {
            env: env.clone(),
            address: address.clone(),
        }
    }

    /// Deposits `amount` of stablecoin and returns shares minted.
    ///
    /// # TODO
    /// Invoke `vault.deposit(depositor, amount)` via `env.invoke_contract`.
    pub fn deposit(&self, depositor: &Address, amount: &i128) -> i128 {
        let _ = (depositor, amount);
        todo!("VaultClient::deposit: invoke vault contract")
    }

    /// Withdraws underlying stablecoin by burning `shares`.
    ///
    /// # TODO
    /// Invoke `vault.withdraw(withdrawer, shares)` via `env.invoke_contract`.
    pub fn withdraw(&self, withdrawer: &Address, shares: &i128) -> i128 {
        let _ = (withdrawer, shares);
        todo!("VaultClient::withdraw: invoke vault contract")
    }

    /// Returns the share balance of `account`.
    pub fn balance(&self, account: &Address) -> i128 {
        let _ = account;
        todo!("VaultClient::balance: invoke vault contract")
    }
}
