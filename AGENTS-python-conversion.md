# AGENTS.md — Agent Instructions

## Project Overview

Port of python-hl7 v0.4.6 (HL7 v2.x message parser) from Python to Rust.

## Tech Stack

- **Rust crate**: `hl7-rust-crate/` — edition 2021, thiserror, serde, chrono, rand, tokio (optional)
- **Python reference**: `python-hl7/` — read-only reference implementation

## Project Structure

```
hl7-python-conversion/
├── python-hl7/          # Python reference (read-only)
│   ├── hl7/             # Source: containers, parser, util, accessor, datatypes, client, mllp
│   └── tests/           # Tests and sample messages
└── hl7-rust-crate/      # Rust port
    ├── src/             # Source: lib, error, separators, accessor, parser, escape, util, datetime, containers/, mllp/
    └── tests/           # Integration tests: samples, parse, containers, accessor, construction, datetime, util, escape, mllp
```

## Development Guidelines

### Build and Test

```sh
cd hl7-rust-crate
cargo build --offline --features mllp
cargo test --offline --features mllp
cargo clippy --offline --features mllp
```

### Key Principles

- Round-trip fidelity: `parse(s).to_string() == s`
- No panics for invalid input — return `Result<T, Hl7Error>`
- MSH/BHS/FHS have special separator encoding rules
- All field indices are 1-based
- Feature-gate optional dependencies

## Testing Strategy

- 150 tests across 9 integration test files
- Sample messages ported from the Python test suite
- Round-trip tests verify parse-then-serialize identity

## Security Considerations

- HL7 messages may contain PHI — never log message content
- Escape/unescape handle untrusted input safely

## Reference Resources

- [HL7 v2 Definitions](https://hl7-definition.caristix.com/v2/)
- [python-hl7 docs](https://python-hl7.readthedocs.io/)
