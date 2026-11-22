# Memory Baseline

## 1. Scope

This document records link-time memory facts for the Phase 1A firmware. These are derived from
the linker map, ELF section headers, program headers, and `espflash save-image` output. They
are not runtime measurements and do not represent free heap or measured stack usage.

Build: `cargo build --release --locked`

Target: `xtensa-esp32-none-elf`

Checkpoint re-verification: 2026-11-22 UTC. Release build, locked build, Clippy with
`-D warnings`, linker-map generation, and merged-image generation all succeeded.

## 2. Linker-script regions

The `esp-hal` 1.2.2 ESP32 linker script exposes the following regions. These are capacities,
not measured free memory.

| Region | Origin | Length | Purpose |
| --- | --- | --- | --- |
| `reserved_cache_seg` | `0x40070000` | 64 KB | Flash cache |
| `vectors_seg` | `0x40080000` | 1 KB | Vectors |
| `iram_seg` | `0x40080400` | 128 KB - 0x400 (130,048 B) | Instruction RAM |
| `dram_seg` | `0x3FFB0000` | 192 KB (196,608 B) | Main data RAM |
| `reserved_rom_data_pro` | `0x3FFE0000` | 1,088 B | ROM data |
| `reserved_rom_data_app` | `0x3FFE3F20` | 1,072 B | ROM data |
| `reserved_rom_stack_pro` | `0x3FFE1320` | 11,264 B | ROM stack |
| `reserved_rom_stack_app` | `0x3FFE5230` | 11,264 B | ROM stack |
| `dram2_seg` | `0x3FFE7E30` | 98,768 B | Remaining DRAM region |
| `irom_seg` | `0x400D0020` | 3 MB - 0x20 | Flash-mapped instructions |
| `drom_seg` | `0x3F400020` | 4 MB - 0x20 | Flash-mapped read-only data |
| `rtc_fast_iram_seg` | `0x400C0000` | 8 KB | RTC fast instruction RAM |
| `rtc_fast_dram_seg` | `0x3FF80000` | 8 KB | RTC fast data RAM |
| `rtc_slow_seg` | `0x50000000` | 8 KB | RTC slow data RAM |

The `irom` and `drom` lengths are linker capacities. They overlap the nominal flash address
space and are not the application partition budget. The actual image partition reported by
`espflash` is documented below.

## 3. Section placement

| Section | Size | VMA | Region |
| --- | ---: | --- | --- |
| `.vectors` | 1,024 B | `0x40080000` | `vectors_seg` |
| `.rwtext` | 4,892 B | `0x40080400` | `iram_seg` |
| `.data` | 1,848 B | `0x3FFB0000` | `dram_seg` |
| `.bss` | 104 B | `0x3FFB0738` | `dram_seg` |
| `.noinit` | 0 B | `0x3FFB07A0` | `dram_seg` |
| `.stack` | 194,656 B | `0x3FFB07A0` | `dram_seg` |
| `.flash.appdesc` | 256 B | `0x3F400020` | `drom_seg` |
| `.rodata` | 6,716 B | `0x3F400120` | `drom_seg` |
| `.text` | 19,069 B | `0x400D0020` | `irom_seg` |

RTC sections are all zero bytes in this build:

- `.rtc_fast.text`: 0
- `.rtc_fast.data`: 0
- `.rtc_fast.bss`: 0
- `.rtc_fast.persistent`: 0
- `.rtc_slow.text`: 0
- `.rtc_slow.data`: 0
- `.rtc_slow.bss`: 0
- `.rtc_slow.persistent`: 0

Key linker symbols:

| Symbol | Value |
| --- | --- |
| `_data_start` | `0x3FFB0000` |
| `_data_end` / `_bss_start` | `0x3FFB0738` |
| `_bss_end` / `_stack_end` | `0x3FFB07A0` |
| `_stack_start` | `0x3FFE0000` |
| `_rwtext_start` | `0x40080400` |

## 4. Region utilization at link time

| Region | Capacity | Used by sections | Interpretation |
| --- | ---: | ---: | --- |
| `vectors_seg` | 1,024 B | 1,024 B | Full; fixed vector table |
| `iram_seg` | 130,048 B | 4,892 B | 3.76% of IRAM capacity |
| `dram_seg` | 196,608 B | 196,608 B | 100% assigned |
| `dram2_seg` | 98,768 B | 0 B | No sections; not an initialized heap |
| RTC fast IRAM | 8,192 B | 0 B | Unused |
| RTC fast DRAM | 8,192 B | 0 B | Unused |
| RTC slow | 8,192 B | 0 B | Unused |

The `dram_seg` figure needs interpretation:

- static `.data` + `.bss` = 1,848 + 104 = 1,952 B (0.99% of `dram_seg`)
- `.stack` reserves the remaining 194,656 B (99.01% of `dram_seg`)
- the stack reservation is not proof that 194,656 B is being actively used at runtime
- no heap is initialized in `dram_seg`
- `dram2_seg` is unused by this build and is not automatically available as a heap

The linker map shows an empty `.dram2_uninit` section. Any future heap or large buffer strategy
must explicitly account for which region it uses and must be measured at runtime.

## 5. Flash and image usage

| Item | Size | Notes |
| --- | ---: | --- |
| `.text` | 19,069 B | Instructions in flash-mapped IROM |
| `.rodata` | 6,716 B | Read-only data in flash-mapped DROM |
| `.flash.appdesc` | 256 B | Application descriptor |
| `.rwtext` | 4,892 B | IRAM-resident code in the image |
| `.data` | 1,848 B | Initialized data in the image |
| Application image (`app-image`) | 84,688 B | Raw application image |
| Merged image, unpadded | 150,224 B | Bootloader + partition table + app |
| Merged image, 4 MB padded | 4,194,304 B | Padded to requested flash size |
| ELF with debug info | 1,851,652 B | Not representative of flash usage |

`espflash save-image` reported:

```text
App/part. size: 84,688/4,128,768 bytes, 2.05%
```

The 4,128,768-byte app partition is the default partition table used offline by `espflash`
4.7.0. It has not been verified on hardware. A production partition layout will be defined in
a later phase, after the asset budget is known.

The ELF contains approximately 1.8 MB of debug sections. It should not be used as the flash
size estimate. The application image and merged image are the relevant link-time outputs.

## 6. Metric classification

| Class | Values | Status |
| --- | --- | --- |
| Actual compiled section sizes | `.text` 19,069 B; `.rodata` 6,716 B; `.data` 1,848 B; `.bss` 104 B; `.rwtext` 4,892 B; `.vectors` 1,024 B; `.flash.appdesc` 256 B | Measured from ELF and map |
| Linker reservations | `.stack` 194,656 B; `dram_seg` 196,608 B total; `dram2_seg` 98,768 B unused | Linker map only |
| Flash image sizes | App image 84,688 B; merged unpadded 150,224 B; merged 4 MB padded 4,194,304 B | `espflash save-image` output |
| ELF file size | 1,851,652 B including debug sections | Not a flash-size estimate |
| Runtime memory | Free heap, stack high-water, runtime region availability | Not measured; hardware required |
| CPU timing | Clock configuration, cycle counts, frame timing | Not measured; hardware required |

## 7. Dependency and allocator baseline

Direct dependencies:

| Crate | Version | Selected features |
| --- | --- | --- |
| `esp-hal` | 1.2.2 | `esp32` |
| `esp-backtrace` | 0.20.0 | `esp32`, `panic-handler`, `println` |
| `esp-println` | 0.18.0 | `esp32` |
| `esp-bootloader-esp-idf` | 0.6.0 | `esp32` |

`Cargo.lock` resolves 151 packages. The compiled build graph uses only the ESP32 PAC
(`esp32` 0.41.0); optional PACs for other chips may appear in the lockfile but are not built.

Transitive feature notes:

- `esp-hal` enables its default `rt`, `exception-handler`, and `float-save-restore` features.
- `esp-bootloader-esp-idf` enables its default validation and `esp-storage` support.
- `esp-storage` causes `esp-hal`'s `unstable` and `__sdmmc` features to appear in the feature
  graph. This is transitive image/storage support, not a display, network, or allocator stack.
- No `esp-alloc`, `esp-wifi`, `esp-radio`, Bluetooth, audio, or graphics dependency is present.

Heap and allocator status:

- No allocator is initialized.
- No `esp-alloc` dependency is present.
- No `malloc`, `free`, `calloc`, or `realloc` symbols are linked.
- The `_AllocAException` symbol is Xtensa exception machinery, not a heap allocator.
- `dram2_seg` is unused and is not an initialized heap.

## 8. What is not yet known

- Actual free memory at runtime
- Actual stack high-water mark
- Whether `dram2_seg` can be used by a future allocator without additional initialization
- Real flash size, flash mode, and partition table on the board
- CPU clock configuration and its effect on timing
- DMA-capable memory placement for future display work
- Runtime behavior of the UART diagnostic path

These require hardware. A CP2102 USB-UART bridge was detected at the final checkpoint audit, but
it was not accessed, so runtime measurement is still pending. No runtime allocator, memory
benchmark suite, or display buffer strategy has been added in Phase 1A.

## 9. Reproduction commands

```bash
. "$HOME/.espressif/export-esp.sh"

cargo build --release --locked

cargo rustc --release --locked -- \
  -C link-arg=-Wl,-Map=target/xtensa-esp32-none-elf/release/e32-degeneration.map

xtensa-esp-elf-size -A target/xtensa-esp32-none-elf/release/e32-degeneration
xtensa-esp-elf-readelf -S -l target/xtensa-esp32-none-elf/release/e32-degeneration
xtensa-esp-elf-nm -n target/xtensa-esp32-none-elf/release/e32-degeneration
```
