# gpu-zkp-aggregator

Proof aggregation abstraction with deterministic CPU fallback and GPU feature boundary.

## Structure

- `src/aggregator.rs`
- `src/backend.rs`
- `src/digest.rs`
- `src/tests.rs`
- `src/types.rs`

## Run

```bash
cargo test -p gpu-zkp-aggregator
cargo clippy -p gpu-zkp-aggregator --all-targets -- -D warnings
```

Heavy hardware, model, or live-network capabilities stay behind explicit Cargo features when available.
