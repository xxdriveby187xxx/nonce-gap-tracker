# nonce-gap-tracker

A small Rust utility for auditing nonce progression in JSONL transaction logs. It groups records by address, sorts unique nonces, and reports missing intervals relative to the observed sequence.

Run:

```sh
cargo run --bin nonces -- txs.jsonl --address 0xabc
```

Each output line identifies a missing nonce or range. Duplicate nonces are ignored, and the first observed nonce establishes the baseline. `cargo test` covers parsing and gap detection.
