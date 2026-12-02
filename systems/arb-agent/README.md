# arb-agent

Dry-run mempool arbitrage pipeline with AMM two-hop detector and risk gate.

## Structure

- `src/detector.rs`
- `src/error.rs`
- `src/events.rs`
- `src/execution.rs`
- `src/market.rs`
- `src/pipeline.rs`
- `src/risk.rs`
- `src/tests.rs`

## Run

```bash
cargo test -p arb-agent
cargo clippy -p arb-agent --all-targets -- -D warnings
```

Heavy hardware, model, or live-network capabilities stay behind explicit Cargo features when available.
