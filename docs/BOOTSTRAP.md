# Firmware Bootstrap

## 1. Purpose

Phase 1A establishes the smallest practical bare-metal firmware for the classic ESP32. It is
not a renderer, game, asset system, or engine architecture. Its purpose is to prove that the
toolchain, target, linker, image format, and diagnostic path work end to end.

## 2. Structure

```text
Cargo.toml
Cargo.lock
rust-toolchain.toml
.cargo/config.toml
src/main.rs
```

The firmware is a single root package. This keeps Cargo and rustup configuration discovery
simple. A workspace can be introduced later when host-side tools or multiple firmware targets
actually exist.

## 3. Runtime design

`src/main.rs` is intentionally minimal:

- `#![no_std]`
- `#![no_main]`
- `#[main]` entry point from `esp-hal`
- `esp_hal::init(esp_hal::Config::default())`
- one UART boot banner
- a heartbeat message every two seconds
- an endless loop

The firmware does not initialize a heap, an RTOS, Wi-Fi, Bluetooth, audio, a display, or a
filesystem. There is no dynamic allocation. No board LED pin was assumed because the actual
board is not identified yet.

UART0 output through `esp-println` is the observable mechanism. Once hardware is available,
the banner and heartbeat can be observed with `espflash monitor`.

The `esp_bootloader_esp_idf::esp_app_desc!()` macro embeds the application descriptor required
by the ESP-IDF application image format used by `espflash`.

## 4. Dependency choices

- `esp-hal` 1.2.2 provides the bare-metal ESP32 HAL and runtime support.
- `esp-backtrace` 0.20.0 provides the panic handler and exception reporting.
- `esp-println` 0.18.0 provides UART diagnostics.
- `esp-bootloader-esp-idf` 0.6.0 supplies image metadata and application descriptor support.

None of these pulls in FreeRTOS. No Wi-Fi, Bluetooth, audio, graphics, or allocator dependency
is present. `Cargo.lock` resolves 151 packages, and the compiled build graph uses only the
ESP32 PAC (`esp32` 0.41.0).

## 5. Verification status

| Stage | Status | Evidence |
| --- | --- | --- |
| Toolchain installation | Complete | `espup` 0.19.0, Xtensa Rust 1.97.0.0 |
| Target verification | Complete | `xtensa-esp32-none-elf` in `rustc +esp --print target-list` |
| Dependency resolution | Complete | `Cargo.lock`, 151 packages |
| Compilation | Complete | `cargo build --release --locked` |
| Static checks | Complete | `rustfmt --check`; `cargo +esp clippy -- -D warnings` |
| Linking | Complete | ELF produced with `xtensa-esp32-none-elf` target |
| Linker map | Complete | `target/xtensa-esp32-none-elf/release/e32-degeneration.map` |
| Offline image generation | Complete | `espflash save-image` succeeded |
| Flashing | Not attempted | No flash command run; CP2102 bridge detected but not accessed |
| Execution on hardware | Not verified | No board identity or execution check performed |
| UART banner | Not observed on hardware | Serial bridge present; monitor not opened |
| Runtime memory probe | Not performed | Deferred to hardware phase |

Checkpoint re-verification on 2026-11-22 repeated the release build, locked build, Clippy, map
generation, and image generation successfully. The final audit detected `/dev/ttyUSB0` as a
CP2102 USB-UART bridge. No `board-info`, flash, or monitor command was executed, so flashing and
execution remain unverified.

## 6. Build artifacts

All artifacts are under `target/xtensa-esp32-none-elf/release/` and are ignored by Git.

| Artifact | Size | Notes |
| --- | --- | --- |
| `e32-degeneration` ELF | 1,851,652 bytes | Includes debug info; not the flash image |
| `app-image` | 84,688 bytes | Raw application image |
| `e32-degeneration-merged-nopad.bin` | 150,224 bytes | Bootloader + partition table + app, unpadded |
| `e32-degeneration-merged.bin` | 4,194,304 bytes | Padded to the requested 4 MB flash size |
| Linker map | 754 KB | Section and region layout |

`espflash save-image` reported:

```text
App/part. size: 84,688/4,128,768 bytes, 2.05%
```

The 4,128,768-byte app partition figure is the default bundled partition table used by
`espflash` 4.7.0 during offline image generation. It has not been verified against hardware or
a custom partition table.

## 7. Hardware-dependent tests still pending

1. Confirm the detected CP2102 bridge is attached to the target ESP32 and is accessible.
2. Read board, chip revision, MAC, and flash JEDEC ID.
3. Flash the image and confirm the boot banner.
4. Confirm the two-second heartbeat remains stable.
5. Confirm the actual CPU clock configuration.
6. Measure runtime memory regions and stack high-water marks.
7. Verify the default partition table and flash mode/frequency on the real module.
8. Record power and stability behavior during boot and sustained execution.

No flashing or execution result should be claimed until these tests are performed.
