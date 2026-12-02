# clob-engine

Deterministic central limit order book with price-time matching and cancellations.

## Structure

- `src/book.rs`
- `src/matching.rs`
- `src/tests.rs`
- `src/types.rs`

## Run

```bash
cargo test -p clob-engine
cargo clippy -p clob-engine --all-targets -- -D warnings
```

Heavy hardware, model, or live-network capabilities stay behind explicit Cargo features when available.
