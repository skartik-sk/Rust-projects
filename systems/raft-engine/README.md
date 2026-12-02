# raft-engine

Raft role, voting, append, conflict, and commit-index primitives.

## Structure

- `src/node.rs`
- `src/tests.rs`
- `src/types.rs`

## Run

```bash
cargo test -p raft-engine
cargo clippy -p raft-engine --all-targets -- -D warnings
```

Heavy hardware, model, or live-network capabilities stay behind explicit Cargo features when available.
