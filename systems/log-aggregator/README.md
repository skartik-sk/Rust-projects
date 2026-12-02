# log-aggregator

Memory-mapped Rayon log scanner with byte-safe matching and key=value analytics.

## Structure

- `src/chunks.rs`
- `src/error.rs`
- `src/fields.rs`
- `src/mmap.rs`
- `src/scanner.rs`
- `src/tests.rs`

## Run

```bash
cargo test -p log-aggregator
cargo clippy -p log-aggregator --all-targets -- -D warnings
```

Heavy hardware, model, or live-network capabilities stay behind explicit Cargo features when available.
