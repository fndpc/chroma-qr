# ChromaQR

<p align=center>
  <img src="./cover/qr.png" width=512>
</p>

This is a zero-dependency QR code generator written from scratch in Rust, because pulling a massive crate just to encode `"Hello world"` felt boring, and plain black-and-white QR codes look dull in a modern terminal.

## How It Works

Instead of relying on external image or encoding libraries, everything is built using only the Rust standard library (`std`) according to the ISO/IEC 18004 specification:

1. **Byte Mode Encoding** — Converts UTF-8 input strings into a bit stream (`0100` mode indicator + 8-bit length + payload + padding bytes `0xEC` / `0x11`).
2. **Reed–Solomon Error Correction** — Generates Galois Field `GF(256)` lookup tables (`exp` and `log` with primitive polynomial `0x11D`) on the fly and performs polynomial division to produce error correction codewords.
3. **Block Interleaving** — Splits data and error correction codewords into blocks and interleaves them byte-by-byte.
4. **Matrix Layout & Masking** — Places finder patterns, timing strips, alignment patterns, format info, zig-zag data modules, and applies Mask Pattern 0 (`(x + y) % 2 == 0`).
5. **ANSI Gradient Renderer** — Outputs the resulting `37x37` matrix (plus a 4-module quiet zone) straight to `stdout` using 24-bit RGB escape sequences (`\x1b[38;2;r;g;bm`).

## Quick Start

Since there are no external dependencies, you don't even need Cargo — just compile and run with `rustc` (make sure your terminal supports TrueColor):

```console
rustc src/draw.rs -o chroma-qr
./chroma-qr
```

Point your phone camera at the terminal output to scan the encoded message.

## Current Spec & Limitations

Right now, the generator targets a fixed configuration to keep the implementation simple and hackable:

| Parameter | Value |
| :--- | :--- |
| **QR Version** | Version 5 (`37x37` modules) |
| **Error Correction** | Level Q (~25% recovery capacity) |
| **Encoding Mode** | Byte mode (UTF-8) |
| **Max Payload** | **60 bytes** (60 ASCII chars or 30 Cyrillic chars) |
| **Mask Pattern** | Fixed Mask `0` (`011010101011111`) |

## TODO / Future Ideas

- [ ] Accept input string via CLI arguments instead of hardcoding it
- [ ] Auto-select QR version (1–40) based on payload length
- [ ] Implement penalty score evaluation to pick the optimal mask (0–7)
- [ ] Add customizable gradient presets or export to SVG/PPM

## License

This project is released under the [MIT License](https://opensource.org).
