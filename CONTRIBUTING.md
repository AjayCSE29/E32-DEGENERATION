# Contributing

Thanks for looking at E32: DEGENERATION. This is an early-stage, hardware-constrained project.
The most useful contributions right now are bug reports, measurement results from real
hardware, and small, focused changes that respect the engineering rules.

## Before you start

Read these first:

- [ARCHITECTURE.md](ARCHITECTURE.md) - how the system fits together
- [docs/ENGINEERING_RULES.md](docs/ENGINEERING_RULES.md) - non-negotiable constraints
- [docs/PROJECT_VISION.md](docs/PROJECT_VISION.md) - goals and non-goals

The project is independent and must not include copyrighted game assets. Only original,
public-domain, or compatibly licensed assets with recorded provenance are accepted.

## Build

The firmware targets classic ESP32 (`xtensa-esp32-none-elf`) and needs the Espressif Rust
toolchain. See [docs/TOOLCHAIN.md](docs/TOOLCHAIN.md) for pinned versions and setup.

```bash
. "$HOME/.espressif/export-esp.sh"
cargo build --release --locked
```

Useful checks:

```bash
cargo fmt --check
cargo +esp clippy -- -D warnings
```

Flash a connected board:

```bash
espflash flash --monitor --chip esp32 \
  target/xtensa-esp32-none-elf/release/e32-degeneration
```

## Asset pack

`src/assets/port_pack.bin` is committed so a clean checkout builds. Regenerating it requires
the private host reference workspace plus Python and Pillow:

```bash
python3 tools/build_port_pack.py
```

If you change the runtime asset formats, update the loader in `src/` and the builder in
`tools/` together, and keep the format documented in `ARCHITECTURE.md`.

## Engineering rules to keep in mind

- **Measure before optimizing.** Do not assume an optimization is faster; compare on the
  target board and record the method.
- **No invented results.** Never present estimates as measured performance. Say when a result
  is unverified.
- **No allocation in critical paths.** Rendering and per-frame gameplay use fixed-capacity or
  static storage.
- **Fixed capacity with explicit failure.** Every bounded structure must define what happens
  on overflow: reject, clamp, drop, or fail loudly.
- **Respect the SRAM map.** Do not treat all nominal SRAM as one heap or assume a buffer is
  DMA-capable without checking.
- **Keep it inspectable.** Prefer simple code, explicit data layouts, and `unsafe` only with a
  documented invariant.

## Commit style

The history uses short, conventional prefixes:

```text
feat: add a new capability
fix: correct a bug
docs: documentation only
chore: build, tooling, or housekeeping
```

Keep commits focused. If a change touches firmware and documentation, it is fine to split it
into separate commits.

## Reporting hardware results

If you run the firmware on a real board, useful information includes:

- board and chip revision, MAC, flash JEDEC ID
- CPU clock and UART baud rate
- the boot banner and `port_state` transitions
- display behavior and orientation
- frame timing and memory headroom, with the exact commands used

Please label anything you did not measure directly, and include raw output where possible.
