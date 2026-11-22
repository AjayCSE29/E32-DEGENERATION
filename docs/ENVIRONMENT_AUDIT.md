# Environment Audit

## 1. Scope and method

Phase 0 reconnaissance was performed on 2026-11-22 UTC from
`/home/ajay/Projects/E32-DEGENERATION`. The directory was empty before this audit. Commands
were read-only inspections except for creating this documentation and initializing Git. No
packages, toolchains, system settings, or hardware were modified.

The audit records what was observed on this machine. Sections 2 through 5 describe the initial
Phase 0 snapshot; section 11 records the Phase 1A toolchain installation and build results. The
audit does not assume that a tool or target will remain at the same version, and it does not
treat manufacturer specifications as local measurements.

## 2. Verified host environment

| Item | Verified value |
| --- | --- |
| Working directory | `/home/ajay/Projects/E32-DEGENERATION` |
| Directory state before work | Empty, no Git repository |
| OS | Fedora Linux 44 Workstation |
| Kernel | `6.19.10-300.fc44.x86_64` |
| Architecture | `x86_64` |
| Host user | `ajay` (uid 1000) |
| Relevant groups | `wheel`, `ollama`, `dialout` |
| Git | 2.53.0 |
| Git global user | `AjayCSE29 <110125104016@aalimec.ac.in>` |
| GitHub CLI | `gh` 2.100.0 |
| SSH keys | `~/.ssh/id_ed25519` present |
| Disk free on `/home` | About 284 GB available of 475 GB |
| Host RAM | 14 GiB total, about 5.1 GiB available at audit time |
| Serial devices (Phase 0) | None present (`/dev/ttyUSB*`, `/dev/ttyACM*` absent) |
| Docker | 29.7.2 |
| Podman | 5.8.1 |
| Node.js | v24.18.0 |
| C compiler | GCC 16.2.1 through ccache |
| Build tools | `make`, `cmake`, `ninja`, `ld` present |
| Clang | Not found |
| QEMU for Xtensa | Not found |
| Renode | Not found |

The `dialout` membership is a useful prerequisite for serial access, but actual device
permissions were not testable because no USB serial device was attached.

## 3. Rust toolchain findings

### 3.1 Installed host toolchain

| Item | Verified value |
| --- | --- |
| rustup | 1.29.3 (2026-11-02) |
| Active toolchain | `stable-x86_64-unknown-linux-gnu` |
| rustc | 1.99.1 (2026-10-13) |
| LLVM | 23.1.1 |
| Host triple | `x86_64-unknown-linux-gnu` |
| cargo | 1.99.1 (2026-08-27) |
| Installed Rust targets | `x86_64-unknown-linux-gnu`, `riscv32imac-unknown-none-elf` |
| Installed components | cargo, clippy, rust-docs, rust-std for installed targets, rustc, rustfmt |
| Rust source component | Not installed for the stable host toolchain |
| Cargo configuration | No `~/.cargo/config.toml` or `~/.cargo/config` |
| Additional cargo binaries | None; `~/.cargo/bin` contains rustup shims only |

### 3.2 Important limitation

The installed `riscv32imac-unknown-none-elf` target is for RISC-V devices such as ESP32-C3/C6
class chips. It is **not** applicable to the classic ESP32, which uses the Xtensa LX6 core.

Upstream stable rustup has no `xtensa-esp32-none-elf` target. A query of the stable target list
found no Xtensa or ESP targets. Therefore the installed host Rust cannot build firmware for the
target board as-is.

## 4. ESP32 and embedded tooling findings

The following were searched on `PATH` and in common installation locations:

| Tool | Status |
| --- | --- |
| `espflash` | Not found |
| `espmonitor` | Not found |
| `cargo-espflash` | Not found |
| `cargo-espmonitor` | Not found |
| `probe-rs` | Not found |
| `cargo-probe-rs` | Not found |
| `espup` | Not found |
| `esp-idf` | Not found |
| `idf.py` | Not found |
| `xtensa-esp32-elf-gcc` | Not found |
| `xtensa-esp-elf-gcc` | Not found |
| `riscv32-esp-elf-gcc` | Not found |
| `openocd` | Not found |
| `esptool` / `esptool.py` | Not found |

At the time of the Phase 0 audit, no `~/.espressif` directory, `~/esp` directory, or Xtensa
Rust toolchain directory was found. No ESP-IDF or Xtensa environment variables were set. The
Xtensa toolchain was installed later in Phase 1A; see section 11.

USB serial kernel drivers `cp210x`, `ch341`, and `ftdi_sio` were loaded, so common USB-UART
bridges should be recognized when attached. No ESP32 board was connected.

## 5. Python and asset-processing environment

| Item | Verified value |
| --- | --- |
| Python | 3.14.3 at `/usr/bin/python3` |
| pip | 26.0.1, user site under `~/.local` |
| Virtual environment tools | `uv`, `poetry`, `virtualenv`, `pipx` not found |
| NumPy | 2.4.6 |
| Pillow | 12.1.0 |
| PyYAML | 6.0.3 |
| pyserial | 3.5 |
| Matplotlib | Installed |
| OpenCV (`cv2`) | Not installed |
| SciPy | Not installed |
| scikit-image | Not installed |
| trimesh | Not installed |
| pygltflib | Not installed |
| Assimp bindings | Not installed |
| pytest | Not installed |
| rich | Not installed |

NumPy, Pillow, and PyYAML are sufficient for initial image and metadata experiments. Missing
packages are not a Phase 0 blocker. Python 3.14 is new enough that some asset-processing
libraries may lack compatible wheels; a project-local virtual environment with pinned versions
should be evaluated in a later phase. No Python packages were installed during this audit.

## 6. Network and package metadata

Network access was available during the audit. GitHub was reachable. The crates.io API
requires a User-Agent header; with one, metadata queries succeeded. The following versions were
observed on 2026-11-22. `espup` and `espflash` were subsequently installed at these versions;
`esp-hal` is now used as a pinned dependency:

| Crate | Latest observed version | Relevance |
| --- | --- | --- |
| `esp-hal` | 1.2.2 (2026-09-18) | Bare-metal `no_std` HAL; supports ESP32 |
| `espflash` | 4.7.0 (2026-10-29) | Serial flashing and monitoring |
| `espup` | 0.19.0 | Espressif Rust toolchain installer |
| `esp-idf-hal` | 0.47.0 | ESP-IDF-based alternative HAL |

`esp-hal` 1.2.2 advertises a minimum Rust version of 1.95.0 and an `esp32` feature. Its
upstream README lists the classic ESP32 among supported devices. These facts justify the
recommendation below, but the versions must be re-checked and pinned when Phase 1 begins.

## 7. Recommended firmware toolchain

### Primary recommendation: Espressif Rust fork + `esp-hal` + `espflash`

1. Use `espup` to install the Espressif Xtensa-capable Rust toolchain. This is required because
   upstream stable Rust does not ship the `xtensa-esp32-none-elf` target.
2. Use `esp-hal` with the `esp32` feature for bare-metal `no_std` firmware. This matches the
   project's minimal-runtime and no-framework goals.
3. Use `espflash` as the primary build/flash/monitor tool over the ESP32 serial bootloader.
4. Confirm the installed target name and runtime support during Phase 1; the expected target is
   `xtensa-esp32-none-elf`, but it must be verified from the installed toolchain.
5. Keep the host stable toolchain for host-side utilities and tests; use the Espressif fork for
   firmware.

This approach is preferred because the classic ESP32 is Xtensa, the installed host toolchain
cannot target it, and `esp-hal` explicitly supports ESP32 with a `no_std` model. It also avoids
pulling in FreeRTOS and the larger ESP-IDF build/runtime stack by default.

**Status: implemented in Phase 1A.** The installed Xtensa Rust 1.97.0.0 toolchain and
`esp-hal` 1.2.2 produced a linked `xtensa-esp32-none-elf` firmware image. See
`docs/TOOLCHAIN.md` for exact commands and versions.

### Alternative: ESP-IDF-based Rust

`esp-idf-hal` and the ESP-IDF ecosystem are more mature in some peripheral areas. However, they
bring FreeRTOS, the ESP-IDF build system, and a larger dependency/runtime surface. That does not
align with the bare-metal, minimal-runtime objective. ESP-IDF may be useful later as a
reference implementation or fallback for a specific peripheral, but it is not the primary
choice.

### Not recommended as the primary path

- Upstream stable Rust alone: no Xtensa target support.
- `probe-rs`: not installed, and serial flashing through `espflash` is the practical ESP32
  workflow for this project.
- A general-purpose game engine or graphics framework: contrary to project goals.

## 8. Prerequisites: resolved and still missing

Resolved in Phase 1A:

1. Espressif Xtensa Rust toolchain installed and pinned to 1.97.0.0.
2. `espflash` 4.7.0 installed.
3. `rust-src` installed for the Xtensa toolchain.
4. Minimal `no_std` firmware created and linked.

Still missing:

1. A connected ESP32-WROOM-32 board through a known-good 3.3 V USB-UART adapter.
2. Confirmed serial device permissions with the adapter attached.
3. Recorded board, module, flash, display, and pin-map details.
4. Verification of the exact display controller variant and panel offsets.
5. On-hardware flashing, boot, UART, runtime memory, and CPU-clock measurements.
6. A documented asset-pipeline Python environment for later phases; no package installation is
   needed now.

The absence of `esptool`, OpenOCD, QEMU for Xtensa, and Renode is not a blocker for the planned
serial flashing workflow, but it limits alternative debugging and emulation options.

## 9. Changes made during Phase 0

- Created `README.md`.
- Created `docs/PROJECT_VISION.md`.
- Created `docs/HARDWARE.md`.
- Created `docs/PHASES.md`.
- Created `docs/ENGINEERING_RULES.md`.
- Created `docs/ENVIRONMENT_AUDIT.md`.
- Initialized a Git repository on branch `main`.

During Phase 0, no commits were created and no packages, toolchains, system settings,
repositories, or hardware were modified. Phase 1A changes are recorded in section 11.

## 10. Audit limitations

- No ESP32 board or display was connected, so no hardware claims are verified locally.
- The target build was attempted and succeeded, but no firmware was flashed or executed.
- No runtime memory measurement or benchmark was run.
- Published crate versions are point-in-time observations and may change.
- Memory and display figures in `docs/HARDWARE.md` are specifications or arithmetic estimates,
  not measurements for this project. Link-time firmware facts are recorded separately in
  `docs/MEMORY_BASELINE.md`.

## 11. Phase 1A installation and verification

| Item | Result |
| --- | --- |
| `espup` | 0.19.0, installed user-locally with `cargo install --locked` |
| `espflash` | 4.7.0, installed user-locally with `cargo install --locked` |
| Xtensa Rust | 1.97.0.0, `rustc 1.97.0-nightly (8ea53bcd7 2026-07-08)` |
| Xtensa Cargo | `1.97.0-nightly (c980f4866 2026-06-30)` |
| Xtensa LLVM | 21.1.3 |
| Xtensa GCC | 16.1.0, crosstool-NG `esp-16.1.0_20260609` |
| Target | `xtensa-esp32-none-elf`, present in the Xtensa target list |
| Toolchain path | `~/.rustup/toolchains/esp` |
| Environment export | `~/.espressif/export-esp.sh` |
| `rust-src` | Present in the Xtensa sysroot |
| Dependency resolution | Successful; `Cargo.lock` contains 151 packages |
| Firmware build | Successful with `cargo build --release --locked` |
| Firmware link | Successful; ELF produced for `xtensa-esp32-none-elf` |
| Linker map | Generated at `target/xtensa-esp32-none-elf/release/e32-degeneration.map` |
| Offline image | 84,688-byte `app-image`; 150,224-byte merged unpadded image |
| Serial ports | Initial Phase 1A: none. Final checkpoint: `/dev/ttyUSB0` CP2102 USB-UART bridge detected, not accessed |
| Flashing / execution | Not attempted; no `board-info`, flash, or monitor command was run |
| Checkpoint re-verification | Release build, locked build, Clippy, map, and image generation all passed on 2026-11-22 |

At the final audit, `/dev/ttyUSB0` was mode `0666`, owned by `root:dialout`. `getent group
dialout` lists `ajay`, but the current process group list does not include `dialout`; a fresh
login may be needed for group-based access in Phase 1B. The device was not opened.

No `sudo` was used. No system packages, Fedora settings, or shell profiles were modified. The
only environment setup is the per-shell export file generated by `espup`.
