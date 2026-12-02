# zero-copy-json

Custom JSON parser and linter with borrowed AST slices and duplicate-key checks.

## Structure

- `src/ast.rs`
- `src/error.rs`
- `src/lint.rs`
- `src/parser.rs`
- `src/tests.rs`

## Run

```bash
cargo test -p zero-copy-json
cargo clippy -p zero-copy-json --all-targets -- -D warnings
```

Heavy hardware, model, or live-network capabilities stay behind explicit Cargo features when available.
