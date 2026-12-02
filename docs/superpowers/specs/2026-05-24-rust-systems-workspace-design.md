# Rust Systems Workspace Design

## Goal

Build a Rust workspace containing 15 advanced systems projects while preserving
the existing `rust_smtp` crate. The workspace should compile by default on a
normal CPU-only development machine and keep expensive hardware, AI model, and
network integrations behind explicit features.

## Architecture

The root `Cargo.toml` is a workspace manifest. Reusable infrastructure lives in
`crates/` with the `rp-` prefix. Each project lives in `systems/` and owns its
domain model, tests, and optional binary entrypoints. Shared crates stay small:
they provide primitives, config, tracing, test fixtures, protocol framing,
storage traits, and crypto helpers without becoming a global dumping ground.

## Project Set

Medium tier:

- `log-aggregator`: memory-mapped Rayon log scanning and analytics.
- `ai-precommit-reviewer`: offline review pipeline with a feature-gated local
  model adapter.
- `zero-copy-json`: raw byte JSON parser/linter with borrowed AST nodes.

Hard tier:

- `rollup-sequencer`: in-memory batching and deterministic state roots.
- `secret-vault`: zeroized secret handling and mock hardware-backed policy
  boundary.
- `clob-engine`: deterministic price-time order matching.
- `raft-engine`: leader election and replicated log state machine scaffolding.

God tier:

- `async-runtime`: custom executor primitives and task handles.
- `direct-storage`: aligned block/log storage abstraction with platform-aware
  direct I/O boundaries.
- `gossip-mempool`: binary TCP protocol, routing table, and mempool dedupe.
- `gpu-zkp-aggregator`: proof aggregation traits with CPU fallback.
- `wasm-runtime`: deterministic Wasmtime-style execution boundary.
- `vector-db`: HNSW vector search and persistence boundaries.
- `arb-agent`: dry-run mempool opportunity simulation pipeline.
- `audio-dsp`: SIMD-friendly DSP, ASR, translation, and TTS abstractions.

## Implementation Policy

Default crates must compile and test without CUDA, Whisper models, live trading
keys, Linux-only `io_uring`, or hardware security modules. Those capabilities
are represented as explicit feature-gated adapters. MVP implementations should
be honest: real domain cores where feasible, clear boundaries where external
hardware or model assets are required.

## Verification

The default verification target is:

```bash
cargo fmt --all
cargo test --workspace
```

Before claiming the workspace is complete, run `cargo clippy --workspace
--all-targets -- -D warnings` and fix warnings in owned code.
