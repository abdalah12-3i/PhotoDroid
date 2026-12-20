# PIXO mobile tool and menu audit

Date: 2026-12-20  
Branch: `pixo-dev`  
Scope: source-level inspection only. No app build, CI run, automated tests, or device interaction was performed for this audit.

## What was inspected

- `crates/ui-egui/src/menu_catalog.rs`
- `crates/ui-egui/src/menus.rs`
- `crates/ui-egui/src/menus/bar.rs`
- `crates/ui-egui/src/menus/items.rs`
- `crates/ui-egui/src/menus/invoke.rs`
- `crates/ui-egui/src/menus/state.rs`
- `crates/ui-egui/src/menus/parity.rs`
- `crates/ui-egui/src/dialogs/layer_style.rs`
- `crates/engine/src/layer_style.rs`
- `crates/engine/src/cmd/file_cmds/open_as_smart_object.rs`

## Top-level menus confirmed in source

The application declares ten top-level menus, in this order:

1. File
2. Edit
3. Image
4. Layer
5. Type
6. Select
7. Filter
8. View
9. Window
10. Help

The Photoshop-style catalogue currently contains 804 source rows (including separators and possible repeated command IDs). Do not treat 804 as the count of unique working commands.

## How a menu item becomes usable

The menu builder marks an item live when its ID resolves through at least one of these routes:

- Engine command registry
- Tool shortcut registry
- Shell/UI command registry
- Panel aliases and workspace/proof presets
- View, analysis, workspace, preset-panel, type-panel, or timeline handlers

A live item is not necessarily enabled in every state. `menus/state.rs` applies document, active-layer, selection, modal-dialog, crop, and service-availability rules. A non-live catalogue entry is displayed disabled. Therefore, menu presence alone is not proof of implementation, and a live registry entry alone is not proof of successful end-to-end execution.

The invocation path routes menu selections through the shared `invoke` dispatcher. It has special handling for file dialogs, preferences, view commands, distortion tools, Camera Raw, plug-ins, panel commands, and other shell workflows before falling back to the engine command path.

## Layer Effects and Blending Options — source review

The Layer Style dialog exposes these ten effect kinds:

- Bevel & Emboss
- Stroke
- Inner Shadow
- Inner Glow
- Satin
- Color Overlay
- Gradient Overlay
- Pattern Overlay
- Outer Glow
- Drop Shadow

The dialog also has a separate Blending Options page. Source supports multi-instance editing for Stroke, Drop Shadow, Inner Shadow, Color Overlay, and Gradient Overlay. The engine contains effect defaults, gradient/opacity-stop parsing, contour handling, and effect command logic. Existing imported effect data is intentionally preserved when the dialog edits only the parameters it models.

This confirms substantial source implementation, not a successful runtime test. Every effect still needs a UI interaction pass, preview/apply/cancel/undo/redo verification, PSD round-trip checks, and Android touch verification.

## Smart Objects — source review

The source includes File > Open as Smart Object. It reads and decodes the selected file, creates a new untitled document with an embedded smart-object layer, preserves document size/resolution/mode/depth/profile metadata, and routes damaged-file or colour-profile questions through the open flow.

The source tree also contains Smart Objects menu tests and smart-object engine commands. This audit did not execute those tests or verify linked/embedded editing on a device. Smart Object coverage must be checked separately for:
- Place Embedded and Place Linked
- Edit Contents and update/relink/replace workflows
- Missing or moved linked source files
- Transform/warp preservation
- Rasterize and conversion workflows
- Save/reopen and PSD compatibility
- Undo/redo and multi-document behavior

## Mobile menu-bar risk requiring a real device check

The menu bar creates all ten top-level titles in one horizontal `egui::MenuBar`, with compact button padding. Each opened menu has a minimum width of 220 logical points. The inspected code does not establish that all ten titles remain reachable on narrow phone screens, nor that long nested menus are comfortable to operate by touch.

This is a source-level risk, not a confirmed device defect. Required phone checks:
- All ten titles can be reached without clipping or accidental horizontal scrolling.
- Menus open, close, and switch reliably with taps.
- Submenus can be opened without hover-only interaction.
- Long menus scroll vertically and keep the selected row visible.
- Touch targets are sufficiently large.
- The menu bar does not consume too much canvas height.
- RTL layout keeps File at the correct edge and preserves submenu navigation.
- Tool option bars and flyouts remain reachable at narrow widths.

## Verification status

| Area | Source inspected | Automated tests found in source | Tests run here | Device verified |
|---|---:|---:|---:|---:|
| Top-level menu construction and invocation | Yes | Yes | No | No |
| Enabled/disabled menu state | Yes | Yes | No | No |
| Layer Style / blending options | Yes | Yes | No | No |
| Smart Object open workflow | Yes | Yes | No | No |
| Phone menu-bar fit and touch operation | Partially | Some UI tests exist | No | No |
| Every tool's option flyout and gesture path | Not yet exhaustive | Varies | No | No |

## Next work, in order

1. Build a complete tool-by-tool inventory from the toolbar registry, including every alternate tool in flyouts and every tool options control.
2. Trace each tool's UI gesture to its command and engine implementation; mark missing, partial, disabled, or platform-limited behavior explicitly.
3. Audit every submenu under File, Edit, Image, Layer, Type, Select, Filter, View, Window, and Help against the live command registry and actual invocation route.
4. Prioritize phone blockers: narrow-screen menu access, touch target sizing, scrolling, flyout access, and canvas space.
5. Continue deep audits of Layer Effects/Blending and Smart Objects, then implement verified missing behavior in small, reviewable changes.
6. Only after the source audit is complete, run the test suite and device matrix; build/release remains deferred.

## Evidence discipline

Use these labels consistently:
- **Source reviewed**: code path was read.
- **Test exists**: a test is present in the repository.
- **Test run**: a test was actually executed and its result recorded.
- **Device verified**: behavior was exercised on a real target device.

Never upgrade one status to another without evidence.
