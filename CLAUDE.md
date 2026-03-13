# CLAUDE.md — Project Instructions for Claude Code

## Project Overview

This is `hl7-rust-crate`, a Rust port of the [python-hl7](https://github.com/johnpaulett/python-hl7) v0.4.6 library for parsing HL7 v2.x healthcare messages. The crate lives at `hl7-rust-crate/` within the `hl7-python-conversion` workspace.

## Tech Stack

- **Language**: Rust (edition 2021, MSRV 1.70)
- **Error handling**: `thiserror` 2
- **Serialization**: `serde` 1 with derive
- **Datetime**: `chrono` 0.4
- **Random IDs**: `rand` 0.8
- **Async networking**: `tokio` 1 (optional, behind `mllp` feature)
- **Testing**: `cargo test` with integration tests in `tests/`

## Build and Test

```sh
cargo build --offline                     # build core
cargo build --offline --features mllp     # build with MLLP
cargo test --offline                      # run all tests
cargo test --offline --features mllp      # run all tests including MLLP
cargo clippy --offline --features mllp    # lint
cargo doc --offline --no-deps             # build docs
```

Use `--offline` when network is unavailable — all dependencies are cached locally.

## Project Structure

```
hl7-rust-crate/
├── Cargo.toml
├── src/
│   ├── lib.rs                 # Crate root, re-exports, NULL constant
│   ├── error.rs               # Hl7Error enum (9 variants), Hl7Result alias
│   ├── separators.rs          # Separators struct (5 seps + escape char)
│   ├── accessor.rs            # Accessor struct for path-based field access
│   ├── parser.rs              # parse(), parse_batch(), parse_file(), parse_hl7()
│   ├── escape.rs              # escape()/unescape() state machines
│   ├── util.rs                # ishl7/isbatch/isfile, split_file, generate_message_control_id
│   ├── datetime.rs            # parse_datetime with chrono
│   ├── containers/
│   │   ├── mod.rs             # Node enum, Container trait
│   │   ├── component.rs       # Component (sub-components joined by &)
│   │   ├── repetition.rs      # Repetition (components joined by ^)
│   │   ├── field.rs           # Field (repetitions joined by ~)
│   │   ├── segment.rs         # Segment (fields joined by |, MSH special handling)
│   │   ├── message.rs         # Message (segments joined by \r, field access, ACK)
│   │   ├── batch.rs           # Batch (optional BHS/BTS)
│   │   ├── file.rs            # File (optional FHS/FTS)
│   │   └── factory.rs         # Factory trait + DefaultFactory
│   └── mllp/
│       ├── mod.rs             # MllpError, re-exports
│       ├── codec.rs           # MLLP framing constants, encode/decode
│       ├── client.rs          # Sync MllpClient (std::net::TcpStream)
│       ├── stream.rs          # Async Hl7Reader/Hl7Writer (tokio, feature-gated)
│       └── server.rs          # start_hl7_server (tokio, feature-gated)
└── tests/
    ├── samples.rs             # Sample HL7 messages (ported from Python)
    ├── test_parse.rs          # Parsing tests (messages, batches, files, round-trip)
    ├── test_containers.rs     # Container hierarchy and field extraction
    ├── test_accessor.rs       # Accessor parsing and key generation
    ├── test_construction.rs   # Field assignment, ACK generation
    ├── test_datetime.rs       # DTM parsing with timezones
    ├── test_util.rs           # Detection functions, split_file, message control IDs
    ├── test_escape.rs         # Escape/unescape round-trips
    └── test_mllp.rs           # MLLP codec tests (feature-gated)
```

## Key Design Decisions

1. **Node enum** (not trait objects) — fixed set of HL7 node types, supports Clone/PartialEq/Serialize/pattern-matching
2. **Arc\<Separators\>** shared across all containers — avoids cloning, thread-safe
3. **Container trait** with default methods — replaces Python class inheritance
4. **Display trait** for HL7 wire format — guarantees `parse(s).to_string() == s`
5. **Result\<T, Hl7Error\>** everywhere — no panics for bad input
6. **Feature-gated MLLP** — core library stays dependency-light

## Important Conventions

- MSH/BHS/FHS segments require special handling: field 1 is the separator, field 2 is encoding characters
- All field indices are 1-based (matching HL7 convention)
- Segment `children[0]` is always the segment name (e.g., "MSH")
- For MSH, `children[1]` is the encoding characters, and field numbering is offset by 1
- The `parse_hl7()` auto-detector checks `ishl7` first, then FHS prefix, then `isbatch`
- Empty/missing fields return `""`, never errors

## Reference

- Python source: `../python-hl7/hl7/` (containers.py, parser.py, util.py, accessor.py, datatypes.py, client.py)
- Python tests: `../python-hl7/tests/samples.py`
- HL7 spec reference: https://hl7-definition.caristix.com/v2/
