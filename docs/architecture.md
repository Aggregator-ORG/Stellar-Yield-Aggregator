# Architecture

## Problem

People in high-inflation economies need yield on dollar-denominated savings. Stellar has multiple liquidity pools offering different APYs, but users must manually move funds between them to chase the best rate. This protocol automates that.

---

## System Overview

```
User (browser / CLI)
  │  deposit(USDC, amount)  /  withdraw(shares)
  ▼
┌─────────────────────────────────┐
│         Vault Contract          │
│                                 │
│  - accepts USDC deposits        │
│  - mints shares (NAV model)     │
│  - burns shares on withdrawal   │
│  - holds all user funds         │
└────────────────┬────────────────┘
                 │  rebalance(new_pool)
                 ▼
┌─────────────────────────────────┐
│       Aggregator Contract       │
│                                 │
│  - maintains pool registry      │
│  - tracks APY per pool          │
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

---

## Contract Breakdown

### `contracts/vault`

| Function | Description | Status |
|----------|-------------|--------|
| `initialize(token, aggregator)` | One-time setup | ✅ |
| `deposit(depositor, amount)` | Mint shares, pull USDC in | ✅ |
| `withdraw(withdrawer, shares)` | Burn shares, push USDC out | ✅ |
| `balance(account)` | Share balance of account | ✅ |
| `total_shares()` | Total shares outstanding | ✅ |

**Storage keys:** `Token`, `Aggregator`, `TotalShares`, `Shares(Address)`

### `contracts/aggregator`

| Function | Description | Status |
|----------|-------------|--------|
| `initialize(admin, vault)` | One-time setup | ✅ |
| `register_pool(pool, apy_bps)` | Add pool to registry | ✅ |
| `get_pools()` | List all pools | ✅ |
| `update_apy(pool, apy_bps)` | Update pool APY estimate | ✅ |
| `rebalance()` | Move funds to highest-APY pool | 🔲 contributor issue |

**Storage keys:** `Admin`, `Vault`, `Pools`, `ActivePool`

### `sdk`

| Module | Description | Status |
|--------|-------------|--------|
| `VaultClient` | deposit, withdraw, balance | 🔲 contributor issue |
| `AggregatorClient` | rebalance, register_pool | 🔲 contributor issue |

---

## Share Pricing (NAV Model)

```
# Deposit
shares_minted = amount * total_shares / total_assets
# First deposit: shares_minted = amount (1:1)

# Withdrawal
amount_returned = shares * total_assets / total_shares
```

As yield accrues, `total_assets` grows while `total_shares` stays constant — each share is worth more over time.

---

## Versioned Roadmap

### v1 — Core Protocol (current)
**Goal:** Working deposit/withdraw with manual rebalancing.

- ✅ Vault: deposit, withdraw, share accounting
- ✅ Aggregator: pool registry, APY tracking
- 🔲 Aggregator: `rebalance` — select best pool, update active pool
- 🔲 SDK: typed clients for both contracts
- 🔲 Tests: full deposit → rebalance → withdraw integration test

### v2 — Automated Rebalancing
**Goal:** Rebalancing happens automatically without manual keeper calls.

- Cross-contract calls: aggregator instructs vault to move funds between pools
- Keeper bot (off-chain script) calls `rebalance` on a schedule
- Rebalance threshold: only rebalance if APY difference exceeds N basis points
- On-chain event emission for rebalance actions

### v3 — UI Dashboard
**Goal:** Non-technical users can deposit and track yield in a browser.

- React/TypeScript dashboard (`Aggregator-ORG/Stellar-Yield-Aggregator-UI`)
- Connect Freighter wallet
- Deposit / withdraw USDC
- Live APY display per pool
- User share balance and estimated USD value

### v4 — Governance & Fee Mechanism
**Goal:** Protocol is community-governed and self-sustaining.

- Protocol fee: N% of yield goes to a treasury address
- Governance: pool registration requires a vote (multisig or token-weighted)
- Emergency pause: admin can halt deposits/withdrawals
- Fee distribution to stakers

### v4+ — Advanced Features
**Goal:** Institutional-grade yield aggregation.

- Multi-asset support: USDC, EURC, other stablecoins
- Cross-protocol routing: route to Blend, Phoenix, or other Stellar DeFi protocols
- Yield history charts (requires off-chain indexer)
- Mobile-friendly UI
- Audit and mainnet deployment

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

No network required — all tests use `soroban-sdk`'s in-process test environment (`Env::default()`).
