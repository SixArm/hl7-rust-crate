# hl7

A Rust library for parsing HL7 v2.x healthcare messages into structured objects.

Ported from [python-hl7](https://github.com/johnpaulett/python-hl7) v0.4.6.

## Quick Start

```rust
use hl7::{parse, Message};

// Parse an HL7 message
let msg = parse("MSH|^~\\&|SND|FAC|RCV|FAC|||ADT^A01|123|P|2.4\rPID|1||12345\r")?;

// Access fields by accessor string
let patient_id = msg.get("PID.3")?;
assert_eq!(patient_id, "12345");

// Access nested components
let msg_type = msg.get("MSH.9.1.1")?;
assert_eq!(msg_type, "ADT");
let trigger = msg.get("MSH.9.1.2")?;
assert_eq!(trigger, "A01");

// Modify fields
let mut msg = msg;
msg.set("PID.5.1.1", "DOE")?;

// Generate an ACK
let ack = msg.create_ack("AA", None, None, None)?;
```

## Features

- **Parsing** — Parse single messages, batches (BHS/BTS), and files (FHS/FTS) with auto-detection via `parse_hl7()`
- **Field access** — Navigate fields with accessor strings: `"PID.3"`, `"OBX2.5.1.2"`, `"MSH.9.1.2"`
- **Round-trip fidelity** — `parse(s).to_string() == s` for all well-formed messages
- **Escape handling** — Escape/unescape per HL7 spec sections 2.10.4 and 2.10.6
- **ACK generation** — Create acknowledgment messages per spec section 2.9.2
- **Datetime parsing** — Parse HL7 DTM strings (`YYYY[MM[DD[HH[MM[SS[.SSSS]]]]]][+/-HHMM]`)
- **Content detection** — `ishl7()`, `isbatch()`, `isfile()` auto-detect message type
- **Serialization** — All types derive `serde::Serialize` and `serde::Deserialize`
- **MLLP protocol** — Network transport behind the `mllp` feature flag

## Cargo Features

| Feature | Description |
|---------|-------------|
| `mllp`  | Enables MLLP (Minimal Lower Layer Protocol) networking via tokio — async reader/writer streams and TCP server |

```toml
[dependencies]
hl7 = { version = "0.1", features = ["mllp"] }
```

## Data Model

The HL7 message hierarchy, from outermost to innermost:

```
File (FHS/FTS)
  └── Batch (BHS/BTS)
        └── Message (segments joined by \r)
              └── Segment (fields joined by |)
                    └── Field (repetitions joined by ~)
                          └── Repetition (components joined by ^)
                                └── Component (sub-components joined by &)
                                      └── Leaf (string value)
```

All containers share an `Arc<Separators>` and implement the `Container` trait. The `Node` enum wraps each type for tree traversal.

## Accessor Format

Fields are addressed with dot-separated paths:

```
SEG[n].field.repeat.component.subcomponent
```

- `PID.3` — PID segment, field 3
- `OBX2.5` — second OBX segment, field 5
- `PID.3.1.2` — PID field 3, repeat 1, component 2
- `PID.F3.R1.C2.S1` — same with explicit prefixes (F/R/C/S)

All indices are 1-based. Segment occurrence defaults to 1 if omitted.

## MSH Special Handling

MSH, BHS, and FHS segments encode the separator characters within their first two fields:
- **MSH.1** returns the field separator (`|`)
- **MSH.2** returns the encoding characters (`^~\&`)
- Serialization reconstructs the correct wire format

## MLLP Protocol

With the `mllp` feature enabled:

```rust
use hl7::mllp::{MllpClient, encode, decode};

// Sync client
let mut client = MllpClient::connect("localhost", 2575)?;
let response = client.send_message("MSH|^~\\&|...\r")?;

// Frame encoding/decoding
let framed = encode(b"MSH|...\r");  // adds \x0b prefix, \x1c\x0d suffix
let payload = decode(&framed);       // strips framing
```

## Building

```sh
cargo build                   # core library
cargo build --features mllp   # with MLLP support
cargo test                    # run all tests
cargo test --features mllp    # including MLLP tests
cargo doc --open              # generate and view documentation
```

## License

BSD-3-Clause. Ported from python-hl7 by John Paulett.
