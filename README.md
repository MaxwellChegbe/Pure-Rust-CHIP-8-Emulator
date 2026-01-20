# Pure Rust CHIP-8 Emulator
---

A hardware-accurate CHIP-8 interpreter built without high-level graphics dependencies. Designed for platform-independent execution and low-level systems education.



## 01. Technical Specifications
---
### Central Processing Unit
* **Cycle Rate**: Variable (default 600Hz instruction execution).
* **Instruction Set**: Full support for standard CHIP-8 opcodes.
* **Registers**: 16 x 8-bit general purpose registers + 16-bit Index Register ($I$).

### Memory Map
* **0x000 - 0x1FF**: System Reserved (Fontset Storage).
* **0x200 - 0xFFF**: Program ROM and Work RAM.

## 02. Execution Pipeline
---
### Fetch
Instructions are fetched as 16-bit Big-Endian words. The Program Counter ($PC$) increments by 2 per cycle.

### Decode/Execute
Utilizes Rust's pattern matching for efficient opcode decoding. Arithmetic operations utilize `overflowing_add` and `overflowing_sub` to manage the $VF$ carry/borrow flag.

### Visuals
XOR-based sprite rendering outputting to a 64x32 monochrome buffer. The renderer targets the host terminal via ANSI escape sequences.

## 03. Development & Usage
---
### Requirements
* Rust 1.70+
* Terminal with Unicode support (for `█` character rendering)

### Build
```bash
cargo build --release
