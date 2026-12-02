# wasm-runtime

Deterministic mock WASM sandbox boundary with gas and memory enforcement.

## Structure

- `src/config.rs`
- `src/error.rs`
- `src/features.rs`
- `src/imports.rs`
- `src/instruction.rs`
- `src/module.rs`
- `src/runtime.rs`
- `src/tests.rs`

## Run

```bash
cargo test -p wasm-runtime
cargo clippy -p wasm-runtime --all-targets -- -D warnings
```

Heavy hardware, model, or live-network capabilities stay behind explicit Cargo features when available.
