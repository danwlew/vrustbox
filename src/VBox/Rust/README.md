# Rust components of vRustBox

This workspace holds the Rust code that gradually replaces selected C/C++
parts of VirtualBox. The plan and the reasons for each step are in
`doc/vrustbox/analiza-migracji-do-rusta.md`.

Rules:

- Each change is one small step with its own tests.
- `vbox-sys` only declares the C ABI (types, constants). Layout is
  checked at compile time, constants are checked against `include/`.
- `unsafe` code stays in the low-level crates; everything else uses
  `#![forbid(unsafe_code)]`.
- Panics never cross into C: every profile uses `panic = "abort"`.
- No third-party crates without review; only MIT, Apache-2.0 or BSD.

Build and test (supported hosts: Linux and Windows x86-64):

    cargo test --locked
    cargo clippy --all-targets -- -D warnings
