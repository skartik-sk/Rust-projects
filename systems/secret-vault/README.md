# secret-vault

Zeroized secret handling with redacted records and a mock hardware backend boundary.

## Structure

- `src/backend.rs`
- `src/error.rs`
- `src/record.rs`
- `src/secret.rs`
- `src/tests.rs`

## Run

```bash
cargo test -p secret-vault
cargo clippy -p secret-vault --all-targets -- -D warnings
```

Heavy hardware, model, or live-network capabilities stay behind explicit Cargo features when available.
