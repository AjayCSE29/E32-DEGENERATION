# Engineering Rules

These rules are project constraints, not suggestions. A change that violates them needs an
explicit, documented exception approved before merge.

## Rule 0: Legal and asset provenance

- Do not include, extract, convert, or redistribute copyrighted game assets.
- Use only original assets, public-domain assets, or assets with a compatible license.
- Record the source and license of every third-party asset.
- The project is independent and must not claim affiliation with the original game's owners.

## Rule 1: Measure before optimizing

- Do not assume Rust, `no_std`, fixed-point arithmetic, floating point, DMA, dual-core
  execution, cache configuration, or any rendering algorithm is faster.
- Establish a baseline, measure the candidate, and compare on the target board.
- A benchmark must identify the board, clock, compiler, flags, input data, and iteration
  method.

## Rule 2: No invented results

- Never fabricate, extrapolate, or present theoretical ceilings as measured performance.
- Label arithmetic estimates and datasheet limits as estimates.
- If a result has not been measured on hardware, say so explicitly.
- Preserve raw benchmark outputs and the commands that produced them.

## Rule 3: Audio is excluded

- No audio drivers, codecs, assets, mixing, timing, or dependencies.
- Do not reserve memory or frame time for audio.

## Rule 4: No allocation in critical paths

- Rendering, per-frame gameplay, and interrupt-sensitive paths must not allocate.
- Prefer stack or statically reserved storage with explicit capacity.
- Any heap use outside critical paths must have a documented upper bound and failure policy.

## Rule 5: Fixed capacity and explicit budgets

- Use fixed-capacity arrays, slices, arenas, pools, or compile-time-sized buffers for bounded
  workloads.
- Every bounded structure must define what happens on overflow: reject, clamp, drop, or fail
  loudly. Silent corruption is not acceptable.
- Memory budgets are per subsystem and must be recorded.

## Rule 6: Respect the ESP32 memory map

- Do not treat SRAM as one contiguous block.
- Do not assume all nominal SRAM is available to a single allocator.
- Do not assume a buffer is DMA-capable without verifying its region.
- Keep a current linker map and runtime memory report.
- Track static data, stacks, heap, and display buffers separately.
- Revisit placement when adding large buffers or hot code.

## Rule 7: Prefer simple, inspectable implementations

- Avoid unnecessary abstraction, dynamic dispatch, and framework indirection in hot paths.
- Keep data layouts explicit.
- Prefer code that can be read alongside its benchmark and linker map.
- Complexity must earn its place with measured benefit or clear correctness value.

## Rule 8: Minimal dependencies

- Every dependency must be necessary, maintained, and compatible with the project's goals.
- Prefer no dependency over a small convenience.
- Pin exact versions and commit the lockfile for firmware workspaces.
- Audit build scripts and transitive dependencies, especially anything that changes linking,
  startup, or memory layout.
- Do not import an existing game engine.

## Rule 9: Bare metal by default

- Firmware should be `no_std` unless a specific, measured need justifies more runtime.
- Do not add an RTOS, scheduler, or asynchronous runtime by default.
- If a larger runtime is ever considered, document the measured tradeoff first.

## Rule 10: `unsafe` is a reviewed boundary

- Every `unsafe` block must have a nearby justification stating the invariant it relies on.
- Keep unsafe code small and localized.
- Prefer safe abstractions around hardware access.
- Do not use `unsafe` to silence a correctness or ownership problem.

## Rule 11: Reproducible builds

- Pin the firmware toolchain and document installation steps.
- Pin dependency versions and commit lockfiles.
- Record compiler flags and optimization profiles.
- Asset generation must be deterministic: same inputs and tool versions produce identical
  bytes.
- A clean checkout must build with the documented commands.

## Rule 12: Benchmark discipline

- Warm up before measuring.
- Run enough iterations to report a distribution, not a single sample.
- Report median and spread where practical; keep worst-case observations visible.
- Include code size and memory cost in comparisons.
- Separate CPU time, display transfer time, and wall-clock frame time.
- Re-run benchmarks after meaningful changes.
- Store benchmark fixtures so comparisons are stable.

## Rule 13: Offline asset compilation

- The device must not parse general-purpose model, image, or scene formats at runtime.
- Convert assets offline into versioned, validated, compact runtime formats.
- Validate dimensions, counts, indices, alignment, and checksums.
- Fail the asset build on invalid input rather than producing a silently broken image.
- Keep source assets and generated assets clearly separated.

## Rule 14: Correctness before cleverness

- Hot-path code still needs tests, including host-side reference tests where possible.
- Validate edge cases: empty scenes, degenerate triangles, clipping boundaries, overflow,
  maximum counts, and malformed assets.
- Prefer explicit checked arithmetic in untrusted or boundary code.
- Do not hide failure in release builds without a documented policy.

## Rule 15: Diagnostics are part of the product

- Maintain serial boot diagnostics and a panic path that produces useful information.
- Keep cycle counters and frame timing available in development builds.
- Track stack high-water marks and memory-region usage.
- Diagnostics must not consume critical budgets in release builds unless measured and
  documented.

## Rule 16: No premature architecture

- Do not create crates, layers, traits, or abstractions for subsystems that are not being built.
- Introduce structure when a phase needs it and measurements support it.
- A small number of clear modules is preferred over a speculative framework.

## Rule 17: Phase gates are real

- Do not start renderer work before the display and memory baseline.
- Do not start gameplay work before the scene and visibility baseline.
- Do not skip a phase because it seems obvious.
- Record the evidence that satisfies each gate.

## Rule 18: Git and secrets

- Do not commit secrets, credentials, private keys, or machine-specific absolute paths.
- Keep generated build outputs out of version control unless they are intentional fixtures.
- Stage only intended files.
- Commit only when explicitly requested.
- Use clear, factual commit messages.

## Rule 19: Document decisions

- Record non-obvious design decisions and the evidence behind them.
- Include rejected alternatives when they are likely to be reconsidered.
- Update documentation when measurements invalidate earlier assumptions.
- Keep the hardware and environment audit current as the toolchain evolves.

## Rule 20: Hardware safety

- Use 3.3 V-compatible adapters and wiring.
- Verify pin functions and voltage levels before connecting peripherals.
- Avoid back-powering the board through I/O pins.
- Use conservative SPI clocks during initial bring-up.
- Record any board modification.

## Rule 21: Stop at the gate

- Inspect first.
- Document second.
- Implement only after approval.
- If a requested action would install tools, modify system configuration, or begin a later
  phase, stop and ask.

## Review checklist

Before considering a change complete:

- [ ] It does not add audio.
- [ ] It does not add copyrighted assets.
- [ ] It does not allocate in a critical path.
- [ ] It has bounded memory behavior or a documented bound.
- [ ] It does not assume contiguous SRAM or DMA capability.
- [ ] It has tests or a validation procedure.
- [ ] It has a measured justification if it claims a performance benefit.
- [ ] It updates the relevant documentation.
- [ ] It respects the current phase gate.
