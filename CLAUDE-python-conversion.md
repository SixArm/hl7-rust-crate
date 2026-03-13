# CLAUDE.md — Project Instructions for Claude Code

## Project Overview

This workspace contains a port of python-hl7 v0.4.6 to Rust. The Python source is in `python-hl7/` (read-only reference) and the Rust port is in `hl7-rust-crate/`.

## Workspace Layout

```
hl7-python-conversion/
├── python-hl7/          # Original Python library (reference only)
│   ├── hl7/             # Python source (containers, parser, util, etc.)
│   └── tests/           # Python tests and sample messages
├── hl7-rust-crate/      # Rust port
│   ├── src/             # Rust source
│   └── tests/           # Rust integration tests
├── README.md            # Project overview
├── CLAUDE.md            # This file
└── AGENTS.md            # Agent instructions
```

## Build and Test

```sh
cd hl7-rust-crate
cargo build --offline --features mllp
cargo test --offline --features mllp
cargo clippy --offline --features mllp
```

Use `--offline` when network is unavailable — all dependencies are cached.

## Key Facts

- The Rust crate is a faithful port of the Python library
- All 150 tests pass with zero clippy warnings
- The Python source under `python-hl7/` is the authoritative reference
- HL7 messages use `\r` as segment separator (not `\n`)
- MSH/BHS/FHS segments have special parsing rules for separator encoding
- All field indices are 1-based per HL7 convention

## See Also

- `hl7-rust-crate/CLAUDE.md` — detailed Rust crate instructions
- `hl7-rust-crate/README.md` — crate usage documentation
