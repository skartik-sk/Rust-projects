# ai-precommit-reviewer

Offline pre-commit review core with diff parsing, prompt construction, rule fallback, and hook rendering.

## Structure

- `src/diff.rs`
- `src/hook.rs`
- `src/prompt.rs`
- `src/review.rs`
- `src/tests.rs`

## Run

```bash
cargo test -p ai-precommit-reviewer
cargo clippy -p ai-precommit-reviewer --all-targets -- -D warnings
```

Heavy hardware, model, or live-network capabilities stay behind explicit Cargo features when available.
