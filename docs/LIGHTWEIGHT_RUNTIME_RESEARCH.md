# V2 Native Runtime — Architecture and Benchmark Plan

**Status:** Approved product direction for V2 architecture work; implementation and platform decisions remain in progress. The standalone native application is the first V2 deliverable, not an optional experiment separate from the roadmap.

Primary discussion: [Issue #42](https://github.com/VeloraTech/GLB-Viewer/issues/42). Product phases: [ROADMAP.md](../ROADMAP.md).

## Why native runtime comes first

V1 is a browser-based viewer. Its Windows launcher is written in Rust, but it starts the user's default browser and serves the viewer through a loopback-only local HTTP server. The launcher is not a native 3D rendering application, and the browser process tree remains part of the runtime cost.

V2 will add heavier capabilities: validated editor workspace, animation timelines and authoring, modeling, physics/simulation, plugins and ecosystem workflows. Adding those systems to an architecture whose startup, process and memory costs are not yet understood risks making the product unnecessarily heavy.

Therefore V2 starts with a genuinely standalone native application and a measurable lightweight foundation. Advanced editor systems follow only after the runtime is stable and its performance characteristics are understood.

## Initial platform commitment

The first desktop targets are **Windows, Linux and macOS**. These are V2 targets from the beginning, not a Windows-first product with Linux/macOS postponed until the end.

Share model loading, scene, rendering and editor logic where practical. Isolate windowing, input, filesystem integration, packaging, updates and file associations behind platform boundaries. Evaluate windowing and rendering dependencies against all three desktop OSes before locking the architecture.

The current Rust/X11 Linux prototype is a starting point only. It does not establish that the selected stack is suitable for all three desktop OSes.

Android APK and iOS IPA are future possibilities. Keep portability in mind, but do not compromise desktop deliverables or claim mobile support until touch UX, graphics, packaging, power use and real-device performance have been validated separately.

## Benchmark in parallel with implementation

The existing V1 browser-based desktop workflow is the reference baseline. Benchmark it before changing the runtime, then repeat the same measurements at each significant native milestone.

Record cold startup to first interactive frame; process count and roles; total resident memory across the complete process tree; idle/peak CPU; GPU utilization/memory where reliable; GLB read/parse time; time to first visible model; frame-time p50/p95 and spikes during orbit/pan/zoom; editor responsiveness as features arrive; shutdown/resource cleanup; and correctness of geometry, hierarchy, transforms, materials, textures, animations and exports.

### Fair comparison protocol

- Use identical GLB fixtures, hardware, OS build, display resolution and comparable visual quality.
- Record exact viewer commit, build configuration, drivers and power mode.
- Separate cold and warm runs; measure the entire process tree, including browser/WebView children.
- Run at least three times where practical and report median plus range.
- Include constrained hardware (older dual-core CPU, 8 GB RAM, integrated graphics and HDD where available) and a recommended profile.
- Record model size, geometry count, texture dimensions, materials and animation complexity.
- Publish failed tests and limitations as well as successful measurements.

Do not invent numeric performance targets before the V1 baseline exists. Use the baseline to set realistic acceptance thresholds.

## Runtime architecture questions

Evaluate native Rust, a hybrid native shell and a lighter browser runtime against measured startup, process, memory, performance, feature fidelity and maintenance costs. Rust is a candidate implementation language, not proof of low memory or high performance. A WebView still includes browser-engine processes and must be benchmarked as such.

## Rendering and feature foundation

Progress in validated increments: reliable GLB/glTF parsing and scene transforms; correct primitive handling, camera controls and clipping; materials, textures, color spaces, lighting and PBR; skinning, skeletal animation, morph targets and playback; resource management and asynchronous loading; export and content-preservation checks.

The current prototype renders only a subset of geometry with flat/base-color shading. Its CPU z-buffer renderer is an early spike, not a commitment that production rendering remains CPU-based. Compare GPU approaches and profile transfer/synchronization costs.

## Adaptive performance and hardware signals

NativeRelay and adaptive quality remain optional. The viewer must open models when hardware discovery is unavailable or incomplete. Separate capability inputs, measured runtime signals and bounded quality recommendations. Use safe defaults, tolerate missing data, avoid oscillation, remain testable without a GPU and do not transmit model/hardware information remotely by default.

## Risks and guardrails

- Keep V1 stable while V2 is developed on dedicated branches.
- Do not treat the Linux prototype as production-ready or cross-platform.
- Do not select a graphics stack before checking Windows, Linux and macOS.
- Do not add animation timelines, physics or plugin loading before runtime and core workspace validation.
- Keep optional systems lazy-loaded or isolated so basic viewing remains lightweight.
- Preserve local-first file handling.
- Treat Android/iOS as future feasibility work, not desktop V2 release blockers.
- Do not claim performance gains without repeatable measurements.

## Decision gate

After initial native rendering milestones, compare the results with V1 and document runtime performance on each OS, feature/visual fidelity, packaging and maintenance cost, and whether native Rust, hybrid or lighter browser runtime best meets the product goals.

The goal is a lightweight, reliable, cross-platform standalone viewer that can support a capable editor without imposing unnecessary cost on basic model viewing.
