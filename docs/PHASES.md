# Phases

## 1. Phase model

The project advances through approval-gated phases. A phase is complete only when its exit
criteria are met with evidence. Performance claims require measurements on the target board.

No phase may silently absorb work from a later phase. In particular, toolchain bootstrap must
not become renderer work, and renderer work must not begin before the display and memory
baseline are measured.

## 2. Phase 0: Project reconnaissance

**Status: complete.**

### Objectives

- Inspect the development environment without changing it.
- Identify available Rust, ESP32, Python, Git, and serial tooling.
- Distinguish verified local facts from hardware specifications.
- Establish the project documentation and engineering rules.
- Initialize version control.

### Deliverables

- `README.md`
- `docs/PROJECT_VISION.md`
- `docs/HARDWARE.md`
- `docs/PHASES.md`
- `docs/ENGINEERING_RULES.md`
- `docs/ENVIRONMENT_AUDIT.md`
- Git repository initialized on `main`

### Exit criteria

- Environment findings are recorded with exact versions where available.
- Missing prerequisites and recommended toolchain are documented.
- No firmware, renderer, game logic, or asset extraction has been created.
- No system packages or toolchains have been modified.

## 3. Phase 1: Toolchain and board bootstrap

**Status: Phase 1A complete for build/link; Phase 1B pending hardware.**

### Objectives

- Install and pin the Xtensa-capable Rust toolchain and flashing tools.
- Create the minimal bare-metal firmware workspace.
- Prove the complete build, flash, boot, and serial-observation loop.
- Establish memory and timing measurement infrastructure.

### Work items

1. Install the Espressif Rust toolchain through the supported installer and record versions.
2. Install a matching flashing/monitoring tool and record its version.
3. Create a minimal `no_std` firmware for the classic ESP32 only.
4. Build a hello-world or blink image and flash it over UART.
5. Confirm serial diagnostics and panic behavior.
6. Capture and archive the linker map.
7. Add a runtime memory-region probe and stack high-water instrumentation.
8. Add a minimal cycle-counter benchmark harness.
9. Document exact build and flash commands.
10. Record board identity, flash identity, and confirmed pin map.

### Phase 1A result

Completed without hardware:

- Items 1, 2, 3, 6, and 9.
- Dependency resolution, compilation, linking, linker-map capture, and offline image generation.

Pending hardware:

- Items 4, 5, 7, 8, and 10.
- Flashing, serial diagnostics, runtime memory probe, cycle-counter baseline, board identity,
  flash identity, and pin map.
- A CP2102 USB-UART bridge was detected at the final checkpoint audit, but it was not accessed
  and no attached board was identified.

### Exit criteria

- A clean checkout builds with the documented commands. **Satisfied at build/link level.**
- The image boots reliably and produces expected serial output. **Pending hardware.**
- Linker map and runtime memory report are stored in the repository. **Linker map and link-time
  baseline stored; runtime report pending hardware.**
- CPU clock and basic timing source are verified. **Pending hardware.**
- No renderer or game mechanics have been implemented. **Satisfied.**

## 4. Phase 2: Display bring-up and bandwidth baseline

### Objectives

- Establish reliable ST7735 control on the actual panel.
- Measure real display throughput and update strategies.
- Decide nothing about the renderer until these measurements exist.

### Work items

1. Implement display reset, initialization, window addressing, and rotation.
2. Validate color order, byte order, offsets, and orientation with test patterns.
3. Measure maximum stable SPI clock.
4. Measure full-frame transfer time.
5. Measure partial-window and tiled update costs.
6. Compare blocking transfers, interrupt-driven transfers, and DMA if supported.
7. Measure tearing behavior and frame pacing options.
8. Record power and stability observations.

### Exit criteria

- Test patterns are correct and repeatable.
- A documented maximum stable SPI clock exists.
- Full-frame and partial-update costs are measured.
- A display strategy shortlist is supported by data.
- No 3D rasterizer has been committed.

## 5. Phase 3: Math and geometry microbenchmarks

### Objectives

- Determine which arithmetic and transform implementations are actually fastest on this MCU.
- Establish a geometry budget from measurements.

### Work items

1. Benchmark fixed-point versus single-precision floating point for representative operations.
2. Benchmark matrix/vector transforms, perspective projection, and clipping primitives.
3. Benchmark reciprocal, square root, normalization, and interpolation strategies.
4. Measure code size and memory cost of each candidate.
5. Define a small, testable math API with host-side reference tests.
6. Record results per compiler profile and optimization level.

### Exit criteria

- Arithmetic choices are evidence-based.
- Benchmarks are reproducible and archived.
- Math correctness tests pass on host and target.
- No full renderer has been implemented.

## 6. Phase 4: Rasterizer prototypes

### Objectives

- Build competing small rasterizer prototypes and measure them.
- Select a design that fits the measured CPU and memory budgets.

### Work items

1. Prototype triangle setup, edge functions or scanline traversal, and clipping.
2. Prototype depth handling and framebuffer formats.
3. Prototype flat, Gouraud, and textured shading as separate measured variants.
4. Prototype nearest and bilinear texture sampling as separate measured variants.
5. Measure fill-rate cost by resolution, triangle size, and overdraw.
6. Measure cache and memory behavior.
7. Validate against host-side reference images.
8. Record frame-time and memory results on hardware.

### Exit criteria

- At least two plausible rasterization strategies have been compared.
- Measured cost models exist for pixels, triangles, and overdraw.
- A strategy is selected with documented evidence.
- Game mechanics are still out of scope.

## 7. Phase 5: Offline asset pipeline

### Objectives

- Convert source assets into compact, validated runtime formats.
- Make asset generation reproducible and independent of the device.

### Work items

1. Define source asset formats and provenance requirements.
2. Define versioned runtime formats for meshes, textures, scenes, and metadata.
3. Implement validation, deterministic packing, and checksums.
4. Implement texture conversion, palette or compression experiments, and mip strategy.
5. Implement geometry reduction and quantization experiments.
6. Produce host-side preview and comparison tools.
7. Measure runtime decode and upload costs on the target.
8. Document the exact asset build command and tool versions.

### Exit criteria

- Runtime assets are generated from a clean checkout.
- Formats are documented and versioned.
- Invalid or incompatible assets fail loudly.
- No copyrighted assets are present.
- Asset sizes and runtime costs are measured.

## 8. Phase 6: Scene representation and visibility

### Objectives

- Represent compact indoor spaces and determine what can be skipped.
- Keep visibility work proportional to the measured hardware budget.

### Work items

1. Evaluate static scene representations suitable for small indoor environments.
2. Prototype candidate visibility methods and measure them.
3. Measure the cost of scene traversal, culling, and draw ordering.
4. Establish a compact runtime scene format with offline compilation.
5. Add scene validation and host-side visualization.
6. Integrate with the selected rasterizer only after both sides are independently measured.

### Exit criteria

- Scene representation and visibility approach are supported by measurements.
- Worst-case and typical-case frame costs are recorded.
- No gameplay systems have been added prematurely.

## 9. Phase 7: Game logic and content systems

### Objectives

- Build the minimum gameplay systems needed for the intended experience.
- Keep gameplay memory and frame-time costs bounded and measured.

### Work items

1. Player movement, camera control, and collision appropriate to the scene format.
2. Interaction, inventory or resource model, and progression suitable to the design.
3. Enemy or threat behavior at a scope the hardware can sustain.
4. Input handling for the chosen hardware.
5. Save/configuration strategy using a bounded, documented storage budget.
6. Frame-time and memory budgets per system.

### Exit criteria

- A complete playable loop exists on hardware.
- Gameplay systems stay within measured frame budgets.
- No dynamic allocation occurs in per-frame gameplay paths.
- Audio remains absent.

## 10. Phase 8: Integration, performance, and release discipline

### Objectives

- Integrate subsystems without violating budgets.
- Establish a reproducible release and regression process.

### Work items

1. End-to-end profiling and budget enforcement.
2. Regression benchmarks and performance gates.
3. Memory-map and stack audits.
4. Reproducible build verification from a clean checkout.
5. Final documentation of toolchain, asset pipeline, and flashing.
6. Release checklist and known-limitations document.

### Exit criteria

- Clean-checkout builds are reproducible.
- Benchmarks and memory reports are archived.
- Performance claims are traceable to measurements.
- The release contains only original or properly licensed content.

## 11. Cross-cutting benchmark protocol

All phases use the same benchmark discipline:

- Identify the exact hardware, board revision, and clock configuration.
- Record compiler, toolchain, and optimization settings.
- Separate warm-up from measured iterations.
- Report distributions, not only best-case numbers.
- Include code size and memory cost when comparing implementations.
- Keep benchmark inputs and fixtures in the repository.
- Re-run before and after significant changes.
- Never present a theoretical ceiling as a measured result.

## 12. Approval gates

| Gate | Required evidence |
| --- | --- |
| Enter Phase 1 | Phase 0 documentation accepted; permission to install tools |
| Enter Phase 2 | Build/flash/boot loop proven; memory and timing baseline recorded |
| Enter Phase 3 | Display throughput measured; panel behavior characterized |
| Enter Phase 4 | Arithmetic and geometry candidates benchmarked |
| Enter Phase 5 | Rasterizer cost model measured; asset format needs understood |
| Enter Phase 6 | Runtime asset pipeline and rasterizer baseline exist |
| Enter Phase 7 | Scene and visibility baseline meets the frame budget |
| Enter Phase 8 | Playable loop exists and subsystem budgets are known |

## 13. Immediate next milestone

Phase 1B: with hardware available, prove the flash-boot-serial loop for the Phase 1A image,
record board/chip/flash identity, verify the CPU clock, and collect runtime memory-region and
stack measurements. Do not start the renderer or display work.
