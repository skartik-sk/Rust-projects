# direct-storage

Aligned buffers and checksummed append-log storage with direct-I/O feature boundary.

## Structure

- `src/buffer.rs`
- `src/error.rs`
- `src/log.rs`
- `src/platform.rs`
- `src/record.rs`
- `src/tests.rs`

## Run

```bash
cargo test -p direct-storage
cargo clippy -p direct-storage --all-targets -- -D warnings
```

Heavy hardware, model, or live-network capabilities stay behind explicit Cargo features when available.
