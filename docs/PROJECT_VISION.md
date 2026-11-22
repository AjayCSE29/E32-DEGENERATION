# Project Vision

## 1. What this project is

E32: DEGENERATION is an extreme embedded reengineering effort. The goal is to build a compact,
real-time 3D survival-horror experience on a classic ESP32-WROOM-32 with:

- a 240 MHz dual-core Xtensa LX6
- 520 KB nominal SRAM and no PSRAM
- 4 MB nominal SPI flash
- a 160 x 128 RGB565 ST7735 display
- no audio

The project is an independent reimplementation of an experience, not a port of an existing
binary. The code, engine, runtime, asset formats, and tooling are ours. The result should feel
deliberate and atmospheric within severe hardware limits, not imitate a large console game by
brute force.

## 2. What this project is not

- It is not an emulator, interpreter, or compatibility layer.
- It is not a direct port of an existing engine or binary.
- It is not a general-purpose game engine.
- It is not an audio project.
- It is not an excuse to import large frameworks or allocator-heavy abstractions.
- It is not a place for unmeasured performance claims.

## 3. Experience goals

The eventual target is a small, coherent, replayable 3D experience rather than a broad
content-heavy game. Priorities, in order:

1. Readable spatial navigation and camera behavior at the target frame rate.
2. A consistent low-poly visual language that fits the display and memory budget.
3. Survival-horror pacing through constrained visibility, limited resources, and deliberate
   scene composition.
4. Predictable performance and memory use on the real device.
5. Reproducible builds and reproducible asset compilation.

Exact frame-rate targets, scene sizes, texture budgets, and gameplay scope are deliberately
not fixed in Phase 0. They will be set from measured hardware capability, not guessed.

## 4. Technical pillars

### 4.1 Evidence-based optimization

Every major decision about arithmetic, memory layout, rasterization, visibility, DMA, or core
usage must be justified by measurements on the target board. A plausible optimization is not an
accepted optimization until it is measured.

### 4.2 Bare-metal, minimal runtime

The firmware should be `no_std` where practical. We will avoid an RTOS unless a measured need
justifies one. We will avoid unnecessary abstraction layers, dynamic dispatch, and hidden
allocation.

### 4.3 Static, predictable memory

Critical paths must use fixed-capacity structures. The renderer must not allocate per frame.
The memory plan must account for the ESP32's multiple SRAM regions and their constraints.
Nominal SRAM capacity is not the same as a single usable heap.

### 4.4 Offline asset compilation

Source assets are transformed offline into compact runtime formats. The device should not
parse general-purpose model or image formats at runtime. Runtime formats should be validated,
versioned, and reproducible.

### 4.5 Aggressive geometry and visibility reduction

The hardware cannot afford brute-force rendering. The design will favor low vertex counts,
strong culling, compact scene representation, and visibility strategies appropriate to small
indoor spaces. Specific algorithms remain open until prototyped and measured.

### 4.6 Determinism and reproducibility

Builds, generated assets, and benchmark procedures should be reproducible. Toolchain versions,
compiler flags, and asset compiler versions must be recorded.

## 5. Conceptual system map

This is a vocabulary for future work, not a mandate for the repository layout:

- **Platform layer**: boot, clocks, memory regions, timers, UART, SPI, display, input, panic.
- **Math layer**: fixed-point and/or floating-point primitives selected by benchmark.
- **Geometry layer**: transforms, clipping, culling, projection, screen mapping.
- **Visibility layer**: scene organization and what can be skipped.
- **Rasterizer layer**: triangle setup, coverage, depth, texturing, framebuffer strategy.
- **Texture and asset layer**: offline compiler and compact runtime formats.
- **Scene layer**: static world representation, instances, cameras, lights.
- **Game logic layer**: player, interaction, progression, AI, resource systems.
- **Profiling layer**: cycle counters, frame timing, memory probes, benchmark harness.
- **Tooling layer**: host-side asset pipeline, validators, test fixtures, analysis scripts.

Do not create all of these up front. Each is introduced only when its phase begins.

## 6. Engineering stance

We will treat the ESP32 as a small computer with awkward memory and a slow display interface,
not as a toy. That means:

- Know the memory map and linker behavior.
- Know where code executes from and where data lives.
- Know the real SPI clock and the real display update cost.
- Prefer simple, inspectable code over framework magic.
- Keep the hot path small enough to reason about.
- Use `unsafe` only with a documented invariant and a reviewable boundary.
- Benchmark competing implementations rather than assuming Rust, fixed-point, DMA, dual-core,
  or any renderer design is automatically faster.

## 7. Success criteria

The project is succeeding when all of the following are true:

1. The firmware builds reproducibly with a documented toolchain.
2. The board boots reliably and produces useful diagnostics over serial.
3. Memory use is understood by region and remains within measured budgets.
4. A scene can be rendered at a measured, stable frame rate on the real display.
5. The asset pipeline produces compact, validated runtime data from original or licensed
   sources.
6. Gameplay systems run within measured frame-time budgets without hidden allocation.
7. Performance claims are backed by recorded benchmark evidence.

## 8. Deferred decisions

The following are intentionally unresolved in Phase 0:

- Fixed-point versus floating-point arithmetic
- Framebuffer versus tiled or scanline rendering
- Display DMA strategy and SPI clock
- Exact scene representation and visibility algorithm
- Texture formats and compression
- Single-core versus dual-core runtime organization
- Input hardware and mapping
- Final frame-rate, polygon, and memory budgets
- Repository crate/module decomposition

These decisions belong to later phases, after measurement.

## 9. Legal and ethical boundary

The project must not include, extract, or redistribute copyrighted game assets. It must not
claim affiliation with the original game's owners. Only original code and original, public
domain, or compatibly licensed assets may enter the repository, with provenance recorded.

## 10. Long-term definition of done

A stable, documented, reproducible firmware image that runs a complete small 3D survival-horror
experience on the target board, with measured performance, bounded memory, original assets, and
no audio, built from a clean checkout using the documented toolchain.
