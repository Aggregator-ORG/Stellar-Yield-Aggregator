# Stellar Yield Aggregator

Automatically routes stablecoin deposits across Stellar liquidity pools to maximise yield.

People in high-inflation economies need reliable yield on dollar-denominated savings. This protocol lets users deposit a stablecoin (e.g. USDC) once and automatically earn the best available yield across Stellar's liquidity pools — without manually moving funds between pools.

## How It Works

1. User deposits USDC into the **Vault** contract and receives vault shares
2. The **Aggregator** contract monitors registered liquidity pools and their APYs
3. When a better yield is available, the aggregator rebalances — moving funds to the highest-APY pool
4. User withdraws by burning shares, receiving their original deposit plus accrued yield

## Status

🚧 **Early development.** Contract skeletons are in place. Contributions welcome — see [CONTRIBUTING.md](CONTRIBUTING.md).

## Project Structure

```
contracts/
  aggregator/     # Routes funds to highest-yield pool, manages rebalancing
  vault/          # Holds deposits, tracks user shares
sdk/              # Typed client helpers for off-chain scripts and tests
docs/
  architecture.md
  plan.md
```

## Quick Start

```bash
# Install Soroban CLI
cargo install --locked soroban-cli

# Build all contracts
cargo build --target wasm32-unknown-unknown --release

# Run tests
cargo test --all
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Issues are labeled by complexity.

## License

MIT
