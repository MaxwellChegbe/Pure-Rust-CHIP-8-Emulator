#Pure Rust CHIP-8 Emulator

A high-performance CHIP-8 interpreter built from scratch in Rust. This implementation avoids high-level graphics libraries to remain platform-agnostic and dependency-light, utilizing a terminal-based renderer.

##Technical Architecture

The core is designed around the standard Fetch-Decode-Execute cycle, simulating the original 1970s hardware constraints.
Specifications

    Memory: 4096 bytes of addressable RAM.

    Registers: 16 general-purpose 8-bit registers (V0 through VF).

    Stack: 16-level deep internal stack for subroutine return addresses.

    Timers: 60Hz Delay and Sound timers implemented with precise thread sleeping.

    Graphics: 64x32 monochrome display buffer using XOR-based sprite rendering.

###Implementation Details

    Big-Endian Opcode Fetching: Instructions are fetched as 16-bit words by joining two 8-bit memory locations.

    ALU Logic: Full support for arithmetic operations, including bitwise shifts and overflow-detection (carry flag) using Rust's overflowing_add.

    Subroutines: Recursive function support via stack pointer (SP) management.

    Terminal Frontend: Custom renderer using ANSI escape codes to clear the screen and draw the frame buffer with Unicode blocks.

####Usage
Prerequisites

    Rust toolchain (Stable)

    Any terminal with Unicode support

Build and Run
Bash

cargo build --release
cargo run

Loading ROMs

To load a specific binary, point the load_rom method to your .ch8 file path in main.rs.
Rust

cpu.load_rom("path/to/rom.ch8");
