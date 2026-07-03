# QRgen Rust

Renderer-agnostic QR Code core in Rust.

Goals:

- Dependency-free QR matrix generation.
- `no_std` + `alloc` friendly core for embedded targets such as ESP32.
- Separate renderers for CLI, terminal, SVG, PNG, displays, or microcontroller framebuffers.
- Feature parity with the JavaScript `QRcore` where practical.

Current scope:

- QR versions 1-40.
- Error correction levels L, M, Q, H.
- Numeric, alphanumeric, byte mode, and ECI for byte encodings.
- UTF-8, ISO-8859-1, and Windows-1252 byte encoding.
- Manual segment API.

Run tests:

```bash
cargo test
```

Run the small terminal CLI:

```bash
cargo run --bin qrgen -- "HELLO 123"
cargo run --bin qrgen -- --ecl H --mode alphanumeric "HELLO WORLD 123"
cargo run --bin qrgen -- --mode byte --encoding iso-8859-1 "ÄÄÄ"
```

The CLI is intentionally only a consumer of the core. It prints the QR matrix to the terminal using block characters. Other renderers such as SVG, PNG, ANSI-half-blocks, embedded display framebuffers, or a production CLI can build on the same `QrCode::module(x, y)` matrix API.
