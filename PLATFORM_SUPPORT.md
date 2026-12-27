# Platform Support

GLB Viewer v1.1.5 has two ways to use it: the Windows desktop workflow and the browser-based viewer. They have different setup and network requirements.

## At a glance

| Platform | Browser viewer | Native file-opening integration |
|---|---|---|
| Windows | Supported in modern Chrome/Edge | Available |
| Android | Website demo supports model preview, viewport controls, basic scene/material adjustments, and GLB export in Chrome (device/browser limits apply) | Not available |
| macOS | Supported in modern Chrome/Edge | Not available |
| Linux | Supported in modern Chrome/Edge | Experimental Rust/X11 viewer in `native/glb-viewer-rs/` (.deb/AppImage scripts; not yet in stable releases) |
| iOS | Not currently documented as supported | Not available |

## Windows desktop workflow

Download the [Windows installer](https://github.com/VeloraTech/GLB-Viewer/releases/latest/download/GLB-Viewer-Setup.exe) from the latest release and run it. The installer:

- Installs the launcher, viewer page, bundled Three.js runtime, and sample model.
- Registers GLB Viewer as a Windows **Open With** option for `.glb` files.
- Adds a Start menu shortcut.
- Provides a normal Windows uninstaller.

When a model is opened through **Open With**, the launcher serves the selected file through a local server bound to the loopback interface and opens the viewer in the default browser. The model is not sent to a remote GLB Viewer server. Starting the app from the Start menu opens the Windows model picker for GLB/glTF files. Canceling closes the launcher without starting a viewer session. The local server shuts down after three minutes without a viewer heartbeat; the viewer renews that heartbeat while its tab is active.

The installed full viewer can open GLB, glTF, OBJ, and STL files through its **Open Model** control. OBJ files may reference companion MTL files and local textures; select the related files together. The Windows **Open With** association remains registered for `.glb` files only.

The installer currently targets 64-bit Windows. The application is not digitally signed, so Windows SmartScreen may show an unfamiliar-app warning. Only install software you trust; the installer source and packaging script are available in this repository.

## Android browser preview

On Android, open the [GLB Viewer website](https://veloratech.github.io/GLB-Viewer/) in Chrome, scroll to the browser viewer, and choose a `.glb` or `.gltf` file from your device. The website demo does not currently expose the full local viewer's OBJ/STL import workflow. The model is rendered in the browser tab. The browser demo includes camera projection and presets, viewport shading, zoom controls, object selection/visibility, transforms, lighting, material appearance controls, mesh statistics, and edited GLB export. This remains a browser experience, not a native Android app or an offline desktop installation.

## Browser viewer on macOS and Linux

Serve the standalone `viewer.html` page from a local HTTP server and open it in a modern Chrome or Edge browser on macOS and Linux; opening the module-based page directly as `file://` is not supported. It supports GLB, glTF, OBJ, and STL imports, including OBJ companion MTL/local texture files, plus GLB, geometry-only OBJ, and binary STL exports. This provides browser-based viewing; it does **not** install a native Open With command.

The browser viewer uses the project's local Three.js files when opened from the repository. The project website's interactive demo has separate web-resource requirements and exposes a broad subset of the desktop editor. Advanced desktop workflows such as command search, diagnostics, undo/redo history, and extension runtime are not fully mirrored in the browser demo. See the [Privacy Notice](docs/privacy.html).

## Downloads and releases

The current stable release is **v1.1.5**. The [latest GitHub release](https://github.com/VeloraTech/GLB-Viewer/releases/latest) is the source of truth for release notes and available packages. The Windows installer is attached to releases that publish it; other platforms currently use the browser viewer.

## Platform support questions

If you test GLB Viewer on another browser or operating system, please report:
- Operating system and version
- Browser and version
- Whether you used `viewer.html`, the website demo, or the Windows launcher
- What worked and what failed
- Steps to reproduce, plus a screenshot if useful

[Report a platform issue](https://github.com/VeloraTech/GLB-Viewer/issues).


## V2 native desktop direction

V2 starts with a standalone native application targeting Windows, Linux and macOS from the beginning. The existing `native/glb-viewer-rs/` implementation is an experimental Linux/X11 prototype, not a stable native release and not evidence of completed multi-OS support. V2 will establish repeatable V1 performance baselines and compare native startup, process count, memory, CPU/GPU use, loading, frame times and cleanup throughout implementation.

The native runtime and core workspace come before animation timeline authoring, modeling, physics/simulation, plugins and ecosystem work. Android APK and iOS IPA are future possibilities, not part of the initial desktop target. See [ROADMAP.md](ROADMAP.md), [native runtime research](docs/LIGHTWEIGHT_RUNTIME_RESEARCH.md) and the [prototype README](native/glb-viewer-rs/README.md). Until V2 is released, the stable browser viewer remains the supported Linux and macOS path.
