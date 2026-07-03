# QRgen Rust

Renderer-agnostic, dependency-free QR Code core in Rust with a small terminal CLI and `no_std` + `alloc` friendly matrix output.

The library crate is prepared for crates.io as `qrgen-core`; Rust code imports it as `qrgen_core`.

## Goals

- Dependency-free QR matrix generation.
- `no_std` + `alloc` friendly core for embedded targets such as ESP32.
- Separate renderers for CLI, terminal, SVG, PNG, displays, or microcontroller framebuffers.
- Feature parity with the JavaScript `QRcore` where practical.

## Current Scope

- QR versions 1-40.
- Error correction levels L, M, Q, H.
- Numeric, alphanumeric, byte mode, and ECI for byte encodings.
- UTF-8, ISO-8859-1, and Windows-1252 byte encoding.
- Manual segment API.

## Library Usage

```toml
[dependencies]
qrgen-core = "0.1"
```

```rust
use qrgen_core::{encode_text_qr, QrOptions};

let qr = encode_text_qr("HELLO 123", QrOptions::default())?;
for y in 0..qr.size {
    for x in 0..qr.size {
        let dark = qr.module(x, y).unwrap_or(false);
        // Render `dark` to a terminal, SVG, PNG, display framebuffer, etc.
    }
}
# Ok::<(), qrgen_core::QrError>(())
```

## CLI Usage

```bash
cargo run --bin qrgen -- "HELLO 123"
cargo run --bin qrgen -- --ecl H --mode alphanumeric "HELLO WORLD 123"
cargo run --bin qrgen -- --mode byte --encoding iso-8859-1 "ÄÄÄ"
```

If your shell mangles non-ASCII input, pass a string created by the shell/runtime itself. In PowerShell, for example:

```powershell
$payload = [string]([char]0x00C4) + [string]([char]0x00C4) + [string]([char]0x00C4)
.\target\debug\qrgen.exe --mode byte --encoding iso-8859-1 $payload
```

The CLI is intentionally only a consumer of the core. It prints the QR matrix to the terminal using block characters. Other renderers such as SVG, PNG, ANSI-half-blocks, embedded display framebuffers, or a production CLI can build on the same `QrCode::module(x, y)` matrix API.
