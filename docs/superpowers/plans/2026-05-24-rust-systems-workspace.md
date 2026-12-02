# Rust Systems Workspace Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Create a compiling Rust workspace with shared infrastructure and 15 advanced systems project crates.

**Architecture:** A root Cargo workspace preserves `rust_smtp`, adds small shared `rp-*` crates, and places each major project in `systems/<name>`. Default features compile on CPU-only macOS/Linux, with hardware, model, and live network integrations left behind explicit feature boundaries.

**Tech Stack:** Rust 2024, Cargo workspaces, Tokio where appropriate, Rayon/memmap2 for log scanning, zeroize for secret handling, serde/postcard for protocol types, and focused unit tests per crate.

---

### Task 1: Workspace Foundation

**Files:**
- Create: `Cargo.toml`
- Modify: `README.MD`
- Create: `docs/superpowers/specs/2026-05-24-rust-systems-workspace-design.md`

- [x] **Step 1: Create workspace manifest**
- [x] **Step 2: Preserve `rust_smtp` as a member**
- [x] **Step 3: Add shared dependency versions**
- [x] **Step 4: Document layout and verification**

### Task 2: Shared Crates

**Files:**
- Create/modify: `crates/rp-core`
- Create/modify: `crates/rp-config`
- Create/modify: `crates/rp-observability`
- Create/modify: `crates/rp-testing`
- Create/modify: `crates/rp-net`
- Create/modify: `crates/rp-storage`
- Create/modify: `crates/rp-crypto`

- [x] **Step 1: Add typed IDs, errors, and deterministic clock traits**
- [x] **Step 2: Add config loading helpers**
- [x] **Step 3: Add tracing initialization**
- [x] **Step 4: Add test fixture helpers**
- [x] **Step 5: Add binary frame codec primitives**
- [x] **Step 6: Add storage traits**
- [x] **Step 7: Add hashing and zeroize wrappers**

### Task 3: Medium Systems

**Files:**
- Create/modify: `systems/log-aggregator`
- Create/modify: `systems/ai-precommit-reviewer`
- Create/modify: `systems/zero-copy-json`

- [x] **Step 1: Implement mmap/Rayon log aggregation core**
- [x] **Step 2: Implement offline AI review diff/prompt boundaries**
- [x] **Step 3: Implement borrowed JSON parser/linter core**
- [x] **Step 4: Add tests for core behaviors**

### Task 4: Hard Systems

**Files:**
- Create/modify: `systems/rollup-sequencer`
- Create/modify: `systems/secret-vault`
- Create/modify: `systems/clob-engine`
- Create/modify: `systems/raft-engine`

- [x] **Step 1: Implement sequencer queue and batch roots**
- [x] **Step 2: Implement zeroized vault policy boundary**
- [x] **Step 3: Implement CLOB price-time matching**
- [x] **Step 4: Implement Raft role/log primitives**
- [x] **Step 5: Add focused tests**

### Task 5: God-Tier Systems

**Files:**
- Create/modify: `systems/async-runtime`
- Create/modify: `systems/direct-storage`
- Create/modify: `systems/gossip-mempool`
- Create/modify: `systems/gpu-zkp-aggregator`
- Create/modify: `systems/wasm-runtime`
- Create/modify: `systems/vector-db`
- Create/modify: `systems/arb-agent`
- Create/modify: `systems/audio-dsp`

- [x] **Step 1: Add async executor primitives**
- [x] **Step 2: Add direct storage record layout and aligned buffer**
- [x] **Step 3: Add gossip protocol/routing/mempool core**
- [x] **Step 4: Add GPU ZKP backend abstraction with CPU fallback**
- [x] **Step 5: Add deterministic WASM execution boundary**
- [x] **Step 6: Add vector distance and HNSW core**
- [x] **Step 7: Add dry-run arbitrage pipeline traits**
- [x] **Step 8: Add DSP and voice pipeline traits**
- [x] **Step 9: Add focused tests**

### Task 6: Integration

**Files:**
- Modify: workspace manifests and crate tests as needed.

- [x] **Step 1: Run `cargo fmt --all`**
- [x] **Step 2: Run `cargo test --workspace`**
- [x] **Step 3: Run `cargo clippy --workspace --all-targets -- -D warnings`**
- [x] **Step 4: Fix integration issues without weakening APIs**
