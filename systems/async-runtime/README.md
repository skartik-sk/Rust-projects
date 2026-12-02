# async-runtime

Small std-only executor with spawn, join handles, and block_on.

## Structure

- `src/join.rs`
- `src/runtime.rs`
- `src/task.rs`
- `src/tests.rs`

## Run

```bash
cargo test -p async-runtime
cargo clippy -p async-runtime --all-targets -- -D warnings
```

Heavy hardware, model, or live-network capabilities stay behind explicit Cargo features when available.
