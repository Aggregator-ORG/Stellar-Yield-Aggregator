# Contributing to Stellar Yield Aggregator

## Prerequisites

- [Rust](https://rustup.rs/) stable (1.74+)
- [Soroban CLI](https://soroban.stellar.org/docs/getting-started/setup) (`cargo install --locked soroban-cli`)
- `wasm32-unknown-unknown` target: `rustup target add wasm32-unknown-unknown`

## Getting Started

```bash
git clone https://github.com/Aggregator-ORG/Stellar-Yield-Aggregator
cd Stellar-Yield-Aggregator
cargo build
cargo test --all
```

## Project Layout

| Path | Purpose |
|------|---------|
| `contracts/aggregator/` | Yield routing logic — pool selection, rebalancing |
| `contracts/vault/` | User deposits, share minting/burning |
| `sdk/` | Typed client helpers for tests and off-chain scripts |

## How to Contribute

1. Find an issue labeled `good first issue`
2. Comment on it before starting
3. Fork and branch — e.g. `feat/vault-deposit` or `fix/aggregator-rebalance`
4. Write tests — all new logic needs tests
5. Open a PR — link the issue with `Closes #<number>`

## Code Style

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
```

Both must pass before a PR is merged.

## Questions?

Open a [GitHub Discussion](https://github.com/Aggregator-ORG/Stellar-Yield-Aggregator/discussions).
