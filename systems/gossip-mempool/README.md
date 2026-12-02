# gossip-mempool

Binary TCP-style frame protocol, peer IDs, routing table, and mempool dedupe.

## Structure

- `src/error.rs`
- `src/frame.rs`
- `src/ids.rs`
- `src/mempool.rs`
- `src/routing.rs`
- `src/summary.rs`
- `src/tests.rs`
- `src/transaction.rs`

## Run

```bash
cargo test -p gossip-mempool
cargo clippy -p gossip-mempool --all-targets -- -D warnings
```

Heavy hardware, model, or live-network capabilities stay behind explicit Cargo features when available.
