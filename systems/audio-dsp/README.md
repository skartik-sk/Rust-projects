# audio-dsp

Audio buffer, DSP nodes, mock ASR/translation/TTS, and speech pipeline traits.

## Structure

- `src/buffer.rs`
- `src/dsp.rs`
- `src/features.rs`
- `src/speech.rs`
- `src/tests.rs`

## Run

```bash
cargo test -p audio-dsp
cargo clippy -p audio-dsp --all-targets -- -D warnings
```

Heavy hardware, model, or live-network capabilities stay behind explicit Cargo features when available.
