# Native Linux Runtime Roadmap

Status: experimental research track. This roadmap does not change the stable
browser/Windows product or approve a native rewrite.

## Phase 0 — Make the spike reproducible (current)

- [x] Keep the Rust/X11 implementation isolated under native/glb-viewer-rs/.
- [x] Add headless model inspection and screenshot smoke tests.
- [x] Build a Debian package in CI.
- [x] Pin and checksum AppImage packaging tools and runtime.
- [x] Publish Debian and AppImage artifacts independently so an AppImage
  packaging failure does not hide a successful Debian package.
- [ ] Verify both packages on a real Ubuntu/Debian desktop.
- [ ] Record installed size, idle memory, load time, and render time on modest
  hardware, including CPU, RAM, distro, display server, and model triangle count.

## Phase 1 — Validate platform and runtime behavior

- [ ] Test on a real X11 desktop (not only Xvfb).
- [ ] Test on a Wayland desktop with XWayland enabled.
- [ ] Determine whether a Wayland-native backend is justified; XWayland alone
  does not establish native Wayland support.
- [ ] Verify Debian install, launch, uninstall, and dependencies on Ubuntu 24.04
  and one older Debian-family baseline.
- [ ] Test AppImage on a clean machine without FUSE and document host libraries.
- [ ] Test malformed, empty, huge, and unsupported glTF inputs.
- [ ] Check framing, resize, clipping, degenerate geometry, and wireframe output.

## Phase 2 — Renderer correctness and capability

- [ ] Implement near-plane triangle clipping.
- [ ] Add malformed accessor and index-bound regression fixtures.
- [ ] Add perspective-correct attribute interpolation before texture support.
- [ ] Add UVs and base-color texture sampling, including embedded GLB images.
- [ ] Add normals and a documented lighting model; then assess PBR support.
- [ ] Evaluate animation, skinning, and morph targets separately.
- [ ] Track performance and peak memory on small, medium, and high-poly models.

## Phase 3 — Desktop integration and platform expansion

- [ ] Add MIME registration and Open With only after install/uninstall is stable.
- [ ] Evaluate Wayland-native support and ARM64 packaging.
- [ ] Add macOS only after selecting a supported windowing strategy and test host.
- [ ] Keep platform packaging isolated from renderer and loader logic.

## Phase 4 — Architecture decision

Compare this software-rendered spike with a GPU-backed native option (such as
wgpu) and the existing browser/Windows architecture using measured startup,
memory, compatibility, rendering quality, and maintenance cost.

A decision to make this the standalone v2.0 foundation requires repeatable tests
on real supported desktops, a documented capability matrix, modest-hardware
benchmarks, a clear X11/Wayland and distribution policy, and a migration plan
that does not regress or prematurely replace the stable browser/Windows viewer.

Until those gates are met, this remains an experimental Linux viewer.
