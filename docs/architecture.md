# Architecture

## Problem

People in high-inflation economies need yield on dollar-denominated savings. Stellar has multiple liquidity pools offering different APYs, but users must manually move funds between them to chase the best rate. This protocol automates that.

## System Overview

```
User
  │  deposit(USDC, amount)
  ▼
┌─────────────────────────────────┐
│         Vault Contract          │
│                                 │
│  - accepts USDC deposits        │
│  - mints shares proportional    │
│    to deposit / total NAV       │
│  - burns shares on withdrawal   │
│  - holds all user funds         │
└────────────────┬────────────────┘
                 │  rebalance(new_pool)
                 ▼
┌─────────────────────────────────┐
│       Aggregator Contract       │
│                                 │
│  - maintains pool registry      │
│  - reads APY from each pool     │
│  - selects highest-yield pool   │
│  - instructs vault to move funds│
└────────────────┬────────────────┘
                 │  deposit / withdraw
                 ▼
┌─────────────────────────────────┐
│    Stellar Liquidity Pools      │
│    (AMM pools on Stellar DEX)   │
└─────────────────────────────────┘
```

## Contract Breakdown

### `contracts/vault`
Holds all user funds. Issues and burns shares. Only the aggregator can trigger rebalancing.

| Function | Description | Status |
|----------|-------------|--------|
| `initialize(token, aggregator)` | One-time setup | ✅ |
| `deposit(depositor, amount)` | Mint shares, transfer USDC in | 🔲 |
| `withdraw(withdrawer, shares)` | Burn shares, transfer USDC out | 🔲 |
| `balance(account)` | Returns share balance | ✅ |
| `total_shares()` | Returns total shares outstanding | ✅ |

**Storage:**

| Key | Type | Description |
|-----|------|-------------|
| `Token` | `Address` | USDC token contract |
| `Aggregator` | `Address` | Authorised aggregator |
| `TotalShares` | `i128` | Total shares outstanding |
| `Shares(Address)` | `i128` | Per-user share balance |

---

### `contracts/aggregator`
Manages pool registry and rebalancing logic. Admin-controlled.

| Function | Description | Status |
|----------|-------------|--------|
| `initialize(admin, vault)` | One-time setup | ✅ |
| `register_pool(pool, apy_bps)` | Add a pool to the registry | ✅ |
| `get_pools()` | List all registered pools | ✅ |
| `rebalance()` | Move funds to highest-APY pool | 🔲 |
| `update_apy(pool, apy_bps)` | Update a pool's APY estimate | 🔲 |

**Storage:**

| Key | Type | Description |
|-----|------|-------------|
| `Admin` | `Address` | Admin address |
| `Vault` | `Address` | Vault contract address |
| `Pools` | `Vec<PoolInfo>` | Registered pools with APY |
| `ActivePool` | `Address` | Currently active pool |

---

### `sdk`
Typed Rust client helpers for off-chain scripts and integration tests.

| Module | Description | Status |
|--------|-------------|--------|
| `sdk/src/vault.rs` | `VaultClient` — deposit, withdraw, balance | 🔲 |
| `sdk/src/aggregator.rs` | `AggregatorClient` — rebalance, register_pool | 🔲 |

---

## Share Pricing (NAV Model)

Shares use a Net Asset Value model:

```
shares_minted = (amount / total_assets) * total_shares

# First deposit: total_shares = 0, so shares_minted = amount (1:1)

withdrawal_amount = (shares / total_shares) * total_assets
```

As yield accrues in the active pool, `total_assets` grows while `total_shares` stays constant — so each share is worth more over time.

---

## Key Design Decisions

**Vault holds funds, aggregator routes them**
Separation of concerns: the vault is a simple accounting contract, the aggregator is the strategy layer. This makes each independently auditable.

**APY stored on-chain, updated by admin**
APY estimates are stored in the aggregator's pool registry and updated by the admin (or a keeper bot). This avoids oracle complexity in v1 while still enabling automated rebalancing.

**Shares as accounting units**
Users hold shares, not raw token amounts. This means yield accrues automatically — users don't need to claim or compound manually.

**Admin-gated pool registration**
Only the admin can add or remove pools. This prevents malicious pools from being registered. Future versions can add a governance mechanism.

---

## Configuration

| Variable | Description |
|----------|-------------|
| `SOROBAN_RPC_URL` | Soroban RPC endpoint |
| `SOROBAN_NETWORK_PASSPHRASE` | Network passphrase |
| `VAULT_CONTRACT_ID` | Deployed vault address |
| `AGGREGATOR_CONTRACT_ID` | Deployed aggregator address |
| `USDC_TOKEN_ID` | USDC token contract address |
| `ADMIN_SECRET_KEY` | Admin keypair (never commit) |

---

## Running Tests

```bash
cargo test --all
```

No network required — all tests use `soroban-sdk`'s in-process test environment.
