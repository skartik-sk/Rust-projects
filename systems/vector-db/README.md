# vector-db

Vector distance metrics and exact-search index with HNSW-ready configuration.

## Structure

- `src/distance.rs`
- `src/index.rs`
- `src/persistence.rs`
- `src/tests.rs`
- `src/types.rs`

## Run

```bash
cargo test -p vector-db
cargo clippy -p vector-db --all-targets -- -D warnings
```

Heavy hardware, model, or live-network capabilities stay behind explicit Cargo features when available.
