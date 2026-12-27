# GLB Viewer

[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
[![Latest release](https://img.shields.io/github/v/release/VeloraTech/GLB-Viewer?display_name=tag)](https://github.com/VeloraTech/GLB-Viewer/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-desktop%20Open%20With-0078D6)](PLATFORM_SUPPORT.md)
[![Open source](https://img.shields.io/badge/Open%20source-yes-brightgreen)](https://github.com/VeloraTech/GLB-Viewer)
[![GitHub downloads](https://img.shields.io/github/downloads/VeloraTech/GLB-Viewer/total?label=release%20downloads)](https://github.com/VeloraTech/GLB-Viewer/releases)

**Need to open a 3D model without launching a heavyweight 3D suite? Open it in GLB Viewer.**  
Rotate, zoom, and inspect your GLB in Chrome—without importing it into Blender or uploading your model.

GLB Viewer is a focused, open-source 3D model viewer for quick inspection and light editing of 3D assets. The full Windows viewer supports **GLB, glTF, OBJ, and STL** files; OBJ imports can also use companion MTL files and selected local textures. The website demo currently remains focused on GLB/glTF.

## See it in action

![GLB Viewer demo](assets/demo.gif)

<!-- Upload or replace your recording at assets/demo.gif to display it here. -->

## Why use it?

- **Open a model, not a whole 3D suite.** Quickly preview GLB, glTF, OBJ, or STL files in the full local viewer.
- **Look around naturally.** Rotate, zoom, and pan; switch perspective / orthographic projection; and jump to front, right, or top views.
- **Make quick adjustments.** Select, transform, duplicate, delete, and drag objects to reorganize the scene hierarchy; edit supported material appearance and inspect mesh statistics. Changes are undoable.
- **Export a copy.** Export edited models as GLB with optional lossless Meshopt compression for eligible geometry and animation streams, or export geometry-only OBJ and binary STL copies. OBJ/STL exports do not carry GLB-only data such as animation or packaged materials.
- **Keep your files local.** The desktop workflow reads the file on your computer; it does not upload the model to a GLB Viewer server.
- **Connect an AI agent.** The local MCP server exposes 20 tools for scene inspection, animation playback, PBR material edits, hierarchy operations, undo/redo, and compressed GLB export. An optional authenticated Streamable HTTP transport is available for compatible clients. Model edits and exports require confirmation in the viewer.
- **A focused experience.** No account, no project setup, and no Blender workflow required for basic viewing.
- **A cleaner viewport.** Collapse the vertical toolbar when you need more room; action-specific icons keep controls recognizable, and the preference is remembered locally.
- **Open source.** Inspect the code, report problems, and help shape the next release.

## Getting started on Windows

The Windows desktop workflow registers GLB Viewer as an **Open With** option for `.glb` files.

1. Download the [Windows installer](https://github.com/VeloraTech/GLB-Viewer/releases/latest/download/GLB-Viewer-Setup.exe) from the latest release.
2. Run the installer and approve the Windows installation prompt.
3. Right-click a `.glb` file and choose **Open With → GLB Viewer**. You can also launch GLB Viewer from the Start menu.

The installer includes the Windows launcher, viewer, Three.js runtime files, and sample model. It registers the `.glb` Open With option and includes a standard Windows uninstaller. The launcher also checks cached viewer bundles against the installed build timestamp, so an older update cache cannot override a newer installation.

The launcher starts a local viewer session and opens it in your default browser. If you open a model through Windows **Open With**, that selected model is served from a loopback-only local HTTP server; it is not uploaded to a remote service. Starting GLB Viewer from the Start menu opens the Windows model picker. Choose a GLB or glTF file to continue; canceling closes the launcher without starting an empty viewer session. The local server exits after the viewer stops renewing its session heartbeat. Review the [privacy notice](docs/privacy.html) before installing.

### Try the browser viewer

The project website also includes a browser-based preview. Open the [GLB Viewer website](https://veloratech.github.io/GLB-Viewer/), choose a `.glb` or `.gltf` file, and inspect it in the current browser tab. This browser preview also works in Chrome on Android, so you can quickly view a model on your phone without installing a native Android app. The browser demo needs its web rendering resources; it is not the same as the offline-oriented Windows desktop viewer.

### Native runtime prototype (experimental, Linux-only spike)

The [native Rust viewer](native/glb-viewer-rs/README.md) is an experimental Linux/X11 starting point for V2, not the finished V2 application. Textures, PBR, animation, broad format coverage, Windows/macOS support and production desktop integration remain incomplete.

```bash
cd native/glb-viewer-rs
cargo build --release --locked
./target/release/glb-viewer ../../sample/ring.glb
VERSION=0.1.0 packaging/build_deb.sh
VERSION=0.1.0 packaging/build_appimage.sh
```

## What works today

| Capability | Current state |
|---|---|
| View GLB and glTF models | Available |
| Import OBJ and STL in the full local viewer | Available |
| Load OBJ companion MTL files and selected local textures | Available; local references only |
| Export edited geometry as OBJ or binary STL | Available; geometry-only exports |
| Import OBJ/STL in the website demo | Not available; the website demo currently supports GLB/glTF |
| Rotate, zoom, and pan | Available |
| Windows right-click **Open With** workflow | Available |
| Browser-based model preview | Available |
| Android Chrome browser preview through the website | Available |
| macOS/Linux browser viewing through `viewer.html` | Available in a modern Chrome/Edge browser |
| Native Android, iOS, macOS, or Linux app / **Open With** integration | Not available |
| Scene tools (selection, visibility, transforms, lighting, shading and supported PBR material edits) | Available; focused editor, not a full modeling suite |
| Hierarchy duplicate/delete/reparent and undoable scene commands | Available |
| Animation clip inspection and playback controls | Available; timeline authoring remains future work |
| Export edited GLB copy | Available; optional lossless Meshopt compression for eligible geometry and animation streams |
| Undo/redo history, diagnostics and command search | Available in the Windows desktop viewer; browser demo does not mirror every desktop workflow |
| Plugin runtime, physics/simulation and advanced modeling | Not implemented; research/future scope |

See [Platform support](PLATFORM_SUPPORT.md) for the distinction between browser viewing and native desktop file-opening integration.

## Browser viewer vs Windows desktop workflow

The browser viewer is the quickest way to preview a model on supported browsers and exposes a focused subset of scene tools. The Windows desktop workflow installs a launcher, adds `.glb` to Windows Open With, runs the fuller editor locally, and bundles the runtime assets for offline-oriented use after installation. The browser demo requires web resources; it is not a native Android, macOS or Linux app. See [Platform support](PLATFORM_SUPPORT.md).

## Roadmap

V1.1.5 is the current stable browser-based viewer and Windows launcher release. **V2 starts with a standalone native desktop application**, targeting Windows, Linux and macOS from the beginning. The native runtime and performance benchmark programme come first; the core workspace, animation timelines, modeling, physics/simulation, plugin architecture and ecosystem follow on that foundation. Android APK and iOS IPA are future possibilities, not initial V2 commitments.

We will benchmark the existing V1 workflow against the native app throughout development, including startup, process count, total RAM, CPU/GPU use, model loading, frame times and cleanup on modest hardware. The experimental Linux Rust prototype is a starting point, not a completed cross-platform application.

See [ROADMAP.md](ROADMAP.md), [P1_BENCHMARKS.md](docs/P1_BENCHMARKS.md) and [issue #42](https://github.com/VeloraTech/GLB-Viewer/issues/42).

## Privacy

The desktop viewer is designed to read the file you explicitly open on your computer. The browser demo renders a file selected in your browser tab and does not provide a model-upload endpoint. The website itself still loads web resources and uses GoatCounter for aggregate page views and generic interaction counts. Analytics does not receive model contents, filenames, local paths, file sizes, thumbnails or FAQ search text.

Read the [Privacy Notice](docs/privacy.html) and [Analytics setup](docs/ANALYTICS_SETUP.md) for exactly what the website collects. See [MCP integration](docs/mcp-setup.md) to connect an AI client to the Windows desktop viewer.

See [Performance measurement and large-model validation](docs/performance-benchmarks.md) for local diagnostics and a repeatable large-GLB test protocol.

## Project details

- **Rendering:** Three.js
- **Application:** HTML, CSS, and JavaScript
- **Windows launcher:** Rust launcher and Windows file association
- **License:** MIT
- **Changelog:** [CHANGELOG.md](CHANGELOG.md)
- **Performance research:** [Lightweight runtime exploration](docs/LIGHTWEIGHT_RUNTIME_RESEARCH.md)
- **Current research issue:** [Native runtime and resource-efficiency discussion #42](https://github.com/VeloraTech/GLB-Viewer/issues/42)
- **Repository:** [VeloraTech/GLB-Viewer](https://github.com/VeloraTech/GLB-Viewer)

## Contributing

Bug reports, platform testing, documentation improvements, and focused pull requests are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md), check the open [issues](https://github.com/VeloraTech/GLB-Viewer/issues), and include clear reproduction steps when reporting a problem. We especially welcome Rust, graphics, glTF, Windows, profiling, and performance-engineering collaborators for [the lightweight runtime research](https://github.com/VeloraTech/GLB-Viewer/issues/42).

## License

GLB Viewer is released under the [MIT License](LICENSE).
