# Performance measurement and large-model validation

This document describes measurements the viewer can export locally. It deliberately separates browser-observed values from estimates that browsers do not expose.

## Exporting a diagnostics snapshot

1. Open the installed Windows desktop viewer.
2. Load a representative GLB and allow the scene to settle.
3. Select **Diagnostics** in the desktop viewer.
4. Keep the generated `glb-viewer-diagnostics.json` with the test notes.

The public browser demo currently does not expose the desktop diagnostics export. Its startup and lazy-loading behavior should be measured with browser developer tools separately.

The report includes:

- Navigation timing: DOM interactive, DOM content loaded, load event and first contentful paint when the browser exposes them. These are document-relative timings, not a guarantee of total application startup time.
- Model load history: local filename, byte size, elapsed time and success/failure status. The elapsed interval covers the GLTFLoader request and parse callback; it is not pure network throughput.
- Frame timing: bounded rolling sample count, average frame time and p95 frame time.
- Scene complexity: triangle, vertex and mesh counts.
- Renderer resource counts: geometries, textures and draw/render counters.
- NativeRelay availability, the current adaptive-quality recommendation, the applied quality level and the actual renderer pixel ratio.

## Memory interpretation

`renderer.info.memory.geometries` and `renderer.info.memory.textures` are live WebGL resource counts. They are **not** total process RAM, JavaScript heap usage, decoded texture byte totals, or exact GPU VRAM consumption. Browser memory APIs are not consistently available and are not treated as authoritative. Do not infer exact memory consumption from these counters.

The diagnostics report includes this limitation beside the resource counts. No telemetry is uploaded; the JSON file is generated locally when the user requests it.

## Repeatable large-GLB test protocol

Use the same device, browser version, power mode, viewport dimensions and model set when comparing builds.

For each test model, record its file size and source, then:

1. Start a fresh viewer process/tab and record cold startup timings.
2. Open the model and record load duration, success/failure, triangle/vertex/mesh counts and renderer resource counts.
3. Wait 30 seconds without interacting; record frame average and p95.
4. Orbit and zoom continuously for 30 seconds; record frame average and p95 again.
5. Replace the model with a second file, then repeat the test to check cleanup and resource-count growth.
6. Close and reopen the viewer before repeating a cold-start run.

Include a small model, a medium production-like model, and the largest real model available for the target device. Do not use one arbitrary file-size threshold as a proxy for renderability: geometry count, texture dimensions, material count, compression and GPU limits can dominate file size.

## Current automated coverage and limits

The `PerformanceMonitor` tests verify bounded frame sampling, p95/average calculations, bounded load history and file-size metadata. They do not simulate WebGL rendering or claim that a large model was successfully loaded on a physical GPU. Browser/device validation must be recorded separately from CI.

## Optimization boundaries

- The Windows desktop renderer uses NativeRelay's static hardware profile (when available), browser WebGL limits and rolling frame-time measurements to choose a balanced or conservative resolution cap. The conservative transition requires two consecutive evaluations; recovery requires four. The public website defers Three.js, GLTFLoader and OrbitControls until the demo approaches the viewport.
- GLTFExporter is loaded only when the user requests an export.
- The desktop render loop is paused while the viewer tab is hidden and restarted with a fresh clock delta when the tab becomes visible again.
- The homepage hero defers its Three.js import until it approaches the viewport, cancels pending animation frames while offscreen or the tab is hidden, and resumes without duplicate loops.
- The desktop viewer retains its full editor dependency set; splitting its editor modules is a separate change because its controls and scene lifecycle are coupled.


## V2 native runtime benchmark track

V2 starts with a standalone desktop application targeting Windows, Linux and macOS. The V1 browser-based desktop workflow is the reference baseline. Benchmark the native application continuously while it is being built; do not wait until the runtime is considered finished.

For each OS and test machine, record cold start to first interactive frame, complete process tree/count, total resident memory, idle/peak CPU, GPU utilization/memory where reliable, time to first visible and interactive model, frame-time p50/p95 and spikes, shutdown/resource cleanup, and visual/functional correctness.

Use the same model fixtures and comparable visual settings for V1 and native runs. Include constrained hardware, record OS/build/driver details, repeat runs and report medians plus ranges. Never describe the Linux CPU-renderer prototype as representative of a final GPU renderer. See [P1 benchmark specification](P1_BENCHMARKS.md) and [V2 native runtime research](LIGHTWEIGHT_RUNTIME_RESEARCH.md).

Numerical acceptance thresholds must be set after the first repeatable V1 baseline is collected. Keep observed results, proposed targets and release acceptance criteria distinct.
