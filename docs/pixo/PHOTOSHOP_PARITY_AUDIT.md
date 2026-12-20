# PIXO — Photoshop-class Tool and Feature Parity Audit

This is the working inventory for Phase 1. It is deliberately broader than the visible Photoshop toolbar: Photoshop-class editing also depends on tool modes, flyouts, panels, commands, non-destructive workflows and touch interaction.

**Important status rule:** a name in the existing source inventory is not proof of production readiness. Every entry must be audited against its engine behavior, Android UI access, options, undo/redo, layer/mask targeting, stylus/touch behavior and low-memory behavior. Mark an item Complete only after source review and later device verification. Do not create duplicate tools when a working engine implementation already exists.

## 1. Existing toolbar inventory — 71 declared tools

The current `crates/ui-egui/src/state/tool.rs` declares 71 tools in `Tool::ALL`. The toolbar groups them in Photoshop-like flyouts. Selection Brush and Adjustment Brush are separate tools with their own gesture/command paths; their source implementation progress and remaining caveats are recorded below.

### Navigation and document layout
- Move Tool
- Artboard Tool

### Selection and crop
- Rectangular Marquee Tool
- Elliptical Marquee Tool
- Single Row Marquee Tool
- Single Column Marquee Tool
- Lasso Tool
- Polygonal Lasso Tool
- Magnetic Lasso Tool
- Object Selection Tool
- Quick Selection Tool
- Selection Brush Tool
- Magic Wand Tool
- Crop Tool
- Perspective Crop Tool
- Slice Tool
- Slice Select Tool
- Frame Tool

### Sampling and measurement
- Eyedropper Tool
- Color Sampler Tool
- Ruler Tool
- Note Tool
- Count Tool

### Retouching and repair
- Spot Healing Brush Tool
- Remove Tool
- Healing Brush Tool
- Patch Tool
- Content-Aware Move Tool
- Red Eye Tool

### Painting and stamping
- Brush Tool
- Pencil Tool
- Color Replacement Tool
- Mixer Brush Tool
- Clone Stamp Tool
- Pattern Stamp Tool
- History Brush Tool
- Art History Brush Tool
- Eraser Tool
- Background Eraser Tool
- Magic Eraser Tool
- Gradient Tool
- Paint Bucket Tool
- Blur Tool
- Sharpen Tool
- Smudge Tool
- Dodge Tool
- Burn Tool
- Sponge Tool

### Paths, type and shapes
- Pen Tool
- Freeform Pen Tool
- Curvature Pen Tool
- Add Anchor Point Tool
- Delete Anchor Point Tool
- Convert Point Tool
- Horizontal Type Tool
- Vertical Type Tool
- Horizontal Type Mask Tool
- Vertical Type Mask Tool
- Path Selection Tool
- Direct Selection Tool
- Rectangle Tool
- Ellipse Tool
- Triangle Tool
- Polygon Tool
- Star Tool
- Line Tool
- Custom Shape Tool

### Canvas navigation
- Hand Tool
- Rotate View Tool
- Zoom Tool

## 2. Tool modes and related controls to audit

These are not all separate toolbar tools in Photoshop, but they are essential capabilities and must not be omitted:
- Brush airbrush mode; soft/hard tips; opacity, flow, size, hardness, spacing, angle, roundness and smoothing.
- Brush dynamics: pen pressure, pressure-controlled size/opacity/flow, tilt, velocity, scatter, texture and dual-brush behavior where supported.
- Wet/mixer brush loading, mixing, wetness and pickup controls.
- Eraser modes, brush tip and opacity/flow; background erase limits and tolerance.
- Clone source panel, source slots, alignment, sample-current/all-layers, transform/flip/rotation/scale and overlay preview.
- Pattern picker, pattern management, aligned origin, scale and pattern preview.
- Healing source sampling, diffusion/texture behavior and non-destructive target options.
- Selection add/subtract/intersect, feather, anti-alias, expand/contract, smooth, border, refine edge, save/load and transform selection.
- Quick Mask mode and channel-based mask editing.
- Gradient types, presets, interpolation, dithering, transparency, reverse, scale and live on-canvas stops.
- Shape fill/stroke, stroke alignment, dash/gap, joins/caps, corner radii, path operations and live shape properties.
- Pen path operations, anchor conversion, handles, path selection and vector-mask targeting.
- Type insertion/editing, paragraph/point text, vertical text, text-on-path/warp, glyph fallback, Arabic shaping/RTL and mixed-script BiDi.
- Crop overlays, ratio/size presets, straighten, perspective, content-aware crop and non-destructive crop behavior.
- Eyedropper sample size, sample layer scope, color sampler points and measurement readouts.
- Transform reference point, numeric dimensions/rotation, snapping, warp, perspective, puppet warp and liquify.

## 3. Photoshop-class panels and workspace additions

Audit and expose the following on Android with touch-sized controls. Existing desktop panels must not be assumed usable on a phone without adaptation:
- Layers, Channels, Paths, History, Properties, Adjustments, Color, Swatches, Gradients, Patterns, Brushes and Brush Settings.
- Clone Source, Tool Presets, Character, Paragraph, Glyphs and font management.
- Navigator, Info, Histogram, Actions, Libraries/Assets, Layer Comps and Timeline/Animation where supported.
- Guides, Rulers, Grid, Snap, Smart Guides, measurement and alignment/distribution controls.
- Layer effects/styles: drop/inner shadow, outer/inner glow, bevel/emboss, satin, color/gradient/pattern overlay and strokes.
- Layer masks, vector masks, clipping masks, alpha/transparency locks, blend-if, blend modes, opacity/fill, groups, links, smart objects and smart filters where supported.
- Adjustment layers and fill layers; non-destructive curves, levels, exposure, color, gradient map, black-and-white, selective color and LUT workflows.
- Actions/macros and batch workflows where the engine can safely support them.
- Workspace presets, panel docking, customizable shortcuts, toolbar editing, tool presets and recent/favorite tools.

## 4. Photoshop-class commands and editing features

- Copy, cut, paste, paste-in-place, paste-into-selection, paste-outside, duplicate, repeat/transform-again and copy merged.
- Undo/redo, step forward/backward, history snapshots and non-destructive previews.
- Select all, deselect, reselect, inverse, modify, transform selection, save/load selection and color range.
- Free Transform, transform again, scale, rotate, skew, distort, perspective, warp, puppet warp and content-aware scale where supported.
- Align/distribute layers, selection or artboards; guides, grids, snapping and smart guides.
- Fill, stroke, content-aware fill, generative fill only when a real approved AI implementation exists, and clear.
- Merge/flatten/merge visible, stamp visible, rasterize, convert to smart object and smart-filter workflows where supported.
- Image size, canvas size, trim, reveal all, rotate image, duplicate image and calculations/apply image where supported.
- Auto tone/contrast/color, levels, curves, exposure, vibrance, hue/saturation, color balance, channel mixer, gradient map, photo filter, selective color, threshold, posterize and LUTs.
- Filter families: blur, sharpen, noise, pixelate, render, distort, stylize, video and other engine-supported filters; live previews and smart-filter masks.
- Proofing/color profiles, bit depth, channels, histogram and measurement.
- Print layout/print dialog only if the Android platform can provide a real print path; never represent a decorative button as printing.

## 5. PIXO-specific professional workflows

- Manga page import, crop, deskew, dewarp, page split, batch page handling and page ordering.
- Whitening and bubble cleanup with manual brush/fill, contiguous selection and boundary-aware edge control.
- Clone/heal/patch redraw on separate layers; preserve source artwork.
- Screentone creation and preservation, halftone frequency/angle/density and moiré-aware preview.
- Text removal as a separate reconstruction layer; OCR is assistive only.
- Speech balloons, tails, panel borders, lettering presets and Arabic/Japanese text layout.
- Batch export for chapters/pages and project metadata.

## 6. Android-specific parity requirements

- All declared tools must appear in All Tools regardless of compact-toolbar customization or hidden-tool preferences.
- Search must find tools by their visible names; tool groups and flyouts must remain discoverable without relying only on long press.
- Tool options must be reachable with touch, with practical hit targets and scrollable layouts.
- Stylus pressure/tilt must gracefully fall back to finger/mouse input.
- No desktop-only keyboard shortcut may be the only way to access a feature.
- Every destructive operation must have a preview, undo path or explicit confirmation as appropriate.
- Large-image operations must use bounded memory, tiled/proxy processing or a clear capability limit.
- The app chrome remains English-only; text objects support Arabic RTL, Japanese and mixed scripts.

## 7. Audit status and release gate

For every item above, record:
1. Engine implementation path and whether the operation is genuinely implemented.
2. UI entry point and whether it is visible/reachable on Android.
3. Options and supported modes.
4. Layer, mask, selection and blend-target behavior.
5. Undo/redo and cancellation behavior.
6. Touch/stylus behavior.
7. Memory/performance strategy for Medium ARM32 and Strong ARM64.
8. Source-level regression coverage; later, real-device verification.

Use these states: **Existing—unverified**, **Needs Android adaptation**, **Missing**, **Implemented—source reviewed**, **Device verified**, **Unsupported with reason**.

Do not claim “all Photoshop tools” are complete until the audit is closed. Some Adobe cloud, subscription, proprietary-format and generative features may not be reproducible exactly; implement local, open, functionally equivalent workflows where feasible and document genuine limitations rather than faking parity.


## 8. First source-review pass — 2026-12-18

This is an evidence log, not a completion claim. It records what the source review has confirmed so far and what still needs inspection.

### Confirmed source facts

- `Tool::ALL` declares 69 entries in `crates/ui-egui/src/state/tool.rs`.
- `TOOL_SECTIONS` in `crates/ui-egui/src/panels/toolbar.rs` contains the same 69 entries; the source comparison found no missing or unexpected toolbar entries.
- The phone layout has a dedicated All Tools browser in `crates/ui-egui/src/mobile.rs`; it is separate from the compact tool strip. Its search, touch access, and actual selection behavior still need individual review.
- Clone Stamp and Healing Brush share clone-source parameters in `crates/ui-egui/src/tools/retouch_ui.rs`; the source handles aligned sampling, sample-layer scope, clone-source slots and offsets. `finish_stroke` dispatches to distinct engine commands.
- Pattern Stamp has its own pattern, scale, angle, alignment, impressionist and deterministic stroke-seed parameters in `retouch_ui.rs`.
- History Brush and Art History Brush have separate command paths and options.
- Blur, Sharpen, Smudge, Dodge, Burn and Sponge have separate engine command mappings and tool-specific options.
- The Gradient tool has a live Gradient Fill layer workflow in `crates/ui-egui/src/tools/gradient_ui.rs`, including on-canvas handles/stops and a commit-on-release design.
- Eyedropper options and sampling behavior are implemented in `crates/ui-egui/src/tools/eyedropper_ui.rs`; source tests cover sample sizes, layer scopes, foreground/background sampling and mask sampling.
- Stamp Visible and Stamp Down have dedicated shortcut/command regression tests in `crates/ui-egui/src/stamp_tests.rs`.

### Initial audit states

| Area | Current audit state | Evidence / remaining work |
|---|---|---|
| Tool registry and desktop flyout membership | Implemented — source reviewed | 69 declared tools match the toolbar groups; this does not prove each tool's behavior. |
| Phone All Tools discovery | Existing — unverified | Dedicated browser exists; verify search aliases, touch targets, tool selection and small-screen reachability. |
| Clone Stamp / Healing Brush | Existing — unverified | Source parameters and command dispatch found; inspect engine algorithms, source panel UX, masks, undo and mobile options. |
| Pattern Stamp | Existing — unverified | Dedicated pattern parameters found; inspect pattern library, rendering and mobile controls. |
| History / Art History Brush | Existing — unverified | Separate command paths found; inspect history-source semantics and brush behavior. |
| Blur / Sharpen / Smudge / Dodge / Burn / Sponge | Existing — unverified | Dedicated command mappings found; inspect pixel algorithms, edge handling and preview/commit parity. |
| Gradient | Existing — unverified | Live fill-layer editor found; inspect classic mode, masks/channels, presets and touch interaction. |
| Eyedropper | Implemented — source reviewed | Options and tests cover sampling size/scope and mask behavior; device verification remains. |
| Stamp Visible / Stamp Down | Implemented — source reviewed | Dedicated command/shortcut tests exist; device verification remains. |

### Next source-review targets

1. Trace every `Tool` through canvas input dispatch to its real engine operation; identify tools that currently fall through, share a placeholder handler, or only expose a toolbar label.
2. Inspect the engine implementations behind selection, retouching, paint, crop, path and transform commands; record unsupported modes explicitly.
3. Audit the phone All Tools dialog and tool options for discoverability and touch usability, rather than assuming desktop UI parity.
4. Add regression tests for confirmed gaps before marking any additional tool source-reviewed.
5. Do not start typography, AI or export work until the Phase 1 tool audit and fixes are complete.


### Canvas input-dispatch review

Reviewed `crates/ui-egui/src/canvas/tool_input.rs` and the related retouch/paint paths. The following interactions have explicit input routing in source (algorithmic correctness and device verification are separate gates):

- Magic Wand dispatches to `select.magicWand` with tolerance, contiguous, anti-alias, sample-all-layers and selection mode.
- Magic Eraser dispatches through its dedicated click handler.
- Paint Bucket dispatches to `paint.bucket` with foreground/pattern content, tolerance, contiguous, anti-alias, sample scope, opacity, blend/clear mode and active paint target.
- Red Eye dispatches to `paint.redEye` with pupil-size, darkening and active target parameters.
- Polygonal Lasso uses a dedicated click/point workflow.
- Pen and Curvature Pen have dedicated vector pointer handlers; Path Selection resolves vector components and starts component dragging.
- Type, Vertical Type and both Type Mask tools route through the type tool's pointer handler before generic painting.
- Clone Stamp and Healing Brush use Alt/Option-click to set a source point; their strokes then use the retouch command path.
- Brush-like tools share stroke input plumbing, but their release path branches into tool-specific commands in `retouch_ui.rs`. Shared pointer plumbing is not evidence that all brush-like algorithms are equivalent.

This pass did not establish complete coverage for every tool. In particular, continue tracing the marquee variants, lasso variants, crop/frame/slice family, object selection, shapes, measurement tools, navigation tools and the remaining erasers/brushes through their engine commands and Android controls.


### Selection, crop, vector and transform source review

Reviewed `magnetic_lasso_ui.rs`, `perspective_crop_ui.rs`, `crop_ui.rs`, `vector_ui.rs`, `transform_tool.rs` and `canvas/selection.rs`.

- Magnetic Lasso has a dedicated edge-following interaction, fastening points, straight/freehand modifiers, close/cancel behavior and a dedicated `select.magneticLasso` command. Source-level tests exist for its UI behavior.
- Perspective Crop has a four-corner quadrilateral workflow, convexity validation, perspective grid, W/H output sizing and a dedicated `image.perspectiveCrop` commit path.
- Crop has a separate crop-mode state machine, classic-mode option, rotate/resize/move gestures, aspect-ratio constraints, keyboard nudges and dedicated crop UI/tests.
- Vector tools are routed through `vector_ui` and engine `shape.*` / `path.*` commands. Pen, Curvature Pen, path selection and shape editing have dedicated source modules and regression tests.
- Free Transform has live preview and a single `edit.transform` commit path covering scale, rotate, skew, distort and perspective; warp has its own module and tests.
- Selection movement distinguishes outline movement, cut-and-move, copy-and-move and floating-pixel workflows. This is more than a simple selection rectangle, but still needs mask/channel and touch verification.

| Tool family | Current audit state | Evidence / remaining work |
|---|---|---|
| Magnetic Lasso | Implemented — source reviewed | Dedicated edge-following state machine and tests; verify stylus/touch edge tracking and large-canvas performance. |
| Crop | Implemented — source reviewed | Dedicated mode state machine and tests; verify mobile options, crop presets and destructive/non-destructive behavior. |
| Perspective Crop | Existing — unverified | Dedicated quad and perspective command found; verify output sizing, undo and touch corner manipulation. |
| Pen / Curvature Pen / Path Selection | Existing — unverified | Dedicated vector handlers and regression tests found; inspect all anchor operations, direct selection, path persistence and mobile controls. |
| Free Transform | Implemented — source reviewed | Live preview/commit and transform regression tests found; verify warp, masks, text/vector targets and touch handles. |
| Selection move/copy/cut | Existing — unverified | Explicit selection drag modes found; verify channel masks, floating selections, modifier alternatives on touch and undo. |

### Mobile All Tools search improvement

The previous phone search matched only the canonical tool label. This made common terms such as “clone”, “wand”, “color picker”, “text” and “selection” fail when they were not literal substrings of the visible tool name.

- Added additive English search aliases for common tool names and tasks in `mobile.rs`.
- The visible labels remain canonical and the app chrome remains English-only.
- Added regression tests for Clone Stamp, Magic Wand, Marquee selection, Eyedropper color picker and Type typography aliases, plus negative and empty-query cases.
- This improves discoverability only; it does not change the underlying tool behavior.
- No build or test run was performed, per the project release gate. Source compilation and test execution remain pending until the user authorizes builds after feature completion.


### Further tool-family audit — 2026-12-18

Reviewed `frame_tool.rs` and its tests, `slice_ui.rs` and its tests, `artboard_tool.rs`, `direct_select.rs` and its tests, `canvas/rulers.rs`, and `analysis_ui.rs`.

- Frame Tool is a persistent frame/group workflow with separate frame/content/both targets, editable geometry, live preview, transform integration and undoable commands. Regression tests cover drawing rectangular/elliptical frames, resize, move, cancel, target switching, shape modifiers and transform behavior.
- Slice and Slice Select have dedicated pointer state, stored/automatic slice resolution, resize/move, lock handling, fixed-ratio/fixed-size options, promote/divide/delete actions and regression tests. Export behavior and touch ergonomics still need verification.
- Artboard Tool has dedicated pointer handling, create/move/resize, plus-button actions, snapping and options; tests cover creation, resize, move and orientation-aware handles.
- Direct Selection has dedicated vector-anchor/handle editing, preview-before-commit and undoable edits. Tests cover anchor movement, handle coupling, modifier selection, deselection and in-progress Pen editing.
- Ruler and Count are handled in `analysis_ui.rs`; Count has tests for hidden-marker visibility behavior, and Ruler has tests for Shift-constrained drawing and endpoint editing.
- Note is included in the same analysis tool event handler; dedicated keyboard/delete and visibility tests exist.
- Rulers, guides, grid, units and guide drag/readout are implemented in `canvas/rulers.rs`; these are canvas/workspace features and should not be confused with the Ruler measurement tool.

| Tool family | Current audit state | Evidence / remaining work |
|---|---|---|
| Frame | Implemented — source reviewed | Dedicated persistent frame model and regression tests; verify mobile options and export composition. |
| Slice / Slice Select | Implemented — source reviewed | Dedicated create/select/resize/promote/divide/delete workflows and tests; verify export output and mobile hit targets. |
| Artboard | Implemented — source reviewed | Dedicated artboard model and tests; verify export-per-artboard and mobile options. |
| Direct Selection | Implemented — source reviewed | Dedicated vector anchor/handle editing and tests; verify stylus/touch precision and path persistence. |
| Ruler / Count / Note | Existing — source reviewed | Dedicated analysis event handlers and targeted tests; verify notes persistence/export and touch controls. |
| Quick Selection | Connected through retouch stroke completion; selection modes and Enhance Edge exposed | `retouch_ui::finish_stroke` commits brush paths through `select.quick`, forwarding brush size, selection mode, Sample All Layers and Enhance Edge. The options bar exposes New/Add/Subtract/Intersect. The redundant unreachable gesture branch was removed. The desktop and phone options strips share this options-bar renderer; touch sizing and runtime behavior remain unverified. |
| Object Selection | Canvas click/drag path and hover preview traced; mobile UX still unverified | `canvas.rs` draws `object_finder::draw`; `gesture.rs` dispatches the completed point/rectangle through `finish_object_selection`. Engine sampling and cache behavior plus modifier tests exist. Review touch-first options and runtime behavior before marking complete. |

### Important next engineering gap

Quick Selection and Object Selection must not be represented as finished merely because they are listed in `Tool::ALL`. The engine algorithms do exist: `select.quick` uses the local quick-selection segmentation algorithm, and `select.object` uses local GrabCut-based object selection with a debounced Object Finder preview/cache. Object Selection's end-to-end path is now traced: the canvas draws `object_finder::draw`, pointer clicks flow through `tool_event`, and `gesture.rs` commits the point/rectangle selection via `finish_object_selection`; its unit tests exercise click modifiers and cache behavior. Its mobile option-bar ergonomics still need review. Quick Selection's actual stroke commit is in `retouch_ui::finish_stroke`; the selection mode now follows the options bar and modifier keys, and the options bar exposes all four selection modes plus Sample All Layers and Enhance Edge. The dead duplicate branch in `gesture.rs` has been removed. Mobile brush-size affordance and runtime behavior still need review. Any AI model-backed enhancement remains part of the later AI phase; no paid API or cloud dependency is assumed.

Quick Selection integration correction: the effective commit path is `retouch_ui::finish_stroke`, called before the canvas gesture's generic tool match. It now uses `document_selection_mode` and forwards the existing Enhance Edge option. The options bar now exposes New/Add/Subtract/Intersect, Sample All Layers and Enhance Edge. The unreachable duplicate handler previously added to `gesture.rs` has been removed. The engine's explicit Intersect mapping remains in place. This is a source-level change only; tests/builds were not run per the project instruction.

Brush and eraser source review: `paint_mouse.rs` keeps per-tool brush settings (including size, hardness, mode, opacity, dynamics and smoothing) and swaps them on tool changes. `brush_cmds.rs` parses pressure, tilt, rotation and timing from stroke points, resolves brush settings, and routes normal Brush/Eraser strokes through `paint.stroke` and Pencil-mode erasing through `paint.pencil`. `eraser_ui.rs` exposes Eraser Brush/Pencil/Block modes, Magic Eraser tolerance/anti-alias/contiguous/Sample All Layers/opacity, and Background Eraser sampling/limits/tolerance/foreground protection; `eraser_cmds.rs` contains the corresponding local algorithms and live Background Eraser preview. This confirms distinct source paths, not parity or device-level verification; next inspect mobile options, brush dynamics coverage, mask/locked-layer behavior and undo.

Mixer Brush UI update: the options bar now exposes Wet, Load, Mix and Flow percentages; Sample All Layers; Clean After Stroke; Load After Stroke; and explicit Load Brush / Clean Brush actions. These controls update the existing per-tool brush settings through the brush-panel commit path and call the existing mixer load/clean engine commands. The reservoir state is shown as Loaded or Empty. The phone bottom options row and desktop options bar share `panels::options_strip`, so these controls are reachable from the mobile options row as well. Touch ergonomics and the engine's live preview, sampling, and persistent mixer-state behavior remain source-reviewed only; no build/tests were run.



### Follow-up source signature check — 2026-12-18

The Mixer Brush UI change was checked against the actual widget, engine settings and command declarations (source inspection only):

- `widgets::value_field` accepts the exact `(&mut Ui, &mut f32, RangeInclusive<f32>, &str, f32)` call shape used by Wet / Load / Mix / Flow; the percentage range and suffix are compatible.
- `BrushSettings` contains a `mixer: MixerSettings` field. `MixerSettings` defines all six controls used by the UI: wet, load, mix, flow, sample-all-layers, clean-after-stroke and load-after-stroke.
- The reservoir indicator reads `Session.tools.mixer.reservoir`, matching the engine's separate persistent `MixerState`.
- `brush.mixer.load` and `brush.mixer.clean` are registered engine commands; both mutate `Session.tools.mixer` and return the resulting state.
- `brush_panel::commit_gesture(app, ctx, before, after)` has the exact signature used by the options bar and sends the changed brush fields through `tools.setBrush`.

No signature mismatch was found in these paths. This is not a compilation or runtime guarantee; no build or tests were run.

### History Brush / Art History Brush follow-up

- The options bar maps History Brush to `paint.historyBrush`, forwarding the current brush blend mode, opacity and flow.
- Art History Brush maps to `paint.artHistoryBrush` and forwards style, area, tolerance and opacity.
- The engine command registry declares separate History Brush and Art History Brush commands. Art History Brush has a dedicated local algorithm module with style-based dab placement, bounded stroke coverage, history-source resolution, selection-mask handling and transparency-lock handling.
- The UI currently relies on the History panel's selected source/default snapshot rather than exposing a separate state/snapshot picker in the brush options bar. The History panel source-selection workflow, cross-size rejection and end-to-end mobile access still need a focused pass.
- Status remains **Existing — source reviewed, runtime/device unverified** for both tools. Do not count them as complete.

### Count clarification

- Declared toolbar tools: **69**.
- Tools missing from the desktop toolbar grouping: **0** (the source comparison previously found an exact 69/69 match).
- Tools confirmed complete end-to-end on Android: **0 claimed**. Device verification has not been performed.
- A trustworthy count of functionally missing tools cannot yet be stated: the audit still has unreviewed engine/UI/undo/mask/touch paths, and several source-reviewed entries remain explicitly unverified. Do not subtract “source reviewed” families from 69 and call the remainder missing; the audit must be completed per tool and mode first.


### Brush engine settings and mobile discovery follow-up — 2026-12-18

Source review of `crates/ui-egui/src/panels/brush_panel.rs`, `panels/brush_sections.rs`, `canvas/paint_mouse.rs` and `mobile.rs`:

- Brush Settings exposes 13 sections: Brush Tip Shape, Shape Dynamics, Scattering, Texture, Dual Brush, Color Dynamics, Transfer, Brush Pose, Noise, Wet Edges, Build-up, Smoothing and Protect Texture.
- The first eight sections have dedicated property panes. Noise, Wet Edges and Protect Texture are switch-only rows; Build-up exposes its rate; Smoothing exposes its amount and catch-up modes.
- Dynamics expose Off, Fade, Pen Pressure, Pen Tilt, Stylus Wheel, Rotation, Initial Direction and Direction controllers. Brush Pose exposes tilt X/Y, rotation and pressure overrides.
- Texture and Dual Brush expose pattern/tip, scale/size, blend mode and their associated jitter/scatter controls. Mixer Brush settings are also surfaced in Transfer.
- Brush settings are saved per tool by the canvas brush synchronization path. The source also carries stylus pressure/tilt data into stroke points. This is source evidence only; hardware and Android stylus behavior remain unverified.
- The phone All Tools dialog derives its visible list from toolbar sections, filters across the full declared tool registry, displays a live match count and uses a scrollable grid with touch-sized rows.
- Expanded search aliases for artboard, measurement, annotation, color sampling/replacement, Mixer Brush, Pencil, history brushes, vector anchor editing, shapes, slices, frames and view rotation. Added alias regression assertions. Search aliases are discovery aids, not new tools.

### Toolbar inventory count by family

The 69 declared tools currently break down as follows. These are inventory counts, not feature-completion counts.

| Family | Declared tools |
|---|---:|
| Navigation and document layout | 2 |
| Selection and crop | 15 |
| Sampling and measurement | 5 |
| Retouching and repair | 6 |
| Painting and stamping | 19 |
| Paths, type and shapes | 19 |
| Canvas navigation | 3 |
| **Total** | **69** |

### Current status after this pass

- No additional toolbar tool was invented or duplicated: all 69 already have registry entries and toolbar grouping.
- Mobile All Tools discovery is improved by broader aliases, but actual use of every tool on the target Android device remains unverified.
- Brush Settings coverage is source-reviewed at the panel level; each brush algorithm, per-tool options, pressure/tilt, selection/mask behavior, undo, performance and Android ergonomics still require individual review.
- No build, test, APK or workflow was run. The source changes and assertions have not been compiled or executed.


### Airbrush rate control gap fixed — 2026-12-18

A source trace found that the Brush Settings section body already had a Build-up Rate field, but the section list intentionally treats Build-up as a switch-only row (as covered by existing UI tests). That left the rate setting with no reachable control in the Brush options bar.

- Added a Rate numeric field beside the airbrush toggle when the active tool is a brush and airbrush-style Build-up is enabled.
- The field uses the existing numeric value widget, a bounded range of 1–200 and the `/s` suffix, and edits the same `BrushSettings.build_up_rate` value consumed by the paint engine.
- Added a UI regression test asserting the current rate is exposed while Build-up is enabled and hidden while disabled.
- The test was added but **not run**, per the project release gate. Compilation and touch behavior remain unverified.

### Mobile panel-tab access and channel/mask source review — 2026-12-18

A touch-navigation gap was found in the phone's panel sheet: it selected the group's current dock tab and rendered its body, but did not draw the sibling tab controls. This meant the phone sheet could open the Layers group but could not switch from Layers to Channels or Paths (and had the same issue for other multi-tab groups).

- Added a horizontally scrollable, 44-point-high tab strip to the mobile panel sheet. It reads the existing Group::tabs definitions, highlights the current tab, and writes selection back to app.ui.dock_tabs.
- This exposes Layers / Channels / Paths, History / Actions / Layer Comps, Color / Swatches / Gradients / Patterns, Navigator / Histogram / Info, and other sibling tabs through touch controls. The tab body still uses its existing shared renderer and scrolling behavior.
- Source review of channels_panel.rs confirms rows for composite, color components, alpha/spot channels, Quick Mask and the selected layer mask; row interactions route to channel target/visibility, load-as-selection, duplicate/delete/rename/options and related engine commands. Drag-to-footer workflows are also documented in the panel source.
- Source review of mask_props_ui.rs confirms non-destructive pixel-mask and vector-mask Density / Feather controls plus Select and Mask, Color Range and Invert actions. layers.rs separately contains layer blend/opacity/fill/lock controls and layer list interactions.
- Mobile tab navigation is now implemented in source, not device verified. Channel/mask algorithms and every interaction still require engine/undo/touch/performance review; no claim of full parity is made.

### Mobile tool-search precision fix — 2026-12-18

- Alias matching now requires at least two query characters, preventing a one-character fragment inside a long alias from surfacing unrelated tools. Canonical visible tool names retain their normal substring matching.
- Added a regression assertion for a one-character alias false positive. Test not run.
- No build, test, APK or GitHub Actions workflow was run.

### Eraser, retouch and layer-mask command-path review — 2026-12-18

Source review of `tools/eraser_ui.rs`, `engine/cmd/eraser_cmds.rs`, `tools/retouch_ui.rs`, `panels/layers.rs` and `panels/mask_props_ui.rs`:

- Magic Eraser UI forwards click coordinates, tolerance, anti-alias, contiguous mode, Sample All Layers and opacity to `paint.magicEraser`. The engine validates finite coordinates, requires an active raster layer, respects the current selection and pixel locks, samples either the active layer or the composite, and records one edit. Clicking outside document bounds is a no-op.
- Background Eraser UI forwards sampling (Continuous / Once / Background Swatch), limits (Discontiguous / Contiguous / Find Edges), tolerance and Protect Foreground Color. The engine resolves the brush, validates stroke coordinates, checks pixel locks, respects selection, converts Background to a normal layer when transparency is required, and has a separate live-preview path using the same settings.
- When a color-channel target is active, Background Eraser uses a channel-aware effect that preserves unselected channels and alpha. For an opaque source it calculates temporary erase coverage without changing the real layer format. These are source-level observations; image-difference, undo and color-depth tests remain necessary.
- The retouch UI has shared parameter builders for Clone Stamp / Healing Brush, History Brush, Blur / Sharpen / Smudge / Dodge / Burn / Sponge, Color Replacement and Pattern Stamp. Live preview and commit intentionally share parameter construction for several stroke families. This does not prove every engine algorithm or panel workflow is complete.
- Layers source includes blend mode, opacity, locks, fill, row selection/reordering and lock behavior for Background layers. Mask Properties exposes non-destructive pixel-mask and vector-mask Density / Feather; pixel masks also expose Select and Mask, Color Range and Invert actions.
- Remaining verification gaps: per-tool engine registration and target routing; undo/redo and live-preview parity; selection and channel interactions; 8/16/32-bit and color-mode behavior; large-canvas performance; touch/stylus ergonomics; and tests on both target Android profiles. No tool in this batch is marked device-verified or fully complete.

No code behavior was changed in this source-review batch. No build, test, APK or GitHub Actions workflow was run.


### Pen, Paths, Shapes, Crop and Transform source review — 2026-12-18

Source review of `tools/vector_ui/pen.rs`, `vector_ui/shapes.rs`, `vector_ui/paths_panel.rs`, `vector_ui/path_ops.rs`, `tools/shape_options.rs`, `tools/crop_ui.rs` and `tools/transform_tool/options_bar.rs`:

- Pen source supports closing a path on its first anchor, continuing an open path from an endpoint, editing the last anchor's outgoing handle, symmetric handle pulls, Shift 45-degree constraints, Freeform Pen trace fitting with straight-segment breaks, and ownership capture so a draft commits to the document/layer/path target where drawing began. The source also guards stale draft targets before commit.
- Paths panel rows include saved paths, Work Path and the active shape/vector-mask path. Source exposes row context actions for Make Selection, Fill Path, Stroke Path, Save/Duplicate/Rename and delete workflows; Path Selection moves whole paths or selected components and can pick shape layers by clicking their geometry.
- Shape tools share fill/stroke paint sources and support gradient paint. Geometry includes Shift-constrained proportions, Alt-from-centre drawing, rounded rectangles, ellipses, triangles, polygons, lines with arrow options and custom-shape presets. Polygon exposes a Sides control.
- **Star Tool gap identified and subsequently fixed:** the initial review found hardcoded five-point / 0.5-ratio geometry. The follow-up implementation below adds persisted Points and Inner Radius controls, routes the values through preview/commit/Work Path geometry, and edits selected live Star layers. Source regression coverage was added; it remains uncompiled and unrun.
- Crop source documents a full interactive frame workflow: draw/move/resize/rotate, Shift/Alt constraints, ratio presets, straighten, keyboard nudges, portrait/landscape swap, pending-frame undo/redo, commit and cancel. This is substantial source coverage but still needs touch-specific validation and engine command/undo review.
- Transform source includes numeric readouts and affine decomposition for scale/rotation/skew, pivot-based edits, warp grid selection, custom mesh handling, reset, commit/cancel and mode switching. The source review did not establish complete parity for every transform mode (including Puppet Warp, Liquify, perspective and content-aware scale); each requires its own pass.
- Mobile UI uses the shared editor and touch-specific row/gesture handling, but this review did not trace every Pen/Paths/Shape/Crop/Transform option through the phone options sheet. Android reachability and stylus precision remain unverified.

### Follow-up required from this pass

1. Verify mobile access to shape fill/stroke editors, custom-shape picker, crop presets/straighten and transform numeric fields without horizontal clipping.
2. Continue separate source audits for Perspective Crop, Puppet Warp, Liquify and Content-Aware Scale; do not mark the Transform family complete based on Free Transform/Warp alone.
3. Continue command-level and mobile verification for Pen/Paths after the source-level review below.

No code behavior was changed in this review batch. No build, tests, APK or GitHub Actions workflow was run.


### Star Tool options implemented — 2026-12-18

- Added persisted per-tool `star_points` and `star_ratio` options, defaulting to five points and a 50% inner radius. The point count is bounded to 3–100; the UI exposes Inner Radius as a bounded percentage.
- Shape-mode creation and Work Path mode now pass the same options into the shared live-shape geometry path, so drag preview and commit stay aligned.
- When a live Star shape layer is selected, the Star options bar reads its point count / inner radius and edits those live parameters through `shape.edit`, preserving the shape layer and its editability. Non-star selected shapes are not accidentally converted when changing the next Star Tool's options.
- Added source regression coverage for point count, inner-radius geometry, live shape persistence across undo/redo, and Work Path geometry. The test was added but **not run**.
- Status: **Implemented in source — compile, test, mobile layout and device verification pending**. No build, test, APK or GitHub Actions workflow was run.


### Pen / Paths command trace and Path Selection feedback fix — 2026-12-18

Source trace of `vector_ui/pen.rs`, `vector_ui/path_ops.rs`, `vector_ui/paths_panel.rs`, `engine/cmd/vector_cmds.rs`, `engine/cmd/vector_cmds/paths.rs`, `shape.rs` and `vector_mask.rs`:

- The Pen commit path routes new shape layers / compound shape edits through `shape.create`, `path.set`, and resumed edits through `shape.edit`; targeted vector-mask subpaths use `layer.vectorMask.edit`. Failed commits retain the draft and surface an error; ending a refused draft attempts to preserve it as a Work Path.
- The Paths panel exposes saved, Work, shape-layer and vector-mask paths, with context actions for selection, fill, stroke, save, duplicate, rename and delete. Shape paths are deleted with their owning layer; vector masks use their dedicated delete command.
- Engine path edits, selection conversion, fill/stroke, shape edits and vector-mask changes route through document edit/history transactions. Path parsing / tessellation validation occurs before committing a new or appended path; selection mode and feather inputs are validated before rasterization. Vector-mask edits validate density/feather and distinguish shape-layer paths from ordinary vector masks.
- Path Selection previously discarded the result of whole-path move commands. A rejected move (for example, an engine-side validation or lock refusal) therefore left no visible reason in the status bar. It now forwards the returned error to the standard UI status/error state, matching the selected-component move path.
- This is a source-level correction and command trace. No tests were run; compile, undo/redo interaction, mobile hit targets, stylus accuracy and device behavior remain unverified.


### Puppet Warp commit error handling — 2026-12-18

- Puppet Warp exposes Rigid / Normal / Distort modes, mesh density, expansion, mesh visibility and selected-pin depth / rotation controls; its pin-edit state has local undo/redo.
- Found a commit-path defect: the UI removed the active Puppet session and discarded the engine command result. A rejected warp could silently close the editor and lose the editable pin/mesh state; the control-channel API also reported success unconditionally.
- Commit now returns a `Result`. On engine failure it restores the same Puppet session, preserves pins/mesh for correction or cancellation, and reports the error through the app status bar. The control-channel operation now propagates the error and only reports committed on success.
- Source-only correction. No tests/builds/APKs/GitHub Actions were run; engine runtime, command undo/redo, and Android touch behavior remain unverified.


### Perspective Crop commit feedback — 2026-12-18

- Perspective Crop already keeps its pending four-corner frame when the engine refuses a commit, allowing the user to correct the quad or size values.
- The commit handler previously ignored the error result, so the frame remained without reliably displaying the engine's rejection reason. It now writes the returned reason to the shared status bar and marks it as an error while retaining the pending frame.
- Source-level correction only; perspective math, command undo/history and touch interactions still require runtime/device verification. No tests/builds/APKs/GitHub Actions were run.


### Phone transform action hit targets — 2026-12-18

The phone options strip already keeps the transform action cluster reachable: it measures the options content, gives the horizontal row at least that width, and uses the same drag-aware scroll state as the tool strip. The transform bar pins Commit/Cancel (and Warp Reset/mode controls) at the far end of that content row, so scrolling to the end exposes the actions without moving them off the row.

A separate touch-target issue was found: the transform action icons were still allocated at the desktop size (26 pt), even though the phone options row is 44 pt tall and the phone toolbar uses 44 pt targets. The transform bar now allocates 44 pt hit areas when the phone layout is active, retaining 26 pt controls on desktop. Its reserved action width scales with the target size so the pinned controls remain inside the scrollable content. This is a source change only; no build, test, APK or device run was performed. Galaxy A02 touch behavior remains unverified.


### Crop handle reach on phone layout — 2026-12-18

The Crop tool's edge/corner hit tolerance was fixed at 8 screen points for every layout. That is a small target for finger-driven resizing on a phone. The source now uses a 22-point reach when the phone layout is active, while preserving the existing 8-point desktop behavior. The tolerance remains converted to document-space by the current view zoom, so the intended target size is screen-relative rather than tied to image resolution. This is source-reviewed only; no build, test, APK or physical-device verification was run. The phone-layout flag is used here consistently with the existing responsive options-bar behavior; final reach/overlap ergonomics still require testing on a real device.

### Mobile editing usability and command-state reliability pass — 2026-12-18

This pass extends the earlier Crop / Transform / Pen / Paths review into touch ergonomics, destructive-command feedback, and editing-session recovery. These are source changes, not a claim of complete Photoshop feature parity.

#### Shared touch geometry and vector controls

- Added the shared mobile canvas hit-radius selector. Its source regression test covers desktop and phone values; the test was added but **not run**.
- Pen anchor/handle picking, Curvature Pen anchor picking, Direct Selection component picking, Path Selection, path overlay anchors, and Gradient endpoints now use a 20-point phone reach while retaining their previous 6–8 point desktop reach. Transform handles and perspective / puppet / distort control points also use a finger-sized phone reach.
- Crop handles retain the separately documented 22-point phone reach.
- These values are hit radii, converted by the current point zoom where applicable; this does not prove that handles never overlap on a particular device or at every zoom level.

#### Command feedback and edit-state preservation

- Canvas tool commands for Magic Wand, Paint Bucket, Red Eye and shape-layer selection now surface engine errors rather than silently ignoring the result. Floating-selection drop failures also stop the follow-on path instead of behaving as if the drop completed.
- Gradient live updates, creation, stop editing and related preset / property updates now route rejected commands to the normal status/error UI.
- Clone Stamp source selection now asks the engine to accept the new source before it changes the local source marker, clears its offset or displays the success message. A rejected source command no longer gets overwritten by a false-success status.
- Perspective Warp commit now returns the engine error and restores the same editable perspective session and planes if the engine refuses the commit. The control-channel operation reports success only after a successful commit.
- Magnetic Lasso retains its traced draft when the engine rejects conversion to a selection, so the user can correct it or try again.
- These changes preserve or report UI state around failed commands; they do not replace engine-side validation or runtime verification.

#### Phone options and paint controls

- The options bar now sizes a set of compact controls to 40 points while phone gestures are active; desktop sizes remain unchanged. This covers the relevant brush / mixer / selection / gradient / crop / pressure controls.
- Shape fill and stroke swatches keep their existing artwork but use a 40-by-40 phone hit region.
- Paint Picker type choices, paint-type buttons, colour cells, recent-colour cells and folder rows use phone-sized hit regions. Recent-colour grid height is recomputed for the larger cells, and folder icons are vertically centered in the taller rows.
- The Shape Stroke editor raises phone control interaction height to 40 points.
- Brush Picker actions (settings, new preset, options) use larger phone hit targets.

#### Select and Mask, Liquify and warp dialogs

- Select and Mask now has a dedicated phone layout rather than the desktop three-column composition with a fixed-width properties column. It uses a horizontally scrollable options bar and tool strip, a full-width canvas, a collapsible Properties region, and a persistent Reset / Cancel / OK footer. Portrait uses a bottom properties sheet; landscape uses a side properties panel. The desktop three-column layout is retained.
- The Select and Mask canvas hit region is kept outside the Properties panel on short screens. Phone option buttons and tool buttons use larger targets.
- Liquify's phone tool strip, properties controls, preview toggle and commit/cancel row use larger touch targets while its desktop sizes remain unchanged.
- Puppet Warp and Perspective Warp options and commit/cancel controls use larger phone targets while retaining desktop sizes.
- Smart Filter's preview width and height now adapt to the phone content area; zoom buttons and interaction height are enlarged for touch.

#### Layers, Channels and Brush Settings panels

- Channel rows are 44 points high on phones and use the touch-aware row sense: finger drags scroll the list instead of capturing the drag for channel reordering, while mouse dragging retains the existing alpha/spot-channel reorder behavior. The visibility-eye artwork remains compact but its hit region expands on phones; footer buttons use 40-point targets.
- Layer rows are at least 44 points high on phones, including when thumbnails are disabled or compact Artboard rows are shown. The Layers panel footer, mask / style / link controls and its touch context-menu button use larger targets; desktop sizing remains unchanged.
- Brush Settings no longer assumes its desktop 540-point width on a phone. The mobile window fits the available content width, offers horizontally scrollable section tabs, uses the full remaining width for section controls, allows two-axis scrolling for dense settings, and keeps its preview and actions in a compact touch-friendly footer.
- The Brushes tab's group headers, grid/list toggles, preview sliders and create/delete/import actions use larger phone hit targets. Brush Picker action buttons also scale to phone hit regions.

#### Verification boundary and remaining work

- All changes in this section were made on pixo-dev and inspected again through GitHub source reads after writing. No Build, APK, test suite, GitHub Actions workflow, or physical-device session was run.
- The new shared hit-radius regression test and existing tests remain unexecuted. Compilation, borrow-checking, runtime layout, scrolling, canvas gesture arbitration, undo/redo, stylus pressure, memory behavior on 32-bit ARM, and Android 11 behavior remain unverified.
- In particular, the new Select and Mask, Brush Settings, Liquify, Puppet Warp and Perspective Warp phone layouts need a real-device pass in portrait and landscape. The code changes are not evidence that these surfaces are visually final on a Galaxy A02.
- This is a substantial mobile-usability / reliability pass, **not closure of the editing-tools phase**. Continue the source audit for any incomplete or disconnected tools, commands, selections, painting / retouch workflows, masks / channels, filters, color operations, import/export and recovery paths. Typography and AI remain intentionally out of scope until that editing audit is genuinely complete and the user explicitly authorizes verification builds/tests.

### Extended mobile editing, failure recovery and selection performance pass — 2026-12-18

This pass adds source changes on top of the earlier phone usability work. The release state remains source-reviewed only; it is not a claim of Photoshop parity.

#### Unified canvas reach and phone discovery

- Introduced one shared phone canvas-handle radius of 22 points (44-point diameter). Crop, Free Transform, Perspective / Puppet / other distort controls, Artboard, Frame (including its rotation affordance), Slice, Path / Direct Selection, Gradient, shape bounds, and ruler / measurement / sampler points now use the same phone reach while retaining each tool's existing desktop tolerance.
- The Curvature Pen and Path Selection canvas hit paths were included in the shared reach. This reduces the number of tool-specific touch constants that can drift apart.
- The phone options strip enforces a 44-point interaction height. The All Tools search field and close control now have 44-point targets; Artboard Align and Options controls use the same phone-aware size helper.
- These are geometry changes only. They do not prove the targets are visually separated at every zoom or comfortable on the Galaxy A02; portrait/landscape device review is still required.

#### Failed-command visibility and draft preservation

- Marquee selection, single-row / single-column selection, freehand Lasso, Patch / Content-Aware lasso conversion and Gradient commit now show rejected engine commands in the common status/error UI rather than silently dropping the result.
- Polygonal Lasso restores its points, mode and owning document if the engine refuses the selection. Magnetic Lasso likewise retains its traced path and reports the actual failure.
- Ruler, Count, Note, Color Sampler and Measurement Log actions now forward rejected engine operations to the status area. The analysis dialog's command execution also reports errors.
- Slice creation, move, resize, promote, delete, create-from-guides and Slice Options / Divide dialogs now surface errors. Failed slice promotion reports the engine reason instead of disappearing into an empty optional result.
- These changes improve recovery and feedback. They do not change the engine's selection mathematics or guarantee that every UI command in the application has been audited.

#### Select Subject performance correction

- The previous Select Subject command ran a 110,000-working-pixel saliency / SLIC / GrabCut pipeline synchronously from the command handler, despite the algorithm already exposing a cancellable `select_subject_with` path.
- The command now uses the engine's existing background-job manager. It captures the active document snapshot, locks the document while processing, maps job cancellation into the algorithm's `Interrupt`, and publishes the selection and cache only after successful completion. Repeated calls can still reuse the pixel-keyed cache.
- This is a performance and responsiveness improvement, not an AI implementation. `crates/algo/src/segment/subject.rs` explicitly describes the current method as classical heuristic salient-object detection, not a learned semantic segmenter. It is best suited to a distinct subject against a relatively plain background; nearby clutter and detached subject parts can still confuse it.
- Object Selection remains a classical GrabCut workflow (160,000 working-pixel rectangle budget; Object Finder uses a smaller working budget). It is not semantic AI object detection.

#### Verified feature limits and remaining performance blockers

- Color Range explicitly refuses `detectFaces: true` because face detection is not available. This must remain labelled unsupported until a real detector is supplied; the UI must not imply otherwise.
- At the time of this audit pass, Focus Area and the selection tools listed below had synchronous or insufficiently cancellable work. The follow-up section at the end of this file records the subsequent job/cancellation changes; do not use this earlier snapshot as the current implementation state.
- Select Subject's background job still does not certify the total memory footprint of image sampling, composite rendering, saliency buffers or full-resolution mask reconstruction on the Galaxy A02.
- The Remove, Patch and Content-Aware Move paths already impose pixel budgets and use background jobs for their expensive content-aware work; retain their explicit refusal limits rather than silently allowing allocations to grow without bound.

#### Tool-family routing source trace

The current 69-entry tool registry has explicit source routes across the canvas input and specialist handlers: pointer / marquee / Lasso and Gradient in the canvas gesture path; brush-like, stamp and retouch strokes in the stroke engine; Pen / anchor / path tools in Direct Selection and vector handlers; Crop, Perspective Crop, Frame, Slice, Artboard and Puppet / Liquify / Warp in their dedicated tool modules; analysis tools in the measurement handler; and Type variants in the type-tool handler. This confirms that the registry entries are not all merely toolbar labels. It does not prove algorithmic parity, every option's usability, complete keyboard parity, or the correctness of every menu command. The tool-by-tool engine, history, channel, mask and output audit remains open.

#### Verification boundary

- Source reads were repeated after the changes. No build, cargo check, test, APK, GitHub Actions workflow or physical-device session was run.
- The new phone hit-radius source regression test remains unexecuted. The Select Subject background-job change has not been compiled or exercised; native worker behavior, wasm/cooperative behavior, cancellation, selection-history application and cache reuse still require the deferred verification pass.
- This pass did not close the editing-tools phase. The source work continued in the next pass; the remaining items are tracked at the end of this document. Typography and AI remain out of scope until the editing audit is genuinely complete and the project reaches its explicit verification gate.

### Background selection, cancellation and mobile memory hardening — 2026-12-18

This follow-up moves several high-cost selection operations away from the immediate UI command path. It is a source change and manual source review only; it does not claim that every editing tool is complete or that the new code has been compiled.

#### Background work and cancellation

- Magic Wand now captures the active document and channel-view state, samples the visible grayscale mask/channel or the active-layer/composite pixels on the worker, and runs its contiguous flood fill or global colour scan as a cancellable job. Its antialias fringe reconstruction also checks cancellation. Existing selection-mode semantics (including Subtract / Intersect constrained to the current selection) are preserved in the worker snapshot.
- Quick Selection now runs its multilevel graph-cut selection and optional edge refinement through the job manager. The graph-cut attempt loop and full-resolution upsample path are interrupt-aware.
- Rectangle Object Selection now uses a cancellable GrabCut worker. Object Finder click misses also run their finer region-growth / GrabCut passes in the background; cache hits stay immediate. Region-growth and box-blur loops now check the interrupt.
- Focus Area now runs as a job. ARM32 builds use a 262,144-working-pixel analysis budget rather than the larger desktop/64-bit budget; the sharpness, guided-filter and full-resolution reconstruction boundaries check cancellation and report progress.
- Grow and Similar now run on background workers. Grow's contiguous frontier expansion checks cancellation while scanning and expanding; Similar checks cancellation during its full-image comparison.
- Select and Mask final edge refinement now uses the interruptible matting path inside a background job. The workspace detects the engine's actual pending response (job identifier), remains open while the job is running, closes only after successful completion, and preserves the user's edits when the job fails or is cancelled. The in-progress overlay reports progress and blocks conflicting workspace edits.
- Select Subject remains a cancellable job with a pixel-keyed cache; progress reporting was added to its saliency, GrabCut and reconstruction stages.

#### Failure recovery and mobile memory limits

- Crop gesture commits now restore the retained crop state and show the engine rejection reason when the crop command fails.
- Clone-source setup, Mixer Brush commits, Pen Work Path fallback saves, Path Selection layer activation and stroke render commits now report the engine failure instead of silently swallowing it.
- Magic Eraser runs its colour-region search as a cancellable background job. It samples the active pixel layer when Sample All Layers is off, and the visible composite when the option is on. The final edit is applied only after a successful worker result, and the canvas area is capped at 1 million pixels on ARM32 / 8 million on 64-bit builds to bound temporary image and flood-fill buffers.
- Expand / Contract / Border / Smooth / Feather now cap the actual affected work window rather than rejecting a large photograph just because its full canvas is large. The working mask cap is 4 million pixels on 32-bit builds and 32 million pixels on 64-bit builds; the existing padded-window cap is still applied before the filter runs. This avoids multi-gigabyte temporary masks on older ARM32 phones while allowing a small selection on a larger photo to be edited.

#### Remaining non-parity and performance blockers

- Color Range's final selection command now runs as a cancellable background job. Sampled-colour Lab conversion is chunked, coverage scans are interruptible, and non-sampled presets are chunk-processed. The job progress is mapped monotonically across Lab conversion, coverage, inversion and selection scoping. The working area is capped at 1 million pixels on ARM32 and 8 million on 64-bit builds; larger areas are refused with a clear message rather than risking an out-of-memory crash. The dialog's reduced preview remains separate from this final-resolution job. The Out of Gamut preset still calls its existing full-image gamut renderer as one worker stage; it is off the UI thread but not internally interruptible.
- Expand / Contract / Border / Smooth / Feather now execute on the background-job worker and use the bounded affected work window (4 MP ARM32 / 32 MP 64-bit). Their current morphology / blur kernels still run as one non-interruptible stage: cancellation is checked before and after the filter, not inside its loops, so the UI stays responsive but cancellation may take until the current filter completes. Progress is coarse rather than per-kernel.
- Select and Mask's edge-refinement computation is asynchronous, but the final output stage (decontamination, masked-pixel copy, layer/document construction) still performs substantial work after refinement and needs a separate memory / latency review.
- The new Magic Wand and Grow / Similar worker paths still allocate full-resolution sampling and mask buffers. Allocation guards exist at sampling boundaries, but peak concurrent memory has not been measured on a 32-bit handset.
- Color Range's hard work-area ceiling is a safety bound, not a proof of a stable peak-memory footprint. Its composite rendering, selected-area mask conversion, and output surface still need memory profiling on a 32-bit handset.
- Magic Eraser's cap bounds the sampled raster, but the composite render plus RGBA8 image, flood-fill marks and returned mask still need peak-memory measurement on target ARM32 hardware.
- Tool options, menu-command coverage, live keyboard parity, selection/channel/mask interactions, undo/redo, export and recovery workflows still need a systematic source audit. A tool being registered, listed or routed to a handler does not establish that its full Photoshop-equivalent behavior is complete.

#### Verification boundary

- All changes remain on pixo-dev. No build, cargo check, test, APK, GitHub Actions workflow or physical-device session was run.
- The added regression tests remain unexecuted. Native worker dispatch, cooperative/wasm behavior, cancellation races, job history application, memory ceilings and Galaxy A02 Android 11 touch behavior remain unverified.
- The editing-tools phase is not yet closed. Typography and AI remain deferred until the remaining tool/command audit and source fixes are complete. Any verification build or test run remains gated on the user's explicit approval.

### Follow-up: finish heavy selection work off the UI thread — 2026-12-18

This pass continues the selection-performance work. All changes are source-only and remain uncompiled / untested under the user's verification gate.

#### Select and Mask output preparation

- The asynchronous Select and Mask job previously returned the refined mask to the UI thread, then performed decontamination, masked-pixel extraction and output-surface cloning inside the job's apply callback.
- Those potentially large pixel operations now run in the worker before the result is published. The worker prepares the output surface and optional layer mask; the apply callback is left with the document/history transaction and, for a new document, lightweight document metadata setup.
- Cancellation is checked before and after decontamination / masked-copy preparation. Those two underlying operations do not yet accept an interrupt internally, so cancellation may wait for the current operation to finish. Their temporary peak memory also remains to be profiled on a 32-bit handset.

#### Out of Gamut / Color Range

- The Out of Gamut preset previously called the full-canvas flatten path, allocating a second full RGBA composite before creating its one-byte mask.
- It now renders the document composite in 64-row strips, writes directly into the output mask, validates every strip's expected pixel dimensions, and checks cancellation periodically while evaluating pixels. This avoids holding a second full-canvas composite for the entire operation.
- Color Range connects the strip renderer to its existing job interrupt and maps its progress into the Out of Gamut stage. The existing Color Range area cap still applies before dispatch.
- The general gamut_mask API remains available and delegates to the interruptible implementation with a never-cancel interrupt, preserving its existing callers.

#### Remaining selection-kernel work

- Expand / Contract / Border / Smooth / Feather remain background jobs, so they do not block the immediate UI command path. Their distance-transform, morphology and separable blur kernels still do not accept the job interrupt internally. Cancellation is observed before and after the active kernel; it may therefore wait for that kernel to finish.
- The next engineering target is to thread cancellation through the distance-transform and mask-blur internals without reducing native parallel performance or changing the existing pixel results. Any change must preserve the current exactness / oracle coverage and be checked on both ARM32 and ARM64 before release verification.
- Object Selection, Quick Selection, Select Subject, Focus Area, Magic Wand, Grow / Similar and Select and Mask now have background-job routes in source. This improves responsiveness but is not proof of acceptable peak memory on the Galaxy A02.

#### Verification boundary

- Source was re-read after the edits. No build, cargo check, test suite, APK, GitHub Actions workflow or physical-device session was run.
- The Select and Mask output-worker change and Out of Gamut strip renderer remain uncompiled and unexecuted. Worker result types, command history behavior, cancellation races, output parity, ICC/gamut parity and memory peaks still require the deferred verification pass.
- The editing-tools phase remains open. Next after the selection-kernel work is a systematic tool-by-tool options and engine-behavior audit, followed by menu-command, layer/channel/mask, color/filter, file I/O and recovery coverage. Typography and AI remain deferred.

### Selection kernel cancellation completed in source — 2026-12-18

This pass implements the previously listed cancellation gap for Expand, Contract, Border, Smooth and Feather. It remains source-reviewed only; no build or test was run.

#### Interruptible distance and morphology

- Added interrupt-aware bounded and general Euclidean distance transforms. Cancellation is checked during seed scans, both vertical sweeps, parallel column/band work, row-envelope construction and output evaluation. Existing synchronous distance APIs remain as wrappers over the same arithmetic, and native parallel chunk processing is retained.
- Expand / Contract / Border now use those interruptible distance transforms. Their affected-window scan, seed-mask construction, uniform-mask fast path, output application and Border complement pass check cancellation.
- Border's two distance passes map their progress into separate ranges rather than reporting completion after the first pass.

#### Interruptible Smooth and Feather

- Smooth's nonzero-bounds scan, horizontal running-sum pass, vertical strip pass and output assembly now check cancellation while preserving the same running-sum formulas and native row/strip parallelism.
- Feather's direct and cosine-series horizontal/vertical kernels now check cancellation through row, strip, line and scan loops. The same kernel selection, cosine fit, direct fallback and pixel arithmetic are retained.
- The legacy synchronous wrappers call the same algorithms with a never-cancel interrupt; the public selection APIs now expose interrupt-aware variants for the engine job path.

#### Command preparation and job integration

- The selection-modification engine command now calls the interrupt-aware APIs and maps cancellation into the engine's normal Cancelled result.
- Canvas-edge inspection, padded-mask preparation and padded-output cropping also accept the job interrupt, so cancellation is not deferred solely to the numerical kernels.
- Existing working-area limits remain in place: 4 MP for ARM32 and 32 MP for 64-bit builds. This is a bounded working-mask area, not a measured peak-memory guarantee.

#### Source regression coverage added (not executed)

- Added cancellation tests for the general and bounded distance transforms, morphology, and Smooth / Feather. Some tests request cancellation from the progress callback after an intermediate stage to verify that partial results are discarded.
- Existing oracle and worker-count tests remain in the source. None of the old or new tests were executed under the verification gate.

#### Remaining caveats

- mask_from_surface, modify_window::area, and the allocation of full working/output vectors still contain bounded setup work outside the finer-grained row/loop checks. The current 4 MP / 32 MP limits constrain this work, but target-device peak memory has not been profiled.
- touches_edge, padding and cropping now check cancellation by row/chunk; their output-buffer allocations themselves are not interruptible.
- Native and wasm/cooperative execution, Rust compilation, worker cancellation races, undo/history application, numerical parity against the existing oracle tests, and Galaxy A02 ARM32 performance remain unverified.

#### Verification boundary and next audit

- All changes remain on pixo-dev. No build, cargo check, test, APK, GitHub Actions workflow or physical-device session was run.
- This closes the source implementation task for interruptible selection morphology / blur; it does not close the editing-tools phase.
- The next source pass is the systematic tool-by-tool options and engine-behavior audit: confirm each registered tool's options, command mapping, history/error handling, selection/layer/mask interaction and mobile reach. Then continue through menu commands, file I/O, export and recovery. Typography and AI remain deferred until those editing gaps are resolved.

### Tool options routing and phone interaction audit — 2026-12-18

This pass reviewed the 69-entry tool registry against toolbar flyouts, options-bar routing and specialist option panels. It adds targeted corrections; registration or an options panel is not treated as proof of Photoshop-equivalent behavior.

#### Options routing and concrete corrections

- Traced the options-bar dispatch for the main canvas, paint / eraser, retouch / smart-selection, vector / shape, analysis, Slice, Frame, Artboard, Eyedropper and Type tool families. The specialist routing is present in source; full behavior and option-to-engine semantics remain subject to the engine audit.
- Added a Convert Point options-bar route and usage guidance. The pointer path already supported anchor corner/smooth conversion and independent handle movement; the tool had been present in the toolbar flyout without its own contextual options hint.
- Type anti-aliasing and caret kerning changes now report rejected engine commands through the shared status/error UI rather than silently ignoring the result.
- Move Align / Distribute commands now surface engine errors. Their eight main controls, six-item Align/Distribute panel, ellipsis button and gear use the phone-aware hit-size helper.
- The phone options strip now applies a 44-point minimum interaction height to ordinary controls, not 40 points. This keeps checkbox, dropdown and text-field controls aligned with the larger touch buttons in the same horizontal strip.
- Enlarged the phone hit regions for the Crop Commit action, Type text-colour swatch and commit action, Type paragraph-direction choices, Content-Aware Move's amount-popup arrow, and Line Shape's Arrowhead Options trigger. The artwork / swatch itself remains visually compact where appropriate.
- Transform's reference-point checkbox, relative-position toggle, 3×3 anchor grid and Split controls now allocate finger-sized hit regions on phones while retaining their compact desktop hit areas and familiar visual artwork. The anchor grid maps the larger touch area into its nine positions.
- The brush picker and Shape Stroke editor already used 44-point phone hit regions / interaction rows; those paths were re-read and retained rather than duplicating another sizing scheme.

#### Confirmed unsupported Artboard options

- The Artboard gear still has three disabled entries: Auto-size Canvas, Keep Relative Position During Layer Reordering, and Shrinkwrap Canvas on Save. Only Auto-nest Layers is enabled. These are visible placeholders, not implemented features.
- The Artboard Align panel's Distribute Widths and Distribute Heights entries have no command mapping and remain disabled. The six ordinary edge/center align entries are separately wired to existing commands.
- These omissions are deliberately recorded as parity gaps. No fake command IDs or no-op handlers were added to make the controls appear active.

#### Verification boundary

- Source files were re-read after edits. No build, cargo check, test, APK, GitHub Actions workflow or physical-device session was run.
- Touch sizing changes are source-level only. Visual spacing, accidental overlap, dropdown usability, portrait/landscape behavior, and the Transform 3×3 grid's finger mapping still need a later device session.
- The options-bar route trace does not close the engine-level audit: every registered tool still needs its option-to-command mapping, parameter validation, active-layer/channel/mask targets, history/undo behavior, failure recovery, reset/persistence and low-memory path checked.
- The editing-tools phase remains open. The next source work continues through command-to-engine semantics and known unsupported controls, then layers/masks/channels, filters/colour, file I/O and recovery. Typography and AI remain deferred.

### Retouch command / option semantic correction — 2026-12-18

- The Magic Eraser options bar exposed and sent Sample All Layers, and its engine command schema documented the same parameter, but the worker had unconditionally sampled the visible composite.
- The engine now honors the flag: unchecked samples the active pixel layer; checked samples the visible composite. The edit still applies to the active pixel layer / selected paint target. The existing source regression case now explicitly sets Sample All Layers false for the active-layer path, alongside the composite-sampling case set true.
- The change and test-source update were not compiled or executed. This is a source-level correction only; channel-target interactions, locking, history and ARM32 memory still require the deferred verification pass.

### Mobile preset panels, layer comps and atomic Variables dialog — 2026-12-18

This pass continues phone usability and transactional reliability across non-canvas editing panels. Source edits only; no build, test or device validation was run.

#### Shared preset / Swatches / Pattern browser

- Preset group headers now use phone-aware 44-point rows. Touch rows are click-only so a vertical finger swipe scrolls the list rather than grabbing a folder header; desktop drag-to-reorder remains available.
- To retain group reordering on touch, a long-press context menu now exposes Move Up and Move Down alongside Rename and Delete. Edge entries are disabled appropriately, and the destination is computed from the current displayed order.
- Grid thumbnails use at least a 44-point cell on phones without overwriting the saved thumbnail-size preference. List rows are also 44 points high. The same touch-aware sizing applies to the Pattern Picker trigger and its grid cells.
- Preset browser footer sliders and New / New Group / Delete actions use phone-sized interaction heights. The Swatches panel menu's actions use the same interaction target.

#### Layer Comps

- Layer Comp rows and the Last Document State row use a phone-aware row height. On touch, comp rows use click-only interaction so the scroll gesture is not captured for drag-and-drop; the existing Move Up / Move Down context actions remain available.
- Visibility / Position / Appearance toggles have 44-point touch hit boxes constrained to the row. Previous / Next / Update / New / Delete footer actions and context-menu items use phone-aware sizes.
- Desktop row drag reordering and compact control sizing are retained.

#### Variables dialog: responsive UI and atomic commit

- The Variables dialog no longer imposes its desktop 420-point minimum width while the phone layout is active. Its page navigation, definition rows and data-set rows wrap within the available width; long text / image-path fields use the remaining width instead of a fixed 240-point request.
- Phone interaction height is 44 points for the dialog's normal controls.
- The former confirm flow sent definitions, data sets and optional Apply Data Set as up to three separate engine commands. If the pixel-replacement image failed at the third step, earlier configuration changes could already have been saved.
- Added `image.variables.commit`: it validates and stages definitions and data sets first, then commits the staged variables and optional data-set application through one document transaction. An unreadable pixel replacement rejects the transaction without publishing partial dialog state. Saving without an Apply request retains the previous configuration-only behavior (no visual history step).
- The dialog's confirm handler now sends one engine command. Added source regression cases for one-step undo of a successful Variables + Apply operation and rejection of a bad image path without partial changes. These tests were added but **not run**.

#### Remaining limits and verification

- On touch, preset group drag gestures are intentionally replaced by long-press Move Up / Move Down actions so browser scrolling remains usable. This preserves the operation but is not identical to desktop drag interaction.
- Enlarging pattern and preset cells changes the number of columns on phones; the saved thumbnail preference itself is unchanged. Actual panel density and scroll feel still need a handset review.
- Variables fields wrap in source, but portrait / landscape layout, software keyboard occlusion, long Japanese / Arabic names, and small-screen focus handling remain unverified.
- Source was re-read after the edits. No build, cargo check, tests, APK, GitHub Actions workflow or physical-device session was run.
- The editing-tools phase remains open. Continue the remaining Artboard placeholders only when their behavior is established, then finish command coverage, layer/mask/channel behavior, filters/colour, file I/O and recovery. Typography and AI remain deferred.

### Preset touch navigation and Brush Settings failure-state correction — 2026-12-18

This follow-up closes two small but important gaps found while reviewing the previous mobile-panel batch.

#### Preset group ordering on touch

- Preset group headers are 44-point rows on phones and use click-only touch sensing so the browser can scroll naturally.
- Because that intentionally stops a finger swipe from being captured as a desktop drag-to-reorder gesture, the long-press group menu now offers Move Up / Move Down. The options use the current displayed folder order and disable movement beyond either end.
- The same long-press menu retains Rename Group and Delete Group. Desktop drag-to-reorder remains unchanged.

#### Brush Settings command rejection

- The Brush Settings panel's shared send helper previously stored a rejected tools.setBrush error as ordinary status text and still returned success.
- That false success could advance the gesture coalescing token even though the engine rejected the edit. A subsequent change in the same physical gesture could then be split into a separate history operation.
- The helper now marks the status as an error and returns false when the engine rejects the brush update. A failed edit no longer completes the gesture; successful edits retain their existing coalescing behavior.
- Added a source regression case using an invalid brush size. It checks error styling, unchanged brush state, no journal entry and a false completion result. The test was added but **not run**.

#### Verification boundary

- The preset-browser, Pattern Picker, Layer Comp, Variables dialog and Brush Settings source was re-read after changes.
- No build, cargo check, test suite, APK, GitHub Actions workflow or physical-device session was run.
- The preset reorder menu on touch and the new Brush Settings regression case remain uncompiled / unexecuted. Portrait / landscape list density, long-press behavior, and undo coalescing on real Android hardware remain to be verified after the explicit verification gate.
- The editing-tools phase remains open. The Artboard options documented earlier are still placeholders; no speculative no-op commands were added. Continue the remaining tool-command, layer/mask/channel, color/filter, file I/O and recovery audit before typography or AI.

## 9. Phone interaction and tool-discovery follow-up — 2026-12-19

This pass continues the source-only review. It does not claim runtime or device verification.

### Source changes recorded

- Liquify: phone tool-strip buttons, property controls, preview controls and dialog actions now use 44-point touch sizing; desktop sizing remains unchanged.
- Puppet Warp and Perspective Warp: compact options-bar actions now use phone-sized controls while retaining desktop dimensions.
- Select & Mask: the canvas hit region no longer extends under the Properties sheet; landscape mode places Properties at the side so the preview retains usable height.
- Layers: phone rows retain a minimum 44-point height; footer and contextual actions use larger touch targets.
- Channels: rows use the shared touch-aware row sense so a finger swipe scrolls rather than initiating channel reordering; mouse drag reordering remains available. Visibility hit regions and footer controls are enlarged.
- Brush Settings: the fixed 540-point desktop width is replaced by a screen-relative phone width with a narrow-viewport fallback; section navigation becomes a horizontally scrollable touch strip; settings content scrolls in the available area; the preview/action row wraps on narrow screens; preview and action controls are enlarged. The Brushes control switches to the existing Brushes tab in the same panel.
- Brush Preset picker: compact settings/new-preset/gear actions use touch-sized targets on phone layouts.
- Smart Filter dialog: phone interaction sizing no longer reads and writes the same UI spacing value in one expression.

### Phone All Tools browser — source reviewed

- The browser is explicitly opened from the phone tool strip and can be closed by its close control or Escape.
- It lists the complete Tool::ALL inventory independently of the compact toolbar's hidden/customized list.
- It provides English search with common aliases, section headings, a matching-tool count and a responsive 2–6 column grid.
- Tool cells are 48 points high; the search field and close control use the shared 44-point touch size.
- Source regression tests cover common aliases and grid column sizing. Tests have not been run, in accordance with the project release gate.

### Remaining verification

- The above changes are **Implemented — source reviewed**, not Device verified.
- No build, APK, CI workflow or tests were run. Validate hit-target overlap, scroll-vs-drag behavior, orientation changes, and panel fit on the target Android device only after the user authorizes the final build/test stage.
- Continue the remaining tool-by-tool engine audit: verify actual algorithms, active layer/mask/selection targeting, cancellation, undo/redo and bounded-memory behavior. A responsive UI alone does not make a tool complete.


### Gradient and shape-fill touch follow-up — 2026-12-19

This pass extends the phone usability audit into the gradient editors and makes failed gradient commands visible instead of silently discarding them.

- Gradient Properties now use phone-sized interaction height, 44-point style buttons, larger selected-colour swatches and delete controls. Numeric fields and checkboxes inherit the touch sizing.
- Gradient Properties commands now surface engine rejection in the app's error status. Previously, style, angle, scale, reverse, dither, alignment, reset, stop opacity, midpoint and delete operations discarded command errors.
- The Gradient Editor's options-bar swatch and stop strip gain additional phone hit area while preserving desktop dimensions. The canvas gradient grab radius was already routed through the shared phone canvas-hit helper.
- Shape Gradient preset swatches, stop strip and selected-colour control gain phone-sized targets. The preset list uses available phone width instead of its fixed desktop width.
- The earlier phone pass also enlarged the brush picker action buttons, improved Layers row height and retained mouse-only drag reorder for Channels.

#### Review boundary

- Source was fetched again after these changes. The phone sizing helpers and command-error paths are present in the branch.
- No build, cargo check, test, APK, CI workflow or device validation was run. The responsive Shape Gradient preset list and all stop-handle spacing still require runtime review for narrow portrait screens and landscape.
- These changes improve touch access and error reporting; they do not establish that every gradient operation or every Photoshop command is complete.
- Editing-tools phase remains open. Continue tool-by-tool functional and command coverage, then layer/mask/channel, filters/colour, file I/O and recovery. Typography and AI remain deferred.


### Artboard Tool completeness correction — 2026-12-19

A deeper source pass corrects the earlier audit note that described Artboard behavior as placeholders. The current branch contains real Artboard interaction and engine commands:

- Canvas pointer handling creates a board by dragging on empty canvas, moves an existing board, resizes its handles, selects a board, and adds a board beside the selected one. Alt on the side-add action duplicates it.
- The Add New Artboard placement mode supports click-to-place, while the options bar exposes size presets / dimensions, orientation actions, background, add mode, alignment and gear controls.
- The Artboard hit tolerance and side-add buttons already use the shared phone canvas-hit radius, with desktop precision retained.
- Engine command implementation exists for creating and changing artboards; source regression tests cover pointer operations and undo.

This is **source-reviewed functionality**, not a claim of Photoshop-complete parity. Tests remain unrun under the project release gate, and touch usability, command edge cases and export behavior still need the broader final verification pass.

### Retouch engine algorithms — source review

- Content-Aware Fill / Remove is not a neural AI model. The current engine uses a deterministic classical patch-based completion pipeline: multi-scale image pyramids, EM correspondence updates, PatchMatch nearest-neighbour search, similarity-weighted patch voting and seam blending.
- Long, thin removal masks have a dedicated thickness-aware path. Sparse holes can be processed tile-by-tile with margins; the remove command runs as a cancellable background job and leaves the document unchanged until completion.
- Remove can respect the current selection, sample the composite when requested, and place reconstructed pixels on a separate new layer when the target permits it.
- Spot Healing exposes Content-Aware, Create Texture and Proximity Match modes. The inpaint module also documents proximity matching and Efros/Freeman-style patch quilting for texture synthesis.
- Patch has distinct Normal Source/Destination behavior and a Content-Aware path. The engine validates selection bounds and size, limits work to the targeted surface, and has a preview path; Content-Aware mode reuses the content-aware move/land pipeline with Structure, Color and sample-all-layers controls.

**Classification:** these are real non-neural image-reconstruction algorithms, not a placeholder and not the planned on-device neural AI integration. Keep them available offline; do not advertise them as generative AI. Their source contains regression tests, but none were executed in this pass.

### Object Selection and classic segmentation — source review

- Object Selection hover preview and click reuse the same object region. The lookup is debounced, runs off the UI thread on native targets, and is cached against document pixels, sampled layer and Sample All Layers.
- The engine's Object Selection implementation calls the classical GrabCut segmentation path (grabcut::object_at / grabcut::object_select_with), not a neural object detector. Rectangle selection and point-based object picking are separate command inputs.
- The UI clears stale previews when the pointer leaves, the tool/options change, a button is pressed or document pixels change. The engine has dedicated command tests.
- Select Subject and Focus Area are separate segmentation commands; Refine Edge supports additional brush/lasso/object/subject edits and outputs selection, masks, layers or documents.
- The Object Selection hover path caps preview texture dimensions and avoids blocking the UI thread. Focus Area source comments explicitly account for temporary buffer budgets on older mobile hardware.

**Classification:** existing classical segmentation and matting features, not the planned neural AI model integration. Object-finding quality still needs representative manga/photo QA; do not promise Photoshop-level subject detection. Tests exist in source but were not run.


- Follow-up after re-reading the Shape Gradient strip: its marker artwork was enlarged visually only through the strip height, while hit testing still used desktop-sized horizontal bands. Phone hit testing now measures distance to each actual colour, opacity and midpoint handle centre and selects the nearest one within the 22-point finger radius. This avoids making a broad x-only band where adjacent marker types could steal each other's taps.
- Brush Settings preview width now scales more usefully beside its vertical action stack on narrow phone panels.


### Painting, retouching and eraser engine source review — 2026-12-19

Reviewed `engine/cmd/brush_cmds.rs`, `retouch_cmds.rs` and the Clone, Healing, Patch, Remove, Pattern Stamp and Eraser implementation modules.

- Brush stroke input validates coordinates and brush settings, parses pressure/tilt/timing from stroke points, resolves stored or sampled brush tips, and applies selection masks and transparency-lock behavior through the shared paint pipeline. Live strokes have separate begin/push/commit stages.
- Clone Stamp uses a dedicated source mapping and sampling path, including transformed clone-source slots, sample-layer scope, optional periodic edge wrapping and a read-only preview path.
- Healing Brush and Spot Healing have separate engine paths. The healing path samples source pixels and blends the repaired region; Spot Healing has its own content-aware / texture / proximity modes and respects the selection.
- Patch has distinct Source and Destination modes. The Content-Aware patch path is a background job with progress/cancellation; it has bounded selection area and a reduced-resolution preview path. The normal patch path edits only the selected repair region.
- Remove Tool processes one or more strokes as a cancellable background job, supports closing loops, Sample All Layers and output to a separate layer; the original target can remain unchanged when the new-layer option is used.
- Pattern Stamp has its own pattern placement, scale, angle, alignment and impressionist-dab path. It is not merely a renamed Brush stroke.
- Blur, Sharpen, Smudge, Dodge, Burn, Sponge, Color Replacement, History Brush and Art History Brush are registered as distinct commands with tool-specific parameters. Shared stroke plumbing is not proof that their visual results match Photoshop.
- Magic Eraser samples the selected layer or visible composite, uses the wand-region algorithm with tolerance/contiguous/anti-alias controls, respects selection and pixel locks, and records no history step when clicking outside the canvas. Background Eraser has a separate live preview and commit path, preserves selection behavior and handles opaque backgrounds with temporary alpha.
- The source includes limits and validation for large strokes / retouch coverage, selection-aware writes, damage regions and undoable command commits. Device memory behavior on the weak ARM32 profile still needs measurement.

| Area | Current audit state | Remaining verification |
|---|---|---|
| Brush / Pencil / Mixer Brush | Existing — source reviewed | Verify brush tip fidelity, dynamics, mixer reservoir persistence, masks/channels, stylus pressure and memory on ARM32. |
| Clone Stamp / Pattern Stamp | Existing — source reviewed | Verify source overlay, transformed slots, periodic preview, aligned/un-aligned strokes and touch setup. |
| Healing / Spot Healing / Patch / Remove | Existing — source reviewed | Compare pixel output, preview/commit parity, background-job cancellation, new-layer targeting and undo on large manga pages. |
| Blur / Sharpen / Smudge / Dodge / Burn / Sponge / Color Replacement | Existing — source reviewed | Inspect each algorithm's color-depth, blend, selection and edge behavior; source registration alone is not completion. |
| History / Art History Brush | Existing — source reviewed | Verify source selection across snapshots/states and large-canvas size mismatch handling on device. |
| Eraser / Background Eraser / Magic Eraser | Existing — source reviewed | Verify alpha, mask/channel targets, opaque backgrounds, live preview and locked-layer behavior on device. |

No builds or tests were run. No visual parity or device-completion claim is made.


### Selection engine and marquee source review — 2026-12-19

Reviewed `engine/cmd/selection_cmds.rs`, `select_extra_cmds.rs`, `smartselect_cmds.rs`, `ui-egui/marquee_tests.rs` and `single_line_marquee_move_tests.rs`.

- Magic Wand has a dedicated engine path with tolerance, contiguous/global sampling, anti-aliasing, Sample All Layers and Replace/Add/Subtract/Intersect modes. Its sampling path is aware of the visible alpha, Quick Mask and layer-mask target where applicable.
- Color Range builds a weighted selection mask from sampled pixels, supports the engine's range/fuzziness parameters and processes large regions in interruptible chunks.
- Select › Modify commands have distinct Expand, Contract, Border, Smooth and Feather operations. The engine bounds the working mask region and includes cancellation/progress handling for larger operations.
- Grow and Similar share a dedicated color-neighborhood workflow but differ in contiguous versus global reach.
- Lasso/polygon selection has a dedicated polygon mask builder with selection mode, anti-aliasing and feather support.
- Transform Selection has its own command path for affine scale/rotate/skew/move, quadrilateral perspective and warp parameters; it is separate from transforming layer pixels.
- Quick Selection, Object Selection and Select Subject are registered through the local smart-selection command family. Quick Selection uses local edge/region expansion; Object Selection uses a cached local object-region finder; the Select and Mask command path can combine Quick Selection, brush, lasso, object and subject edits before refinement.
- Existing marquee regression coverage includes one-pixel row/column selections, fixed-size drags, modifier combinations, moving selection outlines, floating pixels, snapping, rotated views and cursor feedback. These are source tests only; none were run in this pass.

| Area | Current audit state | Remaining verification |
|---|---|---|
| Rectangular / Elliptical / Single Row / Single Column Marquee | Implemented — source reviewed | Verify phone gesture modifiers, one-pixel precision and stylus behavior on device. |
| Magic Wand / Color Range / Grow / Similar / Select › Modify | Implemented — source reviewed | Verify channel/mask target combinations, 8/16/32-bit behavior and large-image memory/performance. |
| Polygonal / Freehand Lasso | Implemented — source reviewed | Verify touch point placement, close/cancel affordances and long-path performance. |
| Quick Selection / Object Selection / Select Subject | Existing — source reviewed | Verify touch-first brush sizing, cache behavior, sample scope and actual Galaxy A02 performance; no AI model-backed behavior is claimed. |
| Transform Selection | Existing — source reviewed | Verify undo/redo, mask/channel targets and all warp modes independently of layer Free Transform. |

No tests, builds, APKs or workflows were run. The source review does not establish physical-device parity.


### Phone canvas-handle follow-up — 2026-12-19

- Crop Tool edge/corner hit reach now follows the shared phone canvas-handle radius (22 pt, a 44 pt diameter) and still converts from screen points to document coordinates using the current zoom. Desktop retains its 8 pt reach.
- Free Transform uses the same shared phone radius for its canvas handles; the options-bar Commit/Cancel/Reset/Warp controls use 44 pt phone hit targets while retaining compact desktop sizing.
- Added source regression tests for Crop Tool and Free Transform phone-vs-desktop handle tolerance. The tests have **not** been run, in keeping with the project release gate.
- Preset workflows also had undersized phone controls: the Custom Shape picker and swatches now scale to finger-sized cells, Tool Presets rows/footer actions use phone hit targets, and Clone Source slot/transform controls use touch-sized actions. The Custom Shape popup height is constrained to the available screen height.
- Crop dimension text fields now grow vertically to the phone hit-target size, the width/height swap control is touch-sized, and the contextual Crop task bar enlarges its controls (including Straighten, Cancel and Done) on phones.
- Artboard and measurement-tool options bars now apply the same 44-point minimum interaction height to their dropdowns, numeric fields and buttons. Floating measurement/analysis panels also inherit touch-sized controls while retaining their existing horizontal-scroll fallback on narrow screens.
- Shape, Pen, Curvature Pen, Freeform Pen, anchor-editing and Path Selection options now inherit the 44-point phone interaction height, covering their numeric fields, dropdowns and checkboxes as well as the already touch-sized stroke editor. Eyedropper sample-size/source dropdowns and the sampling-ring checkbox now use the same minimum height.
- Gradient Editor now fits the available phone width and applies touch-sized controls throughout its stop/property editor and footer actions.
- The advanced transform surfaces were also checked: distortion/Perspective Crop handles use the shared 22-point phone radius, Puppet Warp options use 44-point controls, Perspective Crop commit/cancel buttons are touch-sized, and Liquify's property/brush panels use 44-point interaction heights.
- Status: **Implemented — source reviewed; device verification pending.** Physical finger reach, popup placement, horizontal clipping, overlap with nearby controls, and stylus behavior remain unverified on the Galaxy A02.


- The final touch sweep of this batch also caught two missed Shape Gradient preset/style controls and Crop Straighten's ruler button; these now use the same phone-sized target policy. The selected colour, opacity and midpoint stop hit zones are measured to their marker centres rather than relying on the desktop-only narrow bands.


- Final source re-read after the touch sweep confirms Shape Gradient now sizes both Recent and saved preset swatches, style selectors, and its selected colour field for phone use; Crop Straighten's ruler control is also finger-sized. No test or build was run.


### Layer-mask and Channels engine source review — 2026-12-20

This pass follows the phone hit-target sweep and continues the Phase 1 tool/command audit. It is source inspection only; it does not claim compilation, test execution or device verification.

#### Confirmed source behavior

- Channel target routing is explicit rather than inferred from a broad command prefix. The engine distinguishes layer pixels, pixel masks, smart-filter masks, Quick Mask and saved alpha/spot channels; commands that should follow the Channels panel are maintained in an allow-list.
- Target injection covers the active alpha channel, Quick Mask, layer mask, filter mask and multi-selected native colour channels. Filter-mask routing excludes commands that operate on the smart object itself or create a new layer/filter.
- Painting, retouching, fill, filters, adjustments, copy/cut/paste and the supported rotate/flip operations have explicit channel/mask routing entries. The engine checks that a target mask exists before commands that edit it.
- Layer-mask view supports grayscale and red-overlay modes for both layer masks and smart-filter masks. It is view state rather than a document-history edit; it is cleared when its layer or mask is no longer active/valid. Pixel commands while the mask is shown are routed to that mask.
- Layer-mask density and feather are non-destructive properties: the command validates ranges and stale-document identity, preserves mask pixels, and records a history edit only when the values change.
- Save Selection creates or updates alpha channels with Replace/Add/Subtract/Intersect. Load Selection resolves named/indexed channels and supported pixel/mask sources, supports inversion and selection-combine modes, and records an undoable selection change.
- Quick Mask has explicit enter/exit history operations and preserves the distinction between an untouched empty start and a fully selected mask.

#### Existing source regression coverage

- Channel tests cover save/load selection combinations, inversion, alpha and spot-channel management, channel visibility/target remapping, Quick Mask round trips, RGB/CMYK tone semantics, Apply Image/Calculations, pixel-vs-mask targeting, clear operations and undo.
- Layer-mask view tests cover display modes, view-only history behavior, mask-pixel preservation, painting into the shown mask, invalidated views, vector-mask selection loading and overlay toggling.
- Layer-mask property tests cover pixel preservation, rendered-edge updates, undo/redo at 8/16/32-bit sample depths, slider gesture coalescing, malformed parameters, missing masks and stale documents.
- The Layers list query has dedicated tests for tree order/IDs/names/kinds/nesting and for being read-only; this does not validate the full set of layer mutations.

#### Audit classification and remaining work

| Area | Current audit state | Remaining verification |
|---|---|---|
| Channels target/view and saved selections | Implemented — source reviewed | Run regression tests; verify touch targeting, channel-row visibility and mask/channel painting on Android; verify large-document memory and all supported colour modes. |
| Layer-mask view and display options | Implemented — source reviewed | Run tests; verify thumbnail gestures, overlay controls, filter-mask routing and view invalidation on device. |
| Layer-mask density/feather | Implemented — source reviewed | Run 8/16/32-bit and undo/redo tests; compare rendered feathering with Apply Mask and export output. |
| Layers tree query | Implemented — source reviewed | Audit layer mutation commands separately: multi-select, reorder, groups, clipping, links, locks, effects, smart objects and undo. |
| Vector masks and smart-filter masks | Existing — source reviewed | Trace each paint/fill/filter/transform command against the intended mask target and test unsupported operations' feedback. |

No builds, tests, APKs or workflows were run. This follows the release gate: verification remains deferred until the feature audit is complete. The next source-review pass is the full Layers command family, especially multi-layer targeting, group/clip semantics, reorder/duplicate/merge behavior and undo/redo.


### Layers command family — structural and multi-layer source review — 2026-12-20

This pass follows the channel/mask review. It inspects the multi-layer selection, structure, movement, alignment, merge and cross-document copy paths. Source review only; no test/build execution or Android verification is claimed.

#### Confirmed source behavior

- Layer selection is document UI state, not a pixel/document history edit. Commands that change structure or pixels use a single document history step; selection is restored/pruned around structural changes.
- Multi-layer targeting resolves an explicit layer first, otherwise the current multi-selection, otherwise the active layer. Commands that create masks filter multi-selection to eligible non-background layers without an existing mask.
- Grouping keeps selected top-level layers in document order, creates a collapsed group at the top-most selected position, refuses to nest artboards, and checks the maximum group depth before publishing the edit.
- Link Layers allocates a distinct link-group ID, supports explicit idempotent link/unlink state, removes singleton groups, and has overflow-safe ID allocation. Linked layers are included in move operations.
- Layer movement accounts for position locks, pixel/vector content and linked masks. An unlinked layer mask can be moved alone when it is the target; linked masks move with their layer.
- Arrange/reverse, duplicate, group, merge, lock, rename, link/unlink, align and distribute are registered through the multi-layer command family. The implementation has explicit handling for background layers, nested groups and artboards.
- Cross-document copy preserves layer content, masks, styles and blending, places copies above the destination's active layer in one destination history step, activates the destination document, and converts content to the destination colour mode/profile and bit depth. Duplicate-to-new-document has a separate path.

#### Existing source regression coverage

- Multi-layer tests cover selection state, grouping order and depth limits, linked-layer movement and undo, unlinked-mask movement, locks, duplicate naming, reverse, align/distribute, merge/merge-group behavior, backgrounds, clipping, group effects, tile damage and bounded undo/redo damage.
- Cross-document copy tests cover destination ordering, colour mode/bit-depth conversion, placement, backgrounds, patterns, linked groups, smart objects, type layers/styles, duplicate-to-new-document and failure atomicity.
- Layer navigation tests cover visible panel row order, collapsed groups, range-add selection, boundaries and the rule that selecting layers does not dirty the document.
- These are test definitions found in source; none were run in this pass.

#### Audit classification and remaining work

| Area | Current audit state | Remaining verification |
|---|---|---|
| Multi-layer selection and navigation | Implemented — source reviewed | Verify touch multi-select/range gestures, collapsed-group behavior and selection restoration on device. |
| Group, link, lock, rename and reverse | Implemented — source reviewed | Run regression tests; verify group depth, background preservation, link IDs and undo/redo under real documents. |
| Layer move, arrange, align and distribute | Implemented — source reviewed | Verify drag/drop targets, touch hit regions, off-canvas layers, linked masks, artboards and large-canvas damage. |
| Merge, merge down and merge group | Implemented — source reviewed | Compare output with reference documents for effects, masks, clipping, hidden layers and pixels outside canvas bounds. |
| Duplicate / copy to another document | Implemented — source reviewed | Run colour-profile/depth conversion tests; verify type styles, smart-object assets, linked groups and destination activation on Android. |

The layer engine has broad source and regression-test coverage, but this is not proof of complete Photoshop parity or working Android interactions. The next source-review target is layer effects/blending, smart-object and linked/embedded asset workflows, followed by filters/adjustments and file open/save/export. Typography and neural AI remain behind the editing-tools release gate.


### Current Photoshop toolbar gap check — 2026-12-20

This pass compared PIXO's declared `Tool::ALL` / `TOOL_SECTIONS` inventory with Adobe's current Photoshop desktop help material. The two confirmed gaps below have since received source implementations; neither should be treated as device-verified.

#### Confirmed toolbar gaps — current implementation status

1. **Selection Brush Tool** — now has a distinct `Tool` entry, toolbar flyout, persisted size/hardness/opacity options, dedicated touch/stylus gesture path, engine `select.brush` mask coverage and selection-combine modes, plus source regression tests. Remaining: preview fidelity to the soft mask, cursor-size feedback, full UI/engine integration coverage, narrow-screen review, test execution and device verification. It remains distinct from Quick Selection and Quick Mask.
2. **Adjustment Brush Tool** — has a distinct `Tool` entry and toolbar slot, persisted options, adjustment-type picker, dedicated pointer gesture, violet preview and engine `adjustment.brush` command. It creates a hidden-mask adjustment layer, paints white/black coverage into the mask, reuses the active layer of the same type, and preserves Properties edits between strokes. The options bar now has an **Edit Adjustment…** action that opens Properties. The preview now uses the same pressure-aware dab renderer and size/hardness/opacity parameters as the committed mask rather than a hard capsule; a regression test covers soft-edge and opacity behavior (authored, not run). Remaining: make first-layer creation plus first stroke one undo step, add richer mask operation/refinement semantics, improve preview fidelity further where brush dynamics differ, complete UI/engine integration coverage, run tests and verify on device.

These are confirmed parity requirements against Adobe's documented desktop tools, not claims that PIXO should clone cloud-only AI services. Source presence is not proof of working behavior: both tools remain behind the no-build/no-test/device-verification gate until the remaining items above are completed.

#### Menu and options-bar source findings

- The menu catalog declares ten top-level menus: File, Edit, Image, Layer, Type, Select, Filter, View, Window and Help. The menu parity calculator counts unique non-separator command IDs and tests a minimum live-command floor of 663; the floor is a regression guard, not a current exact live count.
- A catalogue entry is marked live only when it resolves through the engine command registry or one of the documented UI/panel handlers. A live entry can still be disabled by document/layer/selection state. The actual current live/missing totals must be generated by `cargo xtask parity`; they were not executed in this source-only pass.
- The phone options bar has a horizontal scroll strip and sets a 44-point minimum interaction height for phone controls. Tool-specific controls are dispatched through dedicated eraser, retouch, vector, analysis, slice, frame and artboard handlers, with explicit branches for Brush/Pencil/Eraser/Mixer, selection families, Crop, Perspective Crop, Type, Move, Eyedropper, Zoom, Rotate View and Hand. Remaining brush-like options are delegated to retouch UI. This is a broad implementation, but every individual tool/options combination still needs a matrix test.
- The top menu bar renders all ten titles in a single `egui::MenuBar`; each popup has a 220-point minimum width. The source confirms RTL-aware ordering and press/drag menu invocation, but does not prove all ten titles fit on narrow phones. Treat narrow-screen reachability and touch submenu navigation as an unresolved Android verification item.

#### Required implementation priority

1. Add Selection Brush Tool as a real selection workflow, not an alias to Quick Selection.
2. Add Adjustment Brush Tool as a non-destructive adjustment-layer workflow, not an alias to Brush.
3. Audit every menu catalogue ID by generated parity report and resolve missing commands or label them as deliberately unsupported with a clear reason.
4. Build a tool/options matrix proving each toolbar tool has the right options, gesture handler, command, history behavior and mobile entry point.
5. Verify menu title reachability and nested-menu scrolling on narrow Android screens.

#### Verification boundary

Source reviewed: `Tool::ALL`, `TOOL_SECTIONS`, `options_bar.rs`, `menus/items.rs`, `menus/state.rs`, `menus/invoke.rs`, `menus/bar.rs`, and the parity calculator. Adobe documentation was consulted for the two missing tools. No tests, parity command, build, CI, APK or physical-device interaction was run in this pass.


### Follow-up source correction — All Tools search semantics

- Removed the `selection brush` alias from Quick Selection in the phone All Tools search. Photoshop's Selection Brush is a distinct tool and must not appear to be supported merely because searching its name returns Quick Selection.
- Added a source regression assertion that the Quick Selection tool does not match the distinct phrase `selection brush`.
- This earlier status is superseded by the implementation recorded in Section 8: Selection Brush is now implemented in source with a dedicated engine command, persisted options and a non-paint gesture path. It remains unverified; do not infer runtime or device completion.
- This earlier Adjustment Brush status is superseded by the implementation recorded in Section 8: Adjustment Brush now has a dedicated source command, toolbar entry, persisted brush options, mask painting and a Properties-panel handoff. It remains incomplete in history atomicity and richer mask refinement, and is not test-run or device-verified.
- No test was executed; the regression assertion was added to source only.


### Dedicated-tool integration trace — Selection Brush and Adjustment Brush — 2026-12-20

This pass traced the actual UI input path rather than only the toolbar inventory. It establishes the integration points that must be changed before either missing tool can be considered implemented.

#### Selection Brush integration points

- The authoritative tool identity is `state/tool.rs::Tool`; `Tool::ALL`, `label`, `key`, `glyph`, type/brush-family predicates and `from_name` all participate in discovery, persistence and shortcuts. A new enum variant alone is insufficient.
- The visible toolbar is separately enumerated in `panels/toolbar.rs::TOOL_SECTIONS`. The existing selection slot currently contains Object Selection, Quick Selection and Magic Wand; Selection Brush needs its own explicit flyout placement and distinct identity.
- Pointer input enters through `canvas/tool_input.rs::tool_event`, after preflight filters, snapping and modifier handling. The existing Magic Wand is click-driven and calls `select.magicWand`; Quick Selection/Object Selection do not have an equivalent dedicated brush handler in the inspected portion of this dispatch. A Selection Brush cannot be implemented by routing to Magic Wand or by reusing the Quick Selection label.
- Existing selection combine state is shared through `gesture::selection_mode`; selection rendering and completion are handled in the canvas selection pipeline. A new brush workflow must accumulate a mask over a drag, respect new/add/subtract/intersect modes, and render its own overlay without accidentally starting a normal paint stroke.
- The options bar currently dispatches selection-family controls, but no Selection Brush-specific brush opacity/hardness controls are present. These need to be added as actual persisted tool options and connected to the brush-to-mask operation.

#### Adjustment Brush integration points

- Adjustment layers and adjustment commands already exist in the engine, but a dedicated brush-to-adjustment workflow is not present in the reviewed `Tool` enum, toolbar sections or canvas pointer dispatch.
- The Adjustment Brush must not be added to `is_brushlike` until its stroke target semantics are explicit: ordinary brush strokes mutate pixels/masks/channels, whereas this tool must accumulate a local mask and create or update a non-destructive adjustment layer.
- The end-to-end path needs a defined adjustment-layer creation/update command, a mask stroke accumulator, brush settings and add/subtract behavior, then a Properties editor that can reopen and modify the chosen adjustment. The operation must be one coherent undo step (or a clearly specified stroke/layer history model), and save/reopen must preserve the mask and adjustment parameters.
- The existing options bar's generic adjustment controls are not evidence of a dedicated Adjustment Brush. The brush needs a type picker and brush-specific controls; the Properties panel must edit the resulting adjustment rather than flattening it into pixels.

#### Implementation gate and decision

The safest next code change is not to insert two enum variants and leave the input path incomplete. The current event state machine, persisted tool options, selection overlay, adjustment-layer command API and history boundaries must be implemented together. Until those interfaces are traced and wired, both tools remain **Missing**. This pass is source analysis only; it does not claim implementation, test execution or device verification.


### Persisted options and Properties reuse audit — 2026-12-20

The next pass inspected `state/tool_options.rs`, `canvas/selection.rs` and `panels/properties.rs` to identify reusable foundations and missing state.

- `ToolOptions` is a serialized per-tool preference struct with `#[serde(default)]`. It already stores Quick Selection's `enhance_edge`, Magic Wand tolerance/contiguous/anti-alias/sample-all settings, marquee feather and selection modes elsewhere in UI state. Neither Selection Brush's opacity/hardness/overlay settings nor Adjustment Brush's adjustment kind and mask-paint behavior are represented as dedicated options.
- New persisted fields must have safe defaults so existing user preference files continue to deserialize. Their values must remain per-tool; reusing generic brush fields without a clear ownership rule risks changing ordinary Brush behavior when users switch tools.
- `canvas/selection.rs` currently handles selection cursor semantics, moving the marching-ants outline and floating selected pixels. It is not a brush-to-selection rasterizer and does not expose a painted selection overlay workflow. Selection Brush therefore needs a dedicated mask accumulation path and rendering layer, not just a new cursor case.
- `panels/properties.rs` already has a Properties surface and dispatches adjustment-layer editing through `adjustment_controls` → `adjust_editors::layer_editor`. It also supports visibility, clipping and reset through engine commands. This is a reusable foundation for Adjustment Brush results, but it does not create a layer from a brush gesture or accumulate a mask.
- The current Properties implementation identifies the active layer and renders controls for an existing adjustment. The new tool must create/select the resulting adjustment layer and leave its parameters editable through this existing path; a separate duplicate adjustment editor should not be introduced without a demonstrated need.

#### Reuse boundary

| Foundation | Reuse | Still missing |
|---|---|---|
| Per-tool serialized `ToolOptions` | Yes; add serde-defaulted, tool-owned fields | Brush hardness/opacity and adjustment type/options |
| Selection cursor and floating-piece handling | Only for existing selection movement | Painted selection mask, overlay, edge accumulation |
| Adjustment Properties editor | Yes; reuse for resulting adjustment layer | Brush-driven creation/update and local mask |
| Existing adjustment engine commands | Reuse only after validating exact mask semantics | Atomic brush stroke + adjustment-layer history behavior |

This source review narrows the implementation surface but does not change the status: Selection Brush and Adjustment Brush remain **Missing** until the gesture, engine operation, state, rendering, persistence and history paths are connected. No tests, builds or APKs were run.


### Engine capability boundary — selection masks, brush strokes and adjustment layers — 2026-12-20

Inspected `selection_cmds.rs`, `brush_cmds.rs`, `adjust_cmds.rs`, tool state and Properties UI.

- Selection commands store selections as grayscale coverage surfaces and combine Replace/Add/Subtract/Intersect. This is a suitable mathematical foundation for a painted selection.
- Brush commands already parse deterministic pointer points, pressure, tilt, rotation and time, and render normal paint strokes. Their existing target resolution mutates pixels/masks/channels, so they cannot safely be reused unchanged for selection painting.
- The reviewed selection command module does not expose a brush-stroke operation that combines dab coverage into `doc.selection`.
- The reviewed adjustment command module provides adjustment parameter parsing and destructive adjustments, but does not establish a brush-driven operation that creates a non-destructive adjustment layer with a locally accumulated mask.
- The existing Properties adjustment editor can be reused after a valid adjustment layer exists.

#### Grounded implementation sequence

1. Expose brush dab coverage generation without committing paint pixels.
2. Add an undoable selection-stroke engine operation using grayscale coverage and selection combine modes.
3. Add UI stroke capture, temporary overlay, commit-on-release and cancel behavior.
4. Add a separate adjustment-brush operation that creates/targets an adjustment layer, accumulates its mask and records coherent history.
5. Reuse the existing Properties editor.
6. Only then expose each tool in the toolbar, All Tools, options bar and persisted tool state.

Both dedicated tools remain **Missing**. This source review does not claim implementation or test/build/device verification.


## 8. Current source implementation updates — 2026-12-20

The toolbar inventory is now 71 tools, not the original 69. Two additions have distinct engine commands and dedicated canvas input paths:

### Selection Brush — implemented in source, not verified
- `Tool::SelectionBrush` is present in `Tool::ALL` and the Selection flyout.
- Per-tool size, hardness and opacity are persisted and exposed in the options bar.
- `select.brush` produces a pressure-aware grayscale selection mask and supports replace/add/subtract/intersect combination.
- Input is routed through a non-paint gesture path; the brush does not paint document pixels.
- Regression tests are authored for coverage, combination modes, undo and invalid input; they have not been run.
- Remaining: preview fidelity, cursor-size feedback, full UI/engine integration coverage, narrow-screen review and device verification.

### Adjustment Brush — implemented in source, not verified
- `Tool::AdjustmentBrush` is present in `Tool::ALL` and has its own toolbar slot, persisted settings and pointer gesture path.
- `adjustment.brush` creates or reuses an adjustment layer and paints white/black into its mask for add/erase.
- The options bar provides adjustment-kind, size, hardness, opacity and erase controls; **Edit Adjustment…** opens Properties for the active adjustment layer.
- The preview uses the pressure-aware dab renderer with the same brush size, hardness and opacity parameters as the committed mask stroke.
- Engine and UI regression tests are authored but have not been run.
- Remaining: first-layer creation plus first stroke are two undo steps; richer mask modes/refinement, complete integration coverage, narrow-screen review and device verification.

**Verification boundary:** these are source-level implementation notes only. No tests, builds, CI, APK generation or real-device checks were performed. Do not describe either tool as complete or device verified.
