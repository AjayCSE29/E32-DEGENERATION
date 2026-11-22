# E32: DEGENERATION

**Phase 1A: Rust Toolchain Bootstrap**

E32: DEGENERATION is an independent, from-scratch reengineering project that targets the
visual and gameplay experience of a 3D mobile survival-horror game on an ESP32-WROOM-32
microcontroller. It is not a conventional port and it is not an emulator. The intended result
is a new, highly constrained real-time 3D experience built from original code and original or
properly licensed assets.

## Current status

- Phase 0 reconnaissance is complete.
- Phase 1A toolchain bootstrap is complete for build and link verification.
- The Xtensa Rust 1.97.0.0 toolchain, `espup` 0.19.0, and `espflash` 4.7.0 are installed
  user-locally.
- A minimal `no_std` ESP-HAL firmware compiles, links, and produces an offline image.
- The linker map and link-time memory baseline are recorded.
- At the final checkpoint audit, a CP2102 USB-UART bridge appeared on `/dev/ttyUSB0`. It was
  not accessed, identified, flashed, or monitored; hardware execution remains unverified.
- No renderer, asset pipeline, game code, or display driver has been created.

## Target

| Item | Target |
| --- | --- |
| MCU | ESP32-WROOM-32, classic ESP32, dual-core Xtensa LX6 |
| Clock | 240 MHz target, subject to measurement |
| Memory | 520 KB nominal SRAM, no PSRAM |
| Flash | 4 MB nominal SPI flash |
| Display | 1.8-inch ST7735 TFT, 160 x 128, RGB565 |
| Audio | Permanently excluded |
| Firmware | Bare-metal Rust, `no_std`, minimal dependencies |

The nominal figures above are manufacturer/class specifications, not measured guarantees. The
actual usable memory, flash budget, clock stability, SPI bandwidth, and display behavior must
be established on the real board. See [docs/HARDWARE.md](docs/HARDWARE.md) and
[docs/ENVIRONMENT_AUDIT.md](docs/ENVIRONMENT_AUDIT.md).

## Documentation

- [docs/PROJECT_VISION.md](docs/PROJECT_VISION.md) - what is being built and why
- [docs/HARDWARE.md](docs/HARDWARE.md) - target constraints, verified facts, and unknowns
- [docs/PHASES.md](docs/PHASES.md) - phased plan and approval gates
- [docs/ENGINEERING_RULES.md](docs/ENGINEERING_RULES.md) - non-negotiable project rules
- [docs/ENVIRONMENT_AUDIT.md](docs/ENVIRONMENT_AUDIT.md) - environment findings
- [docs/TOOLCHAIN.md](docs/TOOLCHAIN.md) - pinned toolchain, activation, build, and flash commands
- [docs/BOOTSTRAP.md](docs/BOOTSTRAP.md) - minimal firmware design and verification status
- [docs/MEMORY_BASELINE.md](docs/MEMORY_BASELINE.md) - link-time memory and image findings

## Firmware build

Activate the Xtensa environment in each shell, then build:

```bash
. "$HOME/.espressif/export-esp.sh"
cargo build --release --locked
```

The configured Cargo runner is `espflash flash --monitor --chip esp32`. Hardware flashing
remains intentionally pending until the detected bridge is confirmed to be connected to the
target board and hardware testing is approved.

## Working principles

1. Inspect before changing. Measure before optimizing.
2. Prefer fixed-capacity, statically sized structures in critical paths.
3. Avoid allocations in rendering and per-frame gameplay paths.
4. Treat SRAM as multiple regions with different constraints, never as one flat heap.
5. Keep the runtime small, deterministic, and auditable.
6. Process assets offline and ship compact, validated runtime formats.
7. Use original code and original or licensed assets only.
8. Do not claim a performance result that was not measured on hardware.

## Explicit non-goals for the current phase

- No 3D renderer implementation
- No game mechanics implementation
- No audio code or audio assets
- No imported game engine
- No copyrighted game asset extraction
- No premature multi-crate architecture
- No unverified hardware or flashing claims

## Next milestone

Phase 1B: on-hardware boot and measurement baseline. Flash the Phase 1A image, confirm the UART
banner and heartbeat, read board/chip/flash identity, verify the CPU clock, and collect runtime
memory-region and stack measurements. This phase remains hardware-blocked until the detected
serial bridge is confirmed to be attached to the target board and hardware testing is approved.
See [docs/PHASES.md](docs/PHASES.md).

## Legal and project independence

This project is not affiliated with, endorsed by, or sponsored by the owners of the referenced
game or its trademarks. The game name is used only to describe the intended experience. No
game code, textures, models, audio, or other copyrighted assets are included or downloaded.
All implementation code and assets must be original, public domain, or used under a compatible
license with recorded provenance.
