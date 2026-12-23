# GLB Viewer Native (Linux, experimental)

A tiny **native Rust** GLB/glTF viewer — the "VLC for GLB" spike tracked in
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

## Build & run

```bash
cargo build --release --locked
./target/release/glb-viewer ../../sample/ring.glb

# Headless checks
./target/release/glb-viewer --info ../../sample/ring.glb
./target/release/glb-viewer --screenshot /tmp/ring.ppm ../../sample/ring.glb
```

> `Cargo.lock` pins `cc 1.2.39` because `cc 1.14` currently fails to compile with
> this Rust toolchain (`target` crate API mismatch). Do not bump it blindly.

## Packages (Ubuntu/Debian)

```bash
VERSION=0.1.0 packaging/build_deb.sh       # dist/glb-viewer_0.1.0_amd64.deb
VERSION=0.1.0 packaging/build_appimage.sh  # dist/glb-viewer-0.1.0-x86_64.AppImage
```

Install: `sudo apt install ./dist/glb-viewer_0.1.0_amd64.deb` or
`chmod +x glb-viewer-*.AppImage && ./glb-viewer-0.1.0-x86_64.AppImage model.glb`.

## Measured on this host (2026-12-18)

- `sample/ring.glb` (11,232 tris): load 13–42 ms, render 960×720 **10.8 ms**;
  screenshot process total ~26 ms.
- `pixal3d_detailplus_cybergirl_front.glb` (998,900 tris): load ~0.5–0.9 s,
  render 640×480 **105 ms** single-threaded (~9 fps worst case).

## Limits / next steps

- Software renderer is intentionally minimal: flat shaded, no textures, no
  skeletal animation, no PBR. It gives fast native startup for quick preview;
  if this path graduates, evaluate `wgpu`/GPU backend and a texture/UV sampler.
- Packaging targets x86_64; ARM64 needs a matching build.
- The existing browser/Windows viewer in the repository remains unchanged.
