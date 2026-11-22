# Toolchain

## 1. Selected toolchain

The classic ESP32 uses the Xtensa LX6 core, not RISC-V. Upstream stable Rust does not include
the `xtensa-esp32-none-elf` target, so Phase 1A uses the Espressif Rust fork installed through
`espup`.

| Component | Verified version | Source / path |
| --- | --- | --- |
| Host Rust | 1.99.1 stable | rustup, host only |
| Host Cargo | 1.99.1 stable | rustup, host only |
| `espup` | 0.19.0 | crates.io, installed with `--locked` |
| `espflash` | 4.7.0 | crates.io, installed with `--locked` |
| Xtensa Rust | 1.97.0.0 | esp-rs/rust-build release `v1.97.0.0` |
| Xtensa `rustc` | `1.97.0-nightly (8ea53bcd7 2026-07-08)` | `~/.rustup/toolchains/esp` |
| Xtensa Cargo | `1.97.0-nightly (c980f4866 2026-06-30)` | `~/.rustup/toolchains/esp` |
| Xtensa LLVM | 21.1.3 | bundled with the Xtensa toolchain |
| Xtensa GCC | 16.1.0 | crosstool-NG `esp-16.1.0_20260609` |
| Target triple | `xtensa-esp32-none-elf` | verified in the Xtensa target list |
| `rust-src` | Installed for Xtensa Rust | required by `build-std = ["core"]` |

The Xtensa Rust release `1.97.0.0` was chosen deliberately. At installation time, releases
1.98.0.0 through 1.100.0.0 were marked pre-release on esp-rs/rust-build; `1.97.0.0` was the
current stable release and is the version pinned by `esp-hal` 1.2.2 CI.

## 2. Firmware dependency pins

| Crate | Version | Purpose |
| --- | --- | --- |
| `esp-hal` | 1.2.2 | Bare-metal ESP32 HAL and runtime support |
| `esp-backtrace` | 0.20.0 | Panic handler and backtrace support |
| `esp-println` | 0.18.0 | UART diagnostic output |
| `esp-bootloader-esp-idf` | 0.6.0 | ESP-IDF application descriptor and image metadata |

`Cargo.lock` pins the resolved transitive dependency graph. The project does not use
`esp-alloc`, an RTOS, Wi-Fi, Bluetooth, audio, or a graphics engine.

## 3. Installation method

All tools were installed user-locally. No `sudo`, system packages, Fedora changes, or shell
profile edits were made.

```bash
cargo +stable install espup --version 0.19.0 --locked
cargo +stable install espflash --version 4.7.0 --locked

mkdir -p "$HOME/.espressif"

espup install \
  --targets esp32 \
  --toolchain-version 1.97.0.0 \
  --skip-version-parse \
  --crosstool-toolchain-version 16.1.0_20260609 \
  --export-file "$HOME/.espressif/export-esp.sh"
```

`--targets esp32` installs only the Xtensa compiler, LLVM, and Xtensa GCC required by the
classic ESP32. It does not install the RISC-V toolchain already present on the host.

## 4. Environment activation

The Xtensa GCC and LLVM library paths are not added to the shell automatically. Activate them
in every new shell:

```bash
. "$HOME/.espressif/export-esp.sh"
```

The generated export file contains:

```text
export PATH="$HOME/.rustup/toolchains/esp/xtensa-esp-elf/esp-16.1.0_20260609/xtensa-esp-elf/bin:$PATH"
export LIBCLANG_PATH="$HOME/.rustup/toolchains/esp/xtensa-esp32-elf-clang/esp-21.1.3_20260408/esp-clang/lib"
```

The project selects the Xtensa toolchain through `rust-toolchain.toml`:

```toml
[toolchain]
channel = "esp"
```

The Rust toolchain name is `esp`. The exact installed compiler version is recorded above and
is reported by `rustc +esp -vV`. `rustup target list --toolchain esp` does not work for this
custom toolchain; verify the target with:

```bash
rustc +esp --print target-list | grep '^xtensa-esp32-none-elf$'
```

## 5. Project configuration files

- `rust-toolchain.toml` selects the `esp` toolchain.
- `.cargo/config.toml` selects `xtensa-esp32-none-elf`, supplies the ESP32 linker script and
  startup flags, defines the `espflash` runner, and enables `build-std = ["core"]`.
- `Cargo.toml` pins direct firmware dependencies and release profile settings.
- `Cargo.lock` pins the resolved dependency graph.

## 6. Build commands

```bash
. "$HOME/.espressif/export-esp.sh"
cargo build --release --locked
```

Generate a linker map:

```bash
cargo rustc --release --locked -- \
  -C link-arg=-Wl,-Map=target/xtensa-esp32-none-elf/release/e32-degeneration.map
```

Inspect the ELF:

```bash
xtensa-esp-elf-size -A target/xtensa-esp32-none-elf/release/e32-degeneration
xtensa-esp-elf-readelf -S -l target/xtensa-esp32-none-elf/release/e32-degeneration
xtensa-esp-elf-nm --size-sort --print-size target/xtensa-esp32-none-elf/release/e32-degeneration
```

Generate an offline application or merged image without hardware:

```bash
espflash save-image --chip esp32 --flash-size 4mb --skip-padding \
  target/xtensa-esp32-none-elf/release/e32-degeneration \
  target/xtensa-esp32-none-elf/release/app-image
```

## 7. Flashing and monitoring

The configured Cargo runner is:

```text
espflash flash --monitor --chip esp32
```

When hardware is connected and approved:

```bash
. "$HOME/.espressif/export-esp.sh"
cargo run --release --locked
```

Manual alternatives:

```bash
espflash list-ports
espflash board-info
espflash flash --monitor --chip esp32 \
  target/xtensa-esp32-none-elf/release/e32-degeneration
```

No serial device was attached during initial Phase 1A setup. During the final checkpoint audit,
`espflash list-ports` detected `/dev/ttyUSB0` as a CP2102 USB-UART bridge. No `board-info`,
flash, or monitor command was executed against hardware.

## 8. Reproducibility notes

- Tool versions are pinned explicitly; `espup` and `espflash` were installed with `--locked`.
- The Xtensa release is pinned to `1.97.0.0`, not resolved as "latest".
- The GCC release is pinned to `16.1.0_20260609`.
- Direct firmware dependencies use exact `=x.y.z` versions.
- `Cargo.lock` is retained for the firmware package.
- The generated `Cargo.lock` reports 151 packages and is retained for review and version
  control.
- The exact Xtensa `rustc` and LLVM versions are recorded above.

Remaining reproducibility limits:

- `espup` downloads toolchain archives from GitHub releases; no checksum manifest is currently
  recorded.
- `rust-toolchain.toml` selects the named `esp` toolchain, not a versioned toolchain name. The
  exact version is enforced by the documented installation command and audit records.
- Build reproducibility across hosts still needs to be tested in a later phase.
