## [v1.1.5] — 2026-12-19

- Redesigns the viewport toolbar into labelled action groups with a compact collapsed rail.
- Improves pan-mode cursor and active-state feedback.
- Reworks skeleton, UV and geometry inspection summaries into aligned, readable layouts.
- Adds browser and packaged-app regression coverage for the updated viewport and inspection workflows.

PR: [#76](https://github.com/VeloraTech/GLB-Viewer/pull/76) · [Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.1.5) · [Compare v1.1.4...v1.1.5](https://github.com/VeloraTech/GLB-Viewer/compare/v1.1.4...v1.1.5)

## [v1.1.4] — 2026-12-18

- Adds a collapsible viewport toolbar to give the model more room when the full action rail is not needed; the collapsed state is remembered locally.
- Replaces ambiguous toolbar glyphs with action-specific SVG icons and accessible labels for screenshot, model opening, diagnostics, validation, export, projection, navigation and view controls.
- Preserves dynamic action labels without removing their icons and adds regression coverage for toolbar collapse/expand, icon mapping and label updates.

PR: [#75](https://github.com/VeloraTech/GLB-Viewer/pull/75) · [Compare v1.1.3...v1.1.4](https://github.com/VeloraTech/GLB-Viewer/compare/v1.1.3...v1.1.4)

## [v1.1.3] — 2026-12-18

- Restores pointer interaction in the Khronos validation dialog and keeps failed-run reports downloadable.
- Adds local Windows and Linux installers for the pinned offline Khronos Validator runtime.
- Improves the viewport toolbar with a compact icon-first layout, auto-selects an editable mesh when opening Materials, and presents model inspection values in a compact side-by-side grid.
- Aligns product documentation, privacy disclosures and the five-question featured FAQ with the v1.1.2 product state.

PRs: [#71](https://github.com/VeloraTech/GLB-Viewer/pull/71), [#73](https://github.com/VeloraTech/GLB-Viewer/pull/73) · [Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.1.3) · [Compare v1.1.2...v1.1.3](https://github.com/VeloraTech/GLB-Viewer/compare/v1.1.2...v1.1.3)

## [v1.1.2] — 2026-12-17

- Fixes Windows desktop startup by separating the MCP session-token value placeholder from the JavaScript token property name, preventing invalid injected JavaScript.
- Adds a packaged-launcher regression assertion that validates the served token assignment and parses it as JavaScript.

## [v1.1.0] — 2026-12-14

- Adds OBJ and STL import to the Windows desktop viewer, including OBJ companion MTL parsing and local texture/resource mapping; adds OBJ and binary STL geometry export. GLB remains the common interchange target for richer material and animation data.
- Adds opt-in, lossless Meshopt compression for eligible geometry, index and animation streams in GLB exports. The v0.18 encoder matches the bundled Three.js decoder, runs in a module worker, and retains uncompressed streams when they are not beneficial. Compressed output is decoded and checked with the Khronos glTF Validator.
- Expands the local MCP toolset to 20 tools with animation/material inspection, playback control, PBR edits, compression-selectable export and approval-gated object duplication/deletion.
- Adds scene hierarchy duplication, deletion and drag-and-drop reparenting through undoable scene commands.

## [v1.0.17] — 2026-12-12

**Feature: NativeRelay-informed adaptive rendering, diagnostics and private MCP improvements**

- Integrates NativeRelay's canonical `nativerelay.hardware-profile` contract through the local Windows launcher using `nativerelay hardware --json`.
- Adds guarded browser WebGL capability detection and a graceful fallback when NativeRelay is unavailable or incompatible.
- Adds adaptive rendering that changes drawing-buffer resolution only: balanced DPR cap 2.0, conservative cap 1.25, two conservative confirmations to degrade and four balanced confirmations to recover.
- Preserves NativeRelay's static-profile vs dynamic-resource distinction. GLB Viewer does not poll the dynamic resource stream; initializing null values are never treated as zero.
- Adds frame-time, model-load, startup and scene-complexity diagnostics.
- Pauses the desktop render loop while the document is hidden and resumes with a fresh frame clock.
- Defers GLTFExporter until export is requested.
- Includes optional authenticated Streamable HTTP MCP, hard-bound to loopback, alongside private stdio MCP. Both use the same 14-tool allowlist and viewer-side approval boundaries.
- Updates installer and automatic updater assets for the hardware, adaptive-rendering, diagnostics and MCP modules.
- Adds regression coverage for NativeRelay contract handling, adaptive quality hysteresis, render-loop lifecycle, MCP authentication, website lazy loading and installer/update asset completeness.

**NativeRelay requirement:** GLB Viewer uses the current NativeRelay source build's `nativerelay hardware --json` command. Published PyPI `nativerelay==0.4.0` does not include that command. If NativeRelay is absent or incompatible, GLB Viewer continues with browser capability and measured frame-time signals.

PRs: [#47](https://github.com/VeloraTech/GLB-Viewer/pull/47), [#48](https://github.com/VeloraTech/GLB-Viewer/pull/48) · [Compare v1.0.16...v1.0.17](https://github.com/VeloraTech/GLB-Viewer/compare/v1.0.16...v1.0.17)

# Changelog

This file records the notable changes in **every published GitHub release tag**. Each entry links to its release, the pull request(s) responsible, and the GitHub compare view. The compare links are the authoritative commit-level history for each release range.

Unreleased work is not listed as a published release. There is no published `v1.0.5` release in the repository's release history; the next published tag after `v1.0.4` is `v1.0.6`.

## [v1.0.16] — 2026-12-12

**Feature: private local MCP integration**

- Added a local stdio MCP server with 14 allowlisted tools for viewer status, scene inspection, screenshots, selection, camera presets, shading, transforms, visibility, renaming, undo/redo and GLB copy export.
- Added an optional authenticated Streamable HTTP MCP adapter for local agents. It is explicitly started, binds only to `127.0.0.1`, and requires a strong bearer token.
- Added a cryptographically random per-session token and authenticated loopback bridge between the MCP process and the running Windows viewer.
- Kept model edits, undo/redo and export behind explicit approval prompts in the viewer.
- Packaged both MCP transports in the Windows installer and automatic update bundle.
- Added protocol, bridge, HTTP authentication, installer and packaged-application regression tests.
- No hosted database, cloud relay, LAN listener or public MCP endpoint.

PR: [#49](https://github.com/VeloraTech/GLB-Viewer/pull/49) · [Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.0.16) · [Compare v1.0.15...v1.0.16](https://github.com/VeloraTech/GLB-Viewer/compare/v1.0.15...v1.0.16)

## [v1.0.15] — 2026-11-28

**Feature and fix: viewport controls, editable materials, and expanded live demo**

- Fixed material editing so original GLB material slots remain editable while the viewport uses Wireframe or Normals shading.
- Added selected-mesh material-slot editing for base color, metalness, roughness, opacity, and transparency.
- Fixed Perspective / Orthographic camera switching so the active camera is used consistently by rendering and viewport controls.
- Added front, right, and top camera presets plus bounded 15-point zoom controls (25%–300%).
- Added Materials, Toggle Projection, Zoom In, and Zoom Out command-palette actions.
- Expanded the browser demo with camera projection, shading modes, camera presets, zoom controls, object selection, per-object transforms, lighting controls, material-slot editing, mesh statistics, and edited GLB export.
- Added regression coverage for material slot resolution, projection switching, zoom limits, and demo controls.
- Updated the Windows installer version to `1.0.15`.

PR: [#45](https://github.com/VeloraTech/GLB-Viewer/pull/45) · [Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.0.15) · [Compare v1.0.14...v1.0.15](https://github.com/VeloraTech/GLB-Viewer/compare/v1.0.14...v1.0.15)

## [v1.0.14] — 2026-11-27

**Fix: missing ground-shadow receiver**

- Created and added the missing transparent ground-shadow receiving plane before lighting controls and model-positioning code use it.
- Restored the shadow opacity, visibility, and model-light positioning paths that referenced the undefined `groundShadow` variable.
- Added a regression test verifying that the receiver is created, configured to receive shadows, added to the scene, and declared before its use.
- Windows installer version updated to `1.0.14`.

PR: [#41](https://github.com/VeloraTech/GLB-Viewer/pull/41) · [Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.0.14) · [Compare v1.0.13...v1.0.14](https://github.com/VeloraTech/GLB-Viewer/compare/v1.0.13...v1.0.14)

## [v1.0.13] — 2026-11-27

**Fix: remove remote Ionicons from viewer startup**

- Removed the Ionicons CDN dependency from the viewer toolbar.
- Replaced the eight toolbar icon components with local lightweight glyphs and CSS.
- Removed the obsolete icon mutation path that depended on Ionicons elements.
- Added regression coverage to prevent remote Ionicons references from returning.
- Updated the Windows installer version to `1.0.13`.

This makes the toolbar independent of the Ionicons CDN. It does not, by itself, guarantee that every other viewer resource or update operation works offline.

PR: [#40](https://github.com/VeloraTech/GLB-Viewer/pull/40) · [Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.0.13) · [Compare v1.0.12...v1.0.13](https://github.com/VeloraTech/GLB-Viewer/compare/v1.0.12...v1.0.13)

## [v1.0.12] — 2026-11-27

**Fix: viewer startup ordering**

- Fixed a startup-order issue involving `currentModel` being read before its initialization.
- Added launcher dependency checks so missing required local viewer assets are reported before the app attempts to start.
- Updated the Windows installer version to `1.0.12`.

PR: [#39](https://github.com/VeloraTech/GLB-Viewer/pull/39) · [Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.0.12) · [Compare v1.0.11...v1.0.12](https://github.com/VeloraTech/GLB-Viewer/compare/v1.0.11...v1.0.12)

## [v1.0.11] — 2026-11-27

**Fix: desktop favicon request handling**

- Fixed the desktop viewer's favicon request handling to avoid the spurious missing-resource request seen during startup.
- Updated the Windows installer version to `1.0.11`.

PR: [#38](https://github.com/VeloraTech/GLB-Viewer/pull/38) · [Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.0.11) · [Compare v1.0.10...v1.0.11](https://github.com/VeloraTech/GLB-Viewer/compare/v1.0.10...v1.0.11)

## [v1.0.10] — 2026-11-27

**Fix: desktop startup and demo viewer tools**

- Fixed desktop startup behavior.
- Wired up the interactive demo viewer tools.
- Updated the Windows installer version to `1.0.10`.

PR: [#37](https://github.com/VeloraTech/GLB-Viewer/pull/37) · [Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.0.10) · [Compare v1.0.9...v1.0.10](https://github.com/VeloraTech/GLB-Viewer/compare/v1.0.9...v1.0.10)

## [v1.0.9] — 2026-11-27

**Fix: normal launch sample loading**

- Fixed sample-model loading when the viewer is launched normally without a model path.
- Updated the Windows installer version to `1.0.9`.

PR: [#36](https://github.com/VeloraTech/GLB-Viewer/pull/36) · [Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.0.9) · [Compare v1.0.8...v1.0.9](https://github.com/VeloraTech/GLB-Viewer/compare/v1.0.8...v1.0.9)

## [v1.0.8] — 2026-11-27

**Fix: Windows default-browser handoff**

- Fixed the Windows launcher handoff to the system's default browser.
- Updated the Windows installer version to `1.0.8`.

PR: [#35](https://github.com/VeloraTech/GLB-Viewer/pull/35) · [Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.0.8) · [Compare v1.0.7...v1.0.8](https://github.com/VeloraTech/GLB-Viewer/compare/v1.0.7...v1.0.8)

## [v1.0.7] — 2026-11-26

**Fix: installed viewer startup and GLB Open With**

- Fixed startup behavior in the installed viewer.
- Corrected the Windows GLB **Open With** workflow.
- Updated the Windows installer version to `1.0.7`.

PR: [#34](https://github.com/VeloraTech/GLB-Viewer/pull/34) · [Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.0.7) · [Compare v1.0.6...v1.0.7](https://github.com/VeloraTech/GLB-Viewer/compare/v1.0.6...v1.0.7)

## [v1.0.6] — 2026-11-26

**Feature: P1 editor workspace and scene editing**

- Implemented the P1 GLB editor workspace and initial scene-editing capabilities.
- Improved viewport lighting controls and workspace behavior.
- Fixed installed-viewer startup failures while preserving workspace access.
- Included `ring.glb` in installed viewer updates.
- Made installed-viewer updates more resilient to slow connections.
- Added automatic Windows installer publishing after a successful main-branch build.

PRs: [#28](https://github.com/VeloraTech/GLB-Viewer/pull/28), [#29](https://github.com/VeloraTech/GLB-Viewer/pull/29), [#30](https://github.com/VeloraTech/GLB-Viewer/pull/30), [#31](https://github.com/VeloraTech/GLB-Viewer/pull/31), [#32](https://github.com/VeloraTech/GLB-Viewer/pull/32), [#33](https://github.com/VeloraTech/GLB-Viewer/pull/33) · [Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.0.6) · [Compare v1.0.4...v1.0.6](https://github.com/VeloraTech/GLB-Viewer/compare/v1.0.4...v1.0.6)

## [v1.0.4] — 2026-11-19

**Feature: P0 foundations and editor workspace**

- Added the P0 core foundations: scene store, command history, scene commands, resource disposal, performance monitoring, hardware capability providers, and adaptive-quality policy.
- Integrated NativeRelay hardware signals with an independent browser-capability fallback.
- Added regression coverage for the core foundations and resource lifecycle.
- Improved website SEO metadata and preloaded the live demo model.
- Refreshed the FAQ layout.
- Added a collapsible editor workspace and viewport controls.
- Added a Blender-inspired right tool shelf and draggable editor panels.
- Added the startup viewer updater with staged bundle validation and fallback to installed assets.

PRs: [#18](https://github.com/VeloraTech/GLB-Viewer/pull/18), [#19](https://github.com/VeloraTech/GLB-Viewer/pull/19), [#20](https://github.com/VeloraTech/GLB-Viewer/pull/20), [#21](https://github.com/VeloraTech/GLB-Viewer/pull/21), [#22](https://github.com/VeloraTech/GLB-Viewer/pull/22), [#23](https://github.com/VeloraTech/GLB-Viewer/pull/23), [#24](https://github.com/VeloraTech/GLB-Viewer/pull/24), [#25](https://github.com/VeloraTech/GLB-Viewer/pull/25), [#26](https://github.com/VeloraTech/GLB-Viewer/pull/26), [#27](https://github.com/VeloraTech/GLB-Viewer/pull/27) · [Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.0.4) · [Compare v1.0.3...v1.0.4](https://github.com/VeloraTech/GLB-Viewer/compare/v1.0.3...v1.0.4)

## [v1.0.3] — 2026-11-11

**Release: Windows launcher polish and release consistency**

- Polished the Windows launcher and aligned release/version behavior.
- Added README demo media and one-click versioned releases.
- Continued the focused GLB viewing and inspection experience.

PRs: [#16](https://github.com/VeloraTech/GLB-Viewer/pull/16), [#17](https://github.com/VeloraTech/GLB-Viewer/pull/17) · [Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.0.3) · [Compare v1.0.2...v1.0.3](https://github.com/VeloraTech/GLB-Viewer/compare/v1.0.2...v1.0.3)

## [v1.0.2] — 2026-11-11

**Feature: distributable Windows installer**

- Added a distributable Windows installer.
- Established the packaged Windows desktop installation path.

PR: [#15](https://github.com/VeloraTech/GLB-Viewer/pull/15) · [Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.0.2) · [Compare v1.0.1...v1.0.2](https://github.com/VeloraTech/GLB-Viewer/compare/v1.0.1...v1.0.2)

## [v1.0.1] — 2026-11-11

**Documentation and discoverability**

- Rewrote the README with clearer product positioning and getting-started instructions.
- Updated platform support and contribution documentation.
- Refined the roadmap and V2 discovery direction.
- Improved website SEO and social-sharing metadata.
- Added structured data, `robots.txt`, and an XML sitemap.
- No intentional viewer-functionality or launcher-behavior change was part of this documentation release.

[Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.0.1) · [Compare v1.0.0...v1.0.1](https://github.com/VeloraTech/GLB-Viewer/compare/v1.0.0...v1.0.1)

## [v1.0.0] — Initial stable release

- Established the first stable GLB viewing experience.
- Included the Windows desktop file-opening workflow.
- Included the existing viewer interface and controls.
- This is the baseline before later experimental mobile browser/file-picker work.

[Release](https://github.com/VeloraTech/GLB-Viewer/releases/tag/v1.0.0)

---

## Release and commit traceability

- Every published release above links to its GitHub tag/release page.
- Each release with a pull request links to the PR that introduced the release changes.
- Compare links show the full commit-level diff between published tags.
- Release tags are the published version markers; individual commit SHAs remain visible in the linked GitHub compare and PR pages.
