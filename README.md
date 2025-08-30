# NES

A work-in-progress **Nintendo Entertainment System (NES) emulator** written in **Rust**.  
This project is meant as both a learning exercise and a functional NES emulator that can eventually run real ROMs.

---

## Features

Planned features and milestones for the emulator:

- [x] Implement CPU core (6502 instruction set, registers, flags, cycles)
- [x] Add Bus trait for communication between CPU and memory devices
- [x] Internal Ram with mirroring support
- [x] Add Device trait for modular device specific i/o and address sanitization
- [ ] Implement PPU (graphics rendering)
  - [x] Stub
  - [ ] Background rendering
  - [ ] Sprite rendering
  - [ ] Palette & color handling
- [ ] Implement APU (audio support)
  - [x] Stub
- [ ] Cartridge support
  - [x] Parse both iNes and Nes 2.0 roms
  - [ ] Basic NROM mapper
  - [ ] Advanced mappers (MMC1, MMC3, etc.)
  [ ] Test roms
- [ ] Input handling (controller emulation)
- [ ] Save states
- [ ] Debugging tools
  - [ ] Disassembler
  - [ ] Tracing
  - [ ] Breakpoints
- [ ] Performance optimizations
- [ ] Cross-platform support (macOS, Linux, Windows)
- [ ] GUI frontend
- [ ] WebAssembly build (playable in browser)

---

## Building

You’ll need **Rust (no nightly features used yet)** installed.  
Clone and build:

```bash
git clone https://github.com/junaadh/nes.git
cd nes
cargo build --release
```
