# GLB Viewer Native (Linux, experimental)

A small native Rust GLB/glTF viewer — the lightweight-runtime spike tracked in
[issue #42](https://github.com/VeloraTech/GLB-Viewer/issues/42).

- No browser, WebView, Electron, or GPU stack: one ~2 MB binary, X11 window,
  CPU z-buffer rasterizer.
- Loads `.glb`/`.gltf` (triangles, strips, fans; node hierarchy and transforms;
  base-color factor + Lambert shading). Textures/PBR/animation are not rendered
  yet (viewer spike only).
- Interactive orbit (left drag), pan (right/middle drag), wheel zoom, `R` reset,
  `W` wireframe, `+/-` zoom, `Esc`/`Q` quit.
- Headless modes for CI and automation: `--info` and `--screenshot out.ppm`.
- When started without a model path, opens a native file chooser for `.glb` and `.gltf` files (using `zenity`).


This is an experimental Linux runtime, not a replacement for the established
browser/Windows viewer. The current window backend is X11. Wayland-native
support and broader desktop integration remain future work.

## Build and run

    cargo test --locked
    cargo build --release --locked
    ./target/release/glb-viewer ../../sample/ring.glb
    ./target/release/glb-viewer --info ../../sample/ring.glb
    ./target/release/glb-viewer --screenshot /tmp/ring.ppm ../../sample/ring.glb

Cargo.lock pins cc 1.2.39 because cc 1.14 currently fails to compile with this
Rust toolchain (target crate API mismatch). Do not bump it blindly.

## Packages (Ubuntu/Debian)

    VERSION=0.1.0 packaging/build_deb.sh
    VERSION=0.1.0 packaging/build_appimage.sh

The AppImage script pins appimagetool 1.9.1 and type2-runtime 20251108,
verifies both SHA-256 digests, retries transient downloads, and caches verified
tools under dist/tools/. It does not use the mutable continuous release.
A clean first build needs network access; later builds can reuse verified files.
The current AppImage target is x86_64 only.

Install the Debian package with sudo apt install ./dist/glb-viewer_0.1.0_amd64.deb,
or run the AppImage with chmod +x followed by ./dist/glb-viewer-0.1.0-x86_64.AppImage model.glb.

## Baseline measurements (contributor-reported, 2026-12-18)

These are initial measurements from the PR author, not independently reproduced
benchmarks; treat them as a baseline, not a performance guarantee.

- sample/ring.glb (11,232 triangles): load 13–42 ms, render 960×720 10.8 ms;
  screenshot process total about 26 ms.
- Roughly 999k-triangle model: load about 0.5–0.9 s, render 640×480 about
  105 ms single-threaded (roughly 9 fps).

## Known limitations

- Flat shading only; no texture sampling, normal maps, PBR, skeletal animation,
  morph targets, or skinning.
- Only triangle, triangle-strip, and triangle-fan primitives are rendered.
- A triangle is currently dropped if any projected vertex is behind the camera
  near plane; the renderer does not clip that triangle yet.
- X11 only. Wayland sessions without XWayland may not work.
- No desktop file association / Open With registration installer yet.
- Packaging and CI target Ubuntu 24.04 x86_64; ARM64 and older distributions
  have not been validated.

## V2 development role

This prototype is an implementation spike for the first V2 phase: standalone runtime, multi-OS architecture and continuous performance benchmarking against V1. It is not yet feature-complete or suitable as the production V2 foundation without further architecture and rendering work.

Next: establish repeatable V1 baselines, evaluate cross-platform windowing/rendering choices, improve GLB/glTF correctness and rendering, and benchmark each milestone. Do not treat the current CPU renderer's measurements as representative of a final GPU renderer.

See [ROADMAP.md](../../ROADMAP.md) and [V2 native runtime research](../../docs/LIGHTWEIGHT_RUNTIME_RESEARCH.md).
