# Build Plan

Ordered from most foundational to least critical.

---

## Phase 1 — Core Contracts ✅ Skeleton
*Contract structure, storage, and read-only functions in place.*

| # | Task | Status |
|---|------|--------|
| 1.1 | Vault: `initialize`, `balance`, `total_shares` | ✅ |
| 1.2 | Aggregator: `initialize`, `register_pool`, `get_pools` | ✅ |
| 1.3 | Workspace compiles, CI passing | ✅ |

---

## Phase 2 — Vault Logic
*Users can deposit and withdraw.*

| # | Task | File |
|---|------|------|
| 2.1 | `VaultContract::deposit` — transfer token, mint shares | `contracts/vault/src/lib.rs` |
| 2.2 | `VaultContract::withdraw` — burn shares, transfer token | `contracts/vault/src/lib.rs` |
| 2.3 | Tests: deposit → check shares, withdraw → check balance | `contracts/vault/src/lib.rs` |

**Milestone:** A user can deposit USDC and get shares back. Withdraw returns USDC.

---

## Phase 3 — Aggregator Logic
*Rebalancing works end-to-end.*

| # | Task | File |
|---|------|------|
| 3.1 | `AggregatorContract::update_apy` — update pool APY | `contracts/aggregator/src/lib.rs` |
| 3.2 | `AggregatorContract::rebalance` — select best pool, move funds | `contracts/aggregator/src/lib.rs` |
| 3.3 | Tests: register 2 pools, rebalance, assert active pool changed | `contracts/aggregator/src/lib.rs` |

**Milestone:** Aggregator selects the highest-APY pool and moves vault funds there.

---

## Phase 4 — SDK Clients
*Off-chain scripts and integration tests can use typed clients.*

| # | Task | File |
|---|------|------|
| 4.1 | `VaultClient::deposit`, `withdraw`, `balance` | `sdk/src/vault.rs` |
| 4.2 | `AggregatorClient::rebalance`, `register_pool` | `sdk/src/aggregator.rs` |
| 4.3 | Integration test using SDK clients end-to-end | `sdk/src/lib.rs` |

---

## Phase 5 — Polish & Deployment
*Production-ready.*

| # | Task | Notes |
|---|------|-------|
| 5.1 | Deployment scripts (`soroban contract deploy`) | Shell scripts in `scripts/` (gitignored) |
| 5.2 | Emergency pause on vault | Admin can halt deposits/withdrawals |
| 5.3 | Fee mechanism | Protocol takes a % of yield |
| 5.4 | Governance for pool registration | Replace admin with multisig or vote |

---

## Contributor Issue Map

```
Phase 1 → maintainer-led (done)
Phase 2 → open as complexity: medium issues  ← current
Phase 3 → open as complexity: medium / high issues
Phase 4 → open as complexity: medium issues
Phase 5 → open as complexity: high issues
```
