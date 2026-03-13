# AGENTS.md — Agent Instructions for hl7-rust-crate

## Project Overview

Rust crate for parsing HL7 v2.x healthcare messages. Port of python-hl7 v0.4.6.

## Tech Stack

- **Language**: Rust (edition 2021)
- **Error handling**: thiserror 2
- **Serialization**: serde 1
- **Datetime**: chrono 0.4
- **Random**: rand 0.8
- **Async networking**: tokio 1 (optional, `mllp` feature)
- **Testing**: cargo test (integration tests in `tests/`)

## Project Structure

```
src/
├── lib.rs              # Crate root and re-exports
├── error.rs            # Hl7Error enum, Hl7Result type alias
├── separators.rs       # Separators struct
├── accessor.rs         # Accessor for path-based field access
├── parser.rs           # parse(), parse_batch(), parse_file(), parse_hl7()
├── escape.rs           # escape()/unescape()
├── util.rs             # ishl7/isbatch/isfile, split_file, ID generation
├── datetime.rs         # parse_datetime
├── containers/         # Node enum, Container trait, all container types
└── mllp/               # MLLP framing, sync client, async streams
tests/
├── samples.rs          # Sample HL7 messages
├── test_parse.rs       # Parsing tests
├── test_containers.rs  # Container tests
├── test_accessor.rs    # Accessor tests
├── test_construction.rs # Construction and ACK tests
├── test_datetime.rs    # Datetime tests
├── test_util.rs        # Utility function tests
├── test_escape.rs      # Escape/unescape tests
└── test_mllp.rs        # MLLP tests (feature-gated)
```

## Development Guidelines

### Key Principles

- All public functions return `Result<T, Hl7Error>` — no panics for invalid input
- Round-trip fidelity: `parse(s).to_string() == s` must hold for valid messages
- MSH/BHS/FHS segments have special parsing and serialization rules
- All field indices are 1-based per HL7 convention
- Empty or missing fields return `""`, not errors

### Build and Test

```sh
cargo build --offline --features mllp
cargo test --offline --features mllp
cargo clippy --offline --features mllp
```

Use `--offline` — all dependencies are cached locally.

### Adding New Features

- Add tests alongside implementation
- Ensure clippy passes with zero warnings
- Maintain round-trip fidelity for any parsing changes
- Feature-gate optional dependencies (like tokio)

## Testing Strategy

- Integration tests in `tests/` directory cover all modules
- Sample messages in `tests/samples.rs` are ported from the Python test suite
- Round-trip tests verify `parse(s).to_string() == s` for all sample messages
- 150 tests total across 9 test files

## Security Considerations

- HL7 messages may contain PHI (Protected Health Information) — never log message content
- Validate all input at system boundaries
- The escape/unescape functions handle hex-encoded bytes safely via `from_utf8_lossy`

## Reference Resources

- [HL7 v2 Definitions](https://hl7-definition.caristix.com/v2/)
- [python-hl7 source](../python-hl7/) — the reference implementation
- [python-hl7 docs](https://python-hl7.readthedocs.io/)
