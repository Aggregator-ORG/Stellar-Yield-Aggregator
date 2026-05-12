//! yield-aggregator-sdk — typed client helpers for the yield aggregator contracts.
//!
//! Provides ergonomic wrappers around the raw Soroban contract invocations so
//! off-chain scripts and integration tests don't need to deal with raw `Val` types.
//!
//! # Example
//! ```rust,ignore
//! use yield_aggregator_sdk::VaultClient;
//!
//! let client = VaultClient::new(&env, &vault_address);
//! let shares = client.deposit(&user, &1_000_000i128);
//! ```

pub mod aggregator;
pub mod vault;

pub use aggregator::AggregatorClient;
pub use vault::VaultClient;
