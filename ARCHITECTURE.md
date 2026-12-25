# Architecture

This document explains how E32: DEGENERATION is put together: the constraints that shape it,
the modules that make it up, how a frame is drawn, and how assets get from a host machine onto
the device. It is meant to be readable before you dive into the source.

The project is a work in progress. Anything here can change.

## 1. Design constraints

Every decision follows from a small set of hard limits:

- **Bare-metal, `no_std`, no heap.** The firmware runs directly on the ESP32 and uses only
  statically sized storage in the render and gameplay paths.
- **No RTOS.** A single main loop drives input, update, and render. There is no scheduler.
- **160×128 RGB565 display.** The ST7735 panel is small and slow to update, so the renderer
  works in horizontal tiles instead of a full framebuffer.
- **No audio.** Audio is excluded from the design, not deferred.
- **Offline asset processing.** The device never parses general-purpose model or image
  formats. A Python tool bakes everything into one compact binary pack.
- **Measure before optimizing.** Performance claims require hardware measurements; the
  current docs separate verified facts from specifications and estimates.

## 2. High-level layout

```text
                 +--------------------------------------------------+
                 |                    main loop                     |
                 |  delay tick -> input -> update state -> render    |
                 +-----------------------------+--------------------+
                                               |
              +--------------------------------+--------------------------------+
              |                                |                                |
        +-----v------+                  +------v-------+                 +------v------+
        |  input.rs  |                  |  main.rs     |                 |  display.rs |
        | BOOT+UART  |                  | state machine|                 | ST7735 SPI  |
        +------------+                  +------+-------+                 +------+------+
                                               |                                ^
          +----------------+-------------------+----------------+               |
          |                |                   |                |               |
    +-----v-----+    +-----v------+      +-----v------+   +-----v------+        |
    | menu.rs   |    | dialogue.rs|      | gameplay.rs|   |  text.rs   |        |
    +-----+-----+    +-----+------+      +-----+------+   +------------+        |
          |                |                   |                                |
          +----------------+---------+---------+----------------+               |
                                     |                          |               |
                              +------v------+            +------v------+        |
                              |  texture.rs |            |   anim.rs   |        |
                              | pack + 4bpp |            | baked clips |        |
                              +------+------+            +------+------+        |
                                     |                          |               |
                              +------v--------------------------v------+        |
                              |                tile.rs                +--------+
                              |   bounded RGB565 tiles + depth + text  |
                              +---------------------------------------+
```

`ui.rs` provides shared helpers around `tile.rs` for tiled frame rendering and wrapped text.
`raw_sprite.rs` draws the raw RGBA4444 splash logos. `instrumentation.rs` exposes cycle and
memory-region snapshots. `math.rs` is a standalone 3D math library that is not yet linked into
the firmware.

## 3. Application state machine

`main.rs` owns a single `App` struct and a `State` enum. The flow mirrors the host reference
project:

```text
Splash (3 logos) -> PrologueTitle -> PrologueLine (x N) -> Menu
Menu -> Dialogue -> Game <-> Pause
```

- **Splash / Prologue** advance on the BOOT button or a timer.
- **Menu** handles up/down/confirm/back and starts the game.
- **Dialogue** steps through lines with portraits, then resets and enters `Game`.
- **Game** updates player and camera; **Pause** can resume, return to the menu, reset the
  level, or quit.

Each transition is logged over serial as `port_state=...`, which makes the flow observable
without attaching a debugger.

## 4. Modules

| Module | Responsibility |
| --- | --- |
| `main.rs` | Entry point, `App`/`State` machine, peripheral setup, asset loading, main loop |
| `display.rs` | ST7735 over SPI: init, address window, RGB565 tile transfer |
| `tile.rs` | Bounded 160×16 RGB565 tile buffer with per-pixel depth, triangle rasterizer, text glyphs, blits |
| `texture.rs` | `E32M` pack container, 4bpp indexed textures, palette decode, bounded texture cache |
| `anim.rs` | `E32A` baked animation pack: clips, pre-skinned frames, indices, UVs, materials |
| `gameplay.rs` | Flat-plane scene, follow camera, player movement, animation state, HUD |
| `menu.rs` | Title and main menu rendering and input |
| `dialogue.rs` | Portrait + text dialogue screens |
| `text.rs` | Baked UTF-8 text table with stable indices |
| `ui.rs` | Tiled frame helper, screen fill, wrapped text |
| `raw_sprite.rs` | Raw RGBA4444 sprites for the splash logos |
| `input.rs` | BOOT button reader and serial-keyboard adapter with edge detection |
| `instrumentation.rs` | Stack and memory-region snapshots, frame metrics |
| `math.rs` | Standalone fixed-size 3D math (row-major, row vectors); not yet wired into the firmware |

Two pieces in `texture.rs` — the static `TextureCache` and `embedded_cache()` — are present but
not yet used by the runtime. They are the groundwork for streamed textures.

## 5. Input model

The BOOT button (`GPIO0`) is always available and acts as confirm/advance. A serial terminal
on the UART RX pad can also send desktop keys. Because a terminal reports characters, not key
releases, the adapter turns movement keys into short timed pulses and aim into a toggle.
`input.rs` converts raw events into `Edges` (one-shot presses) and `GameInput` (held/pulsed
movement, aim, shoot, reload).

## 6. Rendering pipeline

Rendering is **tiled**, not framebuffer-based. Each frame is split into horizontal strips
16 pixels tall (8 if the `tile16` feature is disabled):

1. `clear_tile()` fills the 160×16 color buffer with black and the depth buffer with `u16::MAX`.
2. The scene draws into the tile: the ground plane, then the character, then HUD text.
3. `display.write_rgb565_tile()` sends the strip to the ST7735 with an address window.
4. Repeat for every strip until the 128-pixel screen is covered.

The static tile buffer is `color: [u16; 2560]` plus `depth: [u16; 2560]`, about 10 KB total,
so memory use is constant regardless of scene complexity.

### Rasterization

`tile::raster_triangle` takes three projected `Vertex` values (`x`, `y`, normalized depth `z`,
perspective `w`, and UVs), plus a base color and a texture blend flag. It:

- rejects degenerate and back-facing triangles (unless two-sided),
- uses edge functions for coverage and top-left fill rules,
- interpolates depth and perspective-correct UVs,
- samples an optional 4bpp texture and writes or blends RGB565 pixels,
- updates `Stats` counters (submitted, rasterized, pixels tested/shaded, depth rejects,
  texture hits/misses).

### Camera and projection

`gameplay.rs` uses a follow camera behind the player, with a fixed field of view and aspect
ratio. `Camera::project` transforms world points into screen space and returns `None` for
geometry behind the near threshold. Depth is remapped into `0..=1` for the tile depth test.

### Text and UI

Text uses a built-in 5×7 bitmap font drawn at integer scale, so no font asset is needed.
`ui.rs` wraps long lines and renders full screens strip by strip.

## 7. Asset pipeline

A single pack, `src/assets/port_pack.bin`, is embedded with `include_bytes!`. The runtime treats
it as read-only data and looks entries up by 32-bit hash.

`tools/build_port_pack.py` builds the pack from a host reference workspace. It bakes textures,
splash logos, the text table, and animation frames at 12 fps into their runtime formats. It
requires Python and Pillow.

### Pack container (`E32M`)

| Field | Location | Meaning |
| --- | --- | --- |
| magic | `0..4` | `E32M` |
| count | offset 6 | number of entries |
| entries | offset 12, 12 bytes each | `hash u32`, `offset u32`, `size u32` |

`Pack::body(hash)` returns the bytes for an entry. Assets are addressed by stable hashes
defined in `anim.rs` and `menu.rs`.

### Texture (`0x38`-byte header)

| Field | Location |
| --- | --- |
| width / height / pitch | `0x0d`, `0x0f`, `0x11` |
| 16-entry RGBA4444 palette | `0x16` |
| 4bpp indices | `0x38` onward |

Two pixels share one byte, low nibble first. `Texture::sample` converts normalized UVs into
texel coordinates.

### Animation (`E32A`)

| Field | Location |
| --- | --- |
| magic | `0..4` = `E32A` |
| clip count / vertex count / triangle count | offsets 4, 6, 8 |
| material count | offset 10 |

After the header come triangle indices, per-corner UVs (as `f32` bits), per-triangle material
ids, material colors, and clip records (`hash`, `frame_count`, `loops`, `frame_offset`).
Frames are already skinned on the host; the runtime only applies the player position/yaw and
projects the vertices. Clips included: idle, turn, run, walkback, aim, shoot, reload.

### Raw sprite (`E32R`)

| Field | Location |
| --- | --- |
| magic | `0..4` = `E32R` |
| width / height | offsets 4, 6 |
| RGBA4444 pixels | offset 8 |

Used for the splash logos.

### Text (`TEXT`)

| Field | Location |
| --- | --- |
| count | offset 0 (`u16`) |
| offsets | offset 2 (`u16` each) |
| NUL-terminated UTF-8 | after the offset table |

Stable indices for narration, dialogue, menu labels, and objectives are defined in `text.rs`.

## 8. Memory model

- **No heap.** All runtime storage is static or stack allocated.
- **Tile storage** is a single static `TileStorage` of two 2560-entry `u16` arrays.
- **Asset pack** is a read-only `&[u8]` in flash, copied into the image at link time.
- **Static DRAM** for the release build is **17,368 bytes** (`.data` + `.bss`).
- **Main stack** reserved by the linker is **179,240 bytes**.
- **Application image** is **592,864 bytes**.

SRAM on the ESP32 is split into regions with different capabilities. The project never treats
it as one flat block, and any large buffer placement must be checked against the linker map.
See [docs/MEMORY_BASELINE.md](docs/MEMORY_BASELINE.md).

## 9. Toolchain and build

- Target: `xtensa-esp32-none-elf`, via the Espressif Rust fork (`rust-toolchain.toml`).
- HAL: `esp-hal` 1.2.2 (no FreeRTOS).
- Diagnostics: `esp-println` and `esp-backtrace` over UART.
- Image metadata: `esp-bootloader-esp-idf`.
- Math: `libm` for `sinf`/`cosf`/`sqrtf`.

See [docs/TOOLCHAIN.md](docs/TOOLCHAIN.md) for versions and commands.

## 10. Known limitations and future work

- The port has not been validated on physical hardware in this build.
- Frame timing and memory headroom on the target are unmeasured.
- `math.rs` is standalone and not yet used by the renderer.
- The texture cache in `texture.rs` is unused groundwork.
- Gameplay is a flat-plane scene with animation and HUD, not a full mission.
- The asset pack cannot be regenerated without the private host reference workspace.

Near-term work is to flash the image, verify the display and tile transfer, measure frame
timing and memory, then grow gameplay from the current scene.
