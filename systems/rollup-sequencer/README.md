# rollup-sequencer

In-memory transaction sequencing with contiguous batches and state roots.

## Structure

- `src/sequencer.rs`
- `src/tests.rs`
- `src/types.rs`

## Run

```bash
cargo test -p rollup-sequencer
cargo clippy -p rollup-sequencer --all-targets -- -D warnings
```

Heavy hardware, model, or live-network capabilities stay behind explicit Cargo features when available.
