# Hardware

## 1. Fact classification

This document separates four kinds of information:

- **Verified locally or on target**: observed on the development machine during Phase 0/1A or on
  the physical ESP32 during Phase 1B.
- **Manufacturer/class specification**: published or commonly documented for the named part,
  but not yet verified on our board.
- **Source-code-confirmed reference**: established by the existing GBA emulator source, but not
  independently verified against the physical E32 board.
- **Must measure**: unknown or board-dependent behavior that must be established with hardware
  tests before it is used in a design argument.

CPU clock, CCOUNT, stack snapshot, and boot stability values in section 3.4 are measured on the
physical target. No rendering, frame-time, or sustained-performance benchmark has been measured
yet.

## 2. Target hardware

| Item | Target | Status |
| --- | --- | --- |
| Module | ESP32-WROOM-32 | Chip identified as ESP32 rev v3.1; module marking not inspected |
| MCU | Classic ESP32, Xtensa LX6, dual core | Manufacturer specification |
| Target clock | 240 MHz | Verified at runtime at 240 MHz; sustained-load stability pending |
| SRAM | 520 KB nominal | Manufacturer specification; usable amount by region must be measured |
| PSRAM | None | Constraint |
| Flash | 4 MB nominal SPI flash | 4 MB detected and booted; flash JEDEC ID pending |
| Display | 1.8-inch ST7735 TFT | Specified |
| Display resolution | 160 x 128 (WxH, landscape) | Specified; offsets and orientation must be confirmed |
| Display format | RGB565 | Specified |
| Audio | Excluded | Project constraint |

A provisional display wiring and initialization baseline has been recovered from the existing
GBA emulator source. It is recorded in section 4.2 as a source-code-confirmed reference, not as
independent physical verification. The exact board revision, flash part, display controller
variant, header positions, backlight wiring, and power path still require inspection.

## 3. Processor and memory

### 3.1 CPU

- Classic ESP32, dual-core Xtensa LX6.
- Runtime CPU clock verified at 240 MHz by HAL readback and three CCOUNT measurements; see
  section 3.4. Sustained stability under future renderer load remains to be measured.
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
[docs/MEMORY_BASELINE.md](MEMORY_BASELINE.md). Phase 1B produced a runtime stack-pointer snapshot
and verified the linker stack bounds. A runtime free-memory region report and stack high-water
measurement remain pending. Until those exist, no subsystem may assume a specific free-heap
figure.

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

### 3.4 Verified runtime baseline

Measured on the physical ESP32 during Phase 1B with the Step 6B diagnostic firmware. The firmware
was applied with an application-only update at offset `0x10000`.

#### CPU clock

| Measurement | Result |
| --- | --- |
| Requested CPU clock | 240 MHz |
| HAL runtime CPU clock | 240 MHz |
| Crystal clock | 40 MHz |
| CCOUNT sample 0 | 24,001,127 cycles / 100,000 us = 240.1 MHz |
| CCOUNT sample 1 | 24,000,123 cycles / 100,000 us = 240.0 MHz |
| CCOUNT sample 2 | 24,000,057 cycles / 100,000 us = 240.0 MHz |

The flash SPI interface remains 40 MHz DIO. It is a separate clock from the CPU clock.

#### Stack observation

| Item | Value |
| --- | --- |
| `_stack_start` | `0x3FFE0000` |
| `_stack_end` | `0x3FFB07A0` |
| Linker-reserved capacity | 194,656 bytes |
| SP snapshot | `0x3FFDFF60` |
| Snapshot depth | 160 bytes |
| High-water usage | Not measured |

The 194,656 bytes are linker-reserved stack capacity, not measured stack consumption. The
160-byte value is an instantaneous stack-pointer snapshot from the diagnostic run, not a
high-water mark. Worst-case stack usage for future display and renderer work remains unmeasured.

#### Application-only update and boot stability

- `espflash write-bin` wrote the 86,896-byte application image at `0x10000`.
- Sector-rounded write/erase range: `0x10000-0x25FFF`.
- The second-stage bootloader at `0x1000` and the partition table at `0x8000` were preserved.
- NVS and `phy_init` were not written or erased.
- No full-chip erase or eFuse operation was performed.
- The boot log confirmed the factory application loaded from `0x10000`.
- Approximately 32 heartbeat messages were observed over approximately 64 seconds, at the
  expected approximately two-second cadence.
- No panic, backtrace, watchdog reset, or unexpected reboot was observed after the final boot.

#### Recovery backup

| Item | Value |
| --- | --- |
| Path | `~/hardware-backups/E32_DEGENERATION/E32_DEGENERATION_esp32_rev3.1_2026-11-22.bin` |
| Size | 4,194,304 bytes |
| SHA-256 | `2c39346ca1bf4f5e737b484509238ea03ad4f18acdc4e226ed836f5cc0ffa095` |

The application-only update did not modify the recovery backup.

## 4. Display

### 4.1 Panel and controller

The target is a 1.8-inch ST7735 TFT operated at 160 x 128 (WxH, landscape) in RGB565.

Important unknowns:

- exact controller variant (for example ST7735S, ST7735R, or a compatible clone)
- native glass orientation and visible window
- column/row offsets required after rotation
- color order and byte order
- reset, chip-select, data/command, and backlight polarity
- maximum reliable SPI clock for the specific module and wiring

The ST7735 family has internal display RAM larger than the visible 160 x 128 area on many
modules (commonly 132 x 162). Initialization must use the correct offsets for the actual panel.
Do not assume that a driver written for one ST7735 module works unchanged on another.

The GBA reference in section 4.2 provides provisional software choices for initialization,
rotation, offsets, and color order. Those choices are not proof of the physical panel variant.

### 4.2 Provisional GBA hardware baseline

The existing GBA emulator project is located at `/home/ajay/esp32-dmg`. It is an Arduino ESP32
application using the Adafruit ST7735/ST7789 library. Its display configuration is the
provisional E32 hardware baseline.

This section records **source-code-confirmed reference settings**, not physical verification of
the E32 board, panel, backlight, or header connections.

#### Pin mapping

| Signal | Assignment | Evidence |
| --- | --- | --- |
| SPI SCLK | GPIO 18 | `ESP32_DMG/ESP32_DMG.ino:30`, `:1373`; `README.md:69` |
| SPI MOSI | GPIO 23 | `ESP32_DMG/ESP32_DMG.ino:31`, `:1373`; `README.md:70` |
| SPI MISO | Not connected | `ESP32_DMG/ESP32_DMG.ino:1373` passes `-1`; `README.md:72` |
| TFT CS | GPIO 27 | `ESP32_DMG/ESP32_DMG.ino:27`, `:33`, `:1373`; `README.md:66` |
| TFT DC | GPIO 26 | `ESP32_DMG/ESP32_DMG.ino:28`, `:33`; `README.md:67` |
| TFT RST | GPIO 25 | `ESP32_DMG/ESP32_DMG.ino:29`, `:33`; `README.md:68` |
| Backlight | No firmware GPIO assignment | `README.md:71`; no backlight GPIO is defined in the sketch |
| Display power | 3.3 V | `README.md:64` |
| Ground | GND | `README.md:65` |

The source location and required references are:

- GBA project: `/home/ajay/esp32-dmg`
- Display constructor: `ESP32_DMG/ESP32_DMG.ino:33`
- SPI and initialization sequence: `ESP32_DMG/ESP32_DMG.ino:1372-1377`
- Backlight wiring statement: `README.md:71`

The GBA README documents LED/BL as connected to 3.3 V, or alternatively driven through a
transistor/PWM. The firmware does not define a backlight GPIO, so backlight polarity and PWM
control are not established by the reference source.

Library evidence below refers to the installed copies under
`/home/ajay/Arduino/libraries/Adafruit_ST7735_and_ST7789_Library/` and
`/home/ajay/Arduino/libraries/Adafruit_GFX_Library/`.

#### Display settings

| Setting | Recovered value | Evidence / status |
| --- | --- | --- |
| Display | ST7735, 160 x 128 | GBA `README.md:57`; `ESP32_DMG/ESP32_DMG.ino:42-43` |
| Driver reference | Adafruit ST7735 and ST7789 Library 1.12.0 | `Adafruit_ST7735_and_ST7789_Library/library.properties:1-2` |
| Initialization variant | `INITR_BLACKTAB` | `ESP32_DMG/ESP32_DMG.ino:1375` |
| Rotation | 1 | `ESP32_DMG/ESP32_DMG.ino:1376` |
| Pixel format | RGB565 | `Adafruit_ST7735.cpp:145-146`, `COLMOD = 0x05` |
| Color order | RGB, not BGR | Final MADCTL `0xA0`; `Adafruit_ST7735.cpp:318-323` |
| Reported offsets | X = 0, Y = 0 | `Adafruit_ST7735.cpp:255-257`, `:336-337` |
| SPI mode | 0 | `Adafruit_ST77xx.h:110`; `Adafruit_SPITFT.cpp:552` |
| Bit order | MSB-first | `Adafruit_SPITFT.cpp:552` |
| SPI frequency | 32 MHz library default | `Adafruit_ST77xx.cpp:35`, `:123-132` |
| Backlight control | No GPIO; 3.3 V or external transistor/PWM | `README.md:71` |

The GBA reference and the E32 constrained port both use rotation 1
(`MADCTL 0xA0`) for a 160 x 128 landscape frame.

The initialization call sequence in the GBA project is:

```cpp
SPI.begin(TFT_SCLK, -1, TFT_MOSI, TFT_CS);
tft.initR(INITR_BLACKTAB);
tft.setRotation(1);
tft.fillScreen(ST77XX_BLACK);
```

Source: `ESP32_DMG/ESP32_DMG.ino:1372-1377`.

The Adafruit library is a behavioral reference for initialization, rotation, MADCTL, offsets,
and byte-order handling. E32 will use its own Rust implementation and will not link against the
Arduino/Adafruit driver.

The 32 MHz figure is the Adafruit library default because the GBA project does not override it.
It is **not** a validated maximum SPI clock for E32 or for the physical panel and wiring. It must
be treated as an initial configuration candidate and measured before being used as a performance
assumption.

### 4.3 Pixel and bandwidth arithmetic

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

### 4.4 Display strategy is not decided

Full framebuffer, partial framebuffer, tiled rendering, scanline rendering, and direct streaming
are all candidates. The choice depends on measured SRAM availability, SPI throughput, CPU cost,
tearing behavior, and the renderer prototype. No strategy is selected as of Phase 1A.

## 5. Interfaces and board-level concerns

- The provisional display pin map is recorded in section 4.2. It is source-confirmed from the
  GBA reference but has not been independently verified against the E32 board headers or wiring.
  The backlight has no firmware GPIO assignment in the reference.
- Flashing and diagnostics are performed over UART through a CP2102 USB-to-serial bridge at
  `/dev/ttyUSB0`. The host has kernel support for CP210x, CH34x, and FTDI adapters.
- The host user is a member of the `dialout` group. Serial access through `/dev/ttyUSB0` has
  been used successfully for application-only flashing and monitoring.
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
| Physical wiring unverified | Recovered GBA pin map may not match the actual E32 board | Verify every recovered connection against the board before firmware work |

## 8. Required hardware measurements before design commitments

1. Chip revision and MAC are verified; board/module marking and flash JEDEC ID remain pending.
2. Flash size and partition layout are confirmed by boot; flash JEDEC ID remains pending.
3. CPU clock is verified at 240 MHz; sustained stability under target workloads remains pending.
4. Linker map and stack snapshot exist; runtime free-memory regions and stack high-water remain
   pending.
5. Maximum stable display SPI clock with the actual wiring.
6. Display offset, rotation, color order, and byte order for the actual panel.
7. Full-frame and partial-update transfer timings, with and without DMA if available.
8. Frame-time cost of representative CPU work at the target clock.
9. Stack high-water marks under worst-case call paths.
10. Thermal and power behavior during sustained rendering and flash access.

Until the remaining measurements are recorded, the project will use conservative assumptions and
explicit uncertainty rather than invented budgets.

## 9. Remaining physical verification items

The GBA source establishes a provisional configuration, but the following physical details are
still unverified:

1. Confirm the E32 is the same 30-pin Espressif DevKit-style board and that GPIO18, GPIO23,
   GPIO25, GPIO26, and GPIO27 are available on exposed headers.
2. Confirm no onboard peripheral, pull-up, or alternate function conflicts with those pins.
3. Confirm the physical display is compatible with the `INITR_BLACKTAB` initialization path.
4. Confirm the actual ST7735 controller variant, panel orientation, offsets, and color order
   with test patterns.
5. Confirm the backlight connection: 3.3 V direct, transistor, or PWM, including polarity.
6. Confirm 3.3 V display power, common ground, and signal voltage levels.
7. Confirm MISO is physically unconnected and does not need to be routed.
8. Measure the maximum stable SPI clock; 32 MHz is only the Adafruit library default.
9. Confirm the physical header positions and wire continuity of the recovered mapping.
