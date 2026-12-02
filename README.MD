# Rust Projects

A Cargo workspace for advanced Rust systems projects. The repo keeps the
existing SMTP experiment and adds a structured set of systems crates covering
parsing, zero-copy data handling, local AI, distributed systems, networking,
storage, cryptography, virtual machines, vector search, and audio DSP.

## Projects

### rust_smtp
SMTP implementation in Rust using Tokio for async runtime.

## Workspace Layout

- `crates/`: reusable workspace infrastructure crates.
- `systems/`: standalone project crates, one per advanced system.
- `docs/superpowers/`: design and implementation planning notes.

## Verification

```bash
cargo fmt --all
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Some systems expose optional hardware or model features. Default builds stay
CPU-only and local-machine friendly.
