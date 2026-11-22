# Hardware

## 1. Fact classification

This document separates three kinds of information:

- **Verified locally**: observed on the development machine during Phase 0 or Phase 1A.
- **Manufacturer/class specification**: published or commonly documented for the named part,
  but not yet verified on our board.
- **Must measure**: unknown or board-dependent behavior that must be established with hardware
  tests before it is used in a design argument.

No performance number in this document is a measured result for this project.

## 2. Target hardware

| Item | Target | Status |
| --- | --- | --- |
| Module | ESP32-WROOM-32 | Specified, not physically inspected |
| MCU | Classic ESP32, Xtensa LX6, dual core | Manufacturer specification |
| Target clock | 240 MHz | Target; actual configuration and stability must be verified |
| SRAM | 520 KB nominal | Manufacturer specification; usable amount by region must be measured |
| PSRAM | None | Constraint |
| Flash | 4 MB nominal SPI flash | Module variant must be confirmed |
| Display | 1.8-inch ST7735 TFT | Specified |
| Display resolution | 160 x 128 | Specified; rotation and offsets must be confirmed |
| Display format | RGB565 | Specified |
| Audio | Excluded | Project constraint |

The exact board, module revision, flash part, display controller variant, wiring, and power
path are not yet known to this repository. They must be recorded before firmware bring-up.

## 3. Processor and memory

### 3.1 CPU

- Classic ESP32, dual-core Xtensa LX6.
- Target clock 240 MHz. The ESP32 supports multiple CPU frequencies; the actual configured
  frequency must be read back or measured.
- Single-precision hardware floating point is part of the ESP32 design. Double-precision
  operations are expected to be software-assisted and must not be treated as cheap.
- There is no general-purpose GPU. All rendering work is CPU work plus the display SPI link.
- The two cores share memory and peripherals. Dual-core use introduces synchronization,
  cache, and scheduling costs; it is not assumed to be a win.
- Code and constant data may execute or be fetched through the flash cache. Cache behavior
  affects performance and must be considered in benchmarks.

### 3.2 SRAM reality

The nominal 520 KB SRAM is not one contiguous allocator-friendly block. ESP32 memory is split
across multiple regions with different capabilities:

- instruction memory and data memory have different placement rules
- some regions are accessible by DMA and some are not
- the ROM and RTC memories are separate from the main SRAM
- the linker script and runtime reserve space for stacks, boot state, and static data
- heap availability after boot is smaller than the nominal total
- fragmentation can make a large nominal heap unable to satisfy a large contiguous request

For planning purposes, treat the following as unverified starting points, not budgets:

| Resource | Nominal figure | Planning note |
| --- | --- | --- |
| Main SRAM | 520 KB total | Not a single heap; measure free regions at runtime |
| ROM | 448 KB | Fixed chip ROM; not general-purpose application RAM |
| RTC fast memory | Typically about 8 KB | Separate low-power region; constraints apply |
| RTC slow memory | Typically about 8 KB | Separate low-power region; constraints apply |
| External PSRAM | None | No expansion available |

Phase 1A produced a linker map and a link-time memory baseline in
[docs/MEMORY_BASELINE.md](MEMORY_BASELINE.md). The runtime memory-region report still requires
hardware. Until that exists, no subsystem may assume a specific free-heap figure.

### 3.3 Flash reality

The module is specified with 4 MB of SPI flash. That capacity is shared by:

- the second-stage bootloader
- the partition table
- the application image
- NVS or configuration storage
- any asset partitions or embedded asset blobs
- alignment, headers, checksums, and filesystem or partition overhead

The usable asset budget is therefore smaller than 4 MB and must be computed from the final
partition layout. Flash reads have different costs depending on whether data is memory-mapped
through the cache or read through an explicit flash API.

## 4. Display

### 4.1 Panel and controller

The target is a 1.8-inch ST7735 TFT operated at 160 x 128 in RGB565.

Important unknowns:

- exact controller variant (for example ST7735S, ST7735R, or a compatible clone)
- native glass orientation and visible window
- column/row offsets required after rotation
- color order and byte order
- reset, chip-select, data/command, and backlight polarity
- maximum reliable SPI clock for the specific module and wiring

The ST7735 family has internal display RAM larger than the visible 128 x 160 area on many
modules (commonly 132 x 162). Initialization must use the correct offsets for the actual panel.
Do not assume that a driver written for one ST7735 module works unchanged on another.

### 4.2 Pixel and bandwidth arithmetic

For one full 160 x 128 RGB565 frame:

- pixels: `160 * 128 = 20,480`
- bits: `20,480 * 16 = 327,680`
- bytes: `40,960`

This means one full framebuffer is 40,960 bytes, about 7.7 percent of the nominal 520 KB SRAM
before any other use. That does not prove a full framebuffer is the right design; it only
establishes the raw size.

Theoretical SPI transfer ceilings, assuming zero command overhead, perfect bus utilization,
and no CPU stalls:

| SPI clock | Full-frame transfer | Equivalent maximum frames/s |
| --- | --- | --- |
| 10 MHz | 32.768 ms | about 30.5 |
| 15 MHz | 21.845 ms | about 45.8 |
| 20 MHz | 16.384 ms | about 61.0 |
| 26 MHz | 12.603 ms | about 79.3 |
| 40 MHz | 8.192 ms | about 122.1 |
| 80 MHz | 4.096 ms | about 244.1 |

These are arithmetic ceilings, not achievable project performance. Real frames include
initialization, window commands, CPU rendering, synchronization, and bus contention. The
ST7735 datasheet timing and the physical module's signal integrity may limit the usable clock
well below the higher rows. The actual maximum stable clock must be measured.

At 240 MHz, a 60 Hz frame budget is 4,000,000 CPU cycles, and a 30 Hz budget is 8,000,000
cycles. Those cycles must cover all CPU work; the SPI transfer can overlap only if the design
and DMA support it. This is a budget framing, not a performance claim.

### 4.3 Display strategy is not decided

Full framebuffer, partial framebuffer, tiled rendering, scanline rendering, and direct streaming
are all candidates. The choice depends on measured SRAM availability, SPI throughput, CPU cost,
tearing behavior, and the renderer prototype. No strategy is selected as of Phase 1A.

## 5. Interfaces and board-level concerns

- Display connection is expected to be SPI with separate data/command and reset lines, plus a
  backlight control. Exact pins are board-dependent and not yet recorded.
- Flashing and diagnostics are expected over UART through a USB-to-serial bridge. The host has
  kernel support loaded for CP210x, CH34x, and FTDI adapters. No adapter was connected during
  initial Phase 0/1A work; a CP2102 bridge was detected during the final checkpoint audit but
  was not accessed.
- The host user is a member of the `dialout` group, which is the usual prerequisite for serial
  device access on this Linux system. A CP2102 bridge was detected at the final checkpoint;
  access and permissions must still be confirmed before Phase 1B.
- JTAG debugging is optional and not part of the primary workflow. The primary workflow will
  use the ESP32 serial bootloader.
- Power stability, brownout behavior, and peak current during flash and radio activity matter.
  Wi-Fi and Bluetooth are not part of this project and should not be enabled by default.

## 6. Audio

Audio is permanently excluded. Do not add audio drivers, audio assets, audio codecs, or audio
timing dependencies to the project.

## 7. Hardware risk register

| Risk | Consequence | Mitigation |
| --- | --- | --- |
| Module is not a genuine 4 MB WROOM-32 | Flash or memory assumptions fail | Read module marking and flash JEDEC ID |
| Display is a clone or different ST7735 variant | Wrong offsets, colors, or init sequence | Identify controller and panel; capture init behavior |
| No USB-UART adapter or cable | Cannot flash or observe boot | Provide a known-good 3.3 V adapter |
| Unstable SPI at high clock | Corrupted frames or intermittent failure | Sweep clock and validate with patterns |
| SRAM region constraints | Large buffers fail despite nominal free memory | Linker map plus runtime region probe |
| Flash cache misses | Unexpected CPU slowdown | Keep hot code/data placement in mind; benchmark |
| Power or signal integrity issues | Resets, brownouts, display glitches | Decoupling, short leads, conservative clock |
| Board wiring unknown | Bring-up blocked | Record a pin map before firmware work |

## 8. Required hardware measurements before design commitments

1. Board and module identification, chip revision, MAC, and flash JEDEC ID.
2. Confirmed flash size and partition layout.
3. Actual CPU clock configuration and stability at the target frequency.
4. Linker map and runtime report of usable memory regions, stacks, and static usage.
5. Maximum stable display SPI clock with the actual wiring.
6. Display offset, rotation, color order, and byte order for the actual panel.
7. Full-frame and partial-update transfer timings, with and without DMA if available.
8. Frame-time cost of representative CPU work at the target clock.
9. Stack high-water marks under worst-case call paths.
10. Thermal and power behavior during sustained rendering and flash access.

Until these are recorded, the project will use conservative assumptions and explicit
uncertainty rather than invented budgets.
