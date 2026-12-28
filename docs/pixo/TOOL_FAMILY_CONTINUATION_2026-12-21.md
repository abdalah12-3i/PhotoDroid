# PIXO audit continuation — transform, paths, shapes, and type

Date: 2026-12-21  
Branch: `pixo-dev`  
Base inspected: `923521507dc74b8c3aa465a940445fcbb3f6cf46`  
Scope: source inspection and test-inventory review only. No tests, CI, build, APK, or device interaction was run.

## Files inspected

- `crates/ui-egui/src/tools/transform_tool.rs`
- `crates/ui-egui/src/tools/transform_tool/pointer.rs`
- `crates/ui-egui/src/tools/transform_tool/commit.rs`
- `crates/ui-egui/src/tools/transform_tool/tests.rs`
- `crates/ui-egui/src/tools/type_tool.rs`
- `crates/ui-egui/src/tools/type_tool/commit_tests.rs`
- `crates/ui-egui/src/tools/type_tool/font_commit_tests.rs`
- `crates/ui-egui/src/tools/path_components/tests.rs`
- `crates/ui-egui/src/tools/shape_options.rs`
- `crates/ui-egui/src/tools/shape_bounds_box.rs`

## Findings

### Free Transform and Warp

- The UI has distinct begin, pointer, drag-mode, preview, commit, options-bar, and warp modules. The top-level contract documents scale, rotate, skew, distort, perspective, pivot handling, keyboard nudges, commit/cancel, and session-local undo/redo.
- Pointer hit-testing uses screen-sized tolerances converted through zoom; degenerate edges are excluded from edge projection, while corner handles remain separately testable.
- The commit path distinguishes frame transforms, content-aware transforms, selection transforms, path transforms, raster/layer transforms, and Warp. It preserves the session when a commit fails and tracks asynchronous jobs for operations that are still applying.
- The transform test module contains broad source coverage for handle priority, rotation zones, reference-point behavior, scale/skew/distort/perspective, Warp grid splitting, selection transforms, placing, background commits, document switching, cancel/undo interactions, and hostile typed dimensions.
- These tests are present in source; none were executed in this pass.

### Paths and vector components

- The path component test suite exercises boolean path operations, plus/minus operation shortcuts, selection and movement of multiple components, stale selections, hidden component selection, live-shape preservation, continuing open paths, and vector-mask continuation.
- The inspected tests show explicit history-step assertions for path operations and movement.
- This is test/source evidence only; it does not prove touch hit-target behavior or successful runtime rendering on Android.

### Shape tools

- Shape options share the engine commands used by the Properties panel. The inspected options code distinguishes Path mode from Shape mode, handles fill/stroke separately, and applies changes to a selected shape layer when one is a valid target.
- The shape bounds overlay only appears for supported shape/path tools when the relevant view overlays are enabled and the selection consists of shape layers. It uses screen-scaled handle/edge hit regions and rejects invalid/degenerate bounds.
- This pass did not yet trace every shape option widget through command dispatch and document mutation, nor verify custom-shape, line-arrowhead, polygon/star, gradient, and stroke-editor behavior end-to-end.

### Type tool and font editing

- The Type tool is structured into editing, defaults, font, IME, layout, options-bar, overlay, and panel modules. Its documented edit path uses engine `type.*` commands and coalescing keys so a typing session becomes a coherent history operation.
- Existing tests cover committing when switching layers/documents, avoiding edits to a different document, empty-layer cleanup, type-mask sessions, selected-range font acceptance, caret typing styles, pending font queries, IME composition, variable-font axes, paste, undo, and navigation.
- The font commit test file contains substantial UI-harness coverage, but it was not executed here.
- Remaining checks: Arabic shaping and mixed RTL/LTR caret movement under actual fonts; vertical type and both type-mask modes; paragraph-box resize and overflow; font fallback and missing-font behavior; touch selection handles; paste/IME behavior on Android keyboards; save/reopen and PSD/PSB round trips.

## Gaps and next audit actions

1. Trace every toolbar tool's actual pointer/touch event path to its command and resulting document mutation; do not infer completeness from `Tool::ALL` or options state.
2. Complete the shape-options audit widget by widget, especially fill/stroke editor, gradients, custom shapes, line endings, and live-shape parameter updates.
3. Complete the Type tool interaction audit for Arabic/RTL, vertical text, paragraph text, masks, IME, font fallback, and serialization.
4. Inspect transform/path/shape behavior under phone layout and narrow viewport, including target sizes, flyout access, pinch/zoom interaction, and accidental gesture conflicts.
5. Continue the remaining tool families and reconcile every top-level menu and submenu against its real invocation route.
6. Only after source coverage is complete, run focused tests, then the full suite/CI, build APKs, and perform device verification. Build and device verification remain deferred.

## Evidence labels

- **Source inspected** means the implementation path was read.
- **Test exists** means a test definition is present.
- **Test run** means it was actually executed and its result recorded.
- **Device verified** means the behavior was exercised on a real target device.

No item in this continuation should be marked test-run or device-verified.


## File paths, save identity, and export continuation — 2026-12-21

### Files inspected

- crates/engine/src/cmd/file_cmds/paths.rs
- crates/engine/src/cmd/file_cmds/save.rs
- crates/engine/src/cmd/file_cmds/export.rs
- crates/ui-egui/src/dialogs/export_dialog.rs
- crates/ui-egui/src/dialogs/export_dialog/tests.rs
- crates/ui-egui/src/save_identity_tests.rs

### Path and filesystem behavior found

- Native reads use bounded format readers; limited reads preserve underlying I/O errors so callers can distinguish size/memory limits from ordinary read failures.
- Writes use atomic temp-file, fsync, and rename behavior to avoid destroying an existing file after a failed save.
- Folder enumeration propagates directory-entry and metadata errors rather than silently treating incomplete listings as complete; removed/broken entries are skipped.
- Batch openable extensions are explicit and include only selected document/vector formats and raw formats actually decoded by this build.
- Save identity distinguishes layered formats from flat formats. PSD, PSB, PhotoCraft, and lossless OpenRaster are in-place candidates; flat formats are copies, and OpenRaster is only considered lossless when its loss report is empty.
- Destination collision handling resolves existing symlinks and parent components, checks hard links on supported platforms, and probes case sensitivity on macOS/Windows.
- Filename sanitization replaces unsafe characters and protects Windows device names.

### Save and export behavior found

- Save options validate format-specific parameters before encoding, including JPEG, TIFF, TGA/DPX, DDS, PSD compatibility, and PhotoCraft composite settings.
- Layers-to-Files validates format and boolean options, sanitizes filename components, preserves top-to-bottom numbering, reports hidden/adjustment layers as skipped, and treats encode/write failures as errors.
- Export As includes remembered settings, validation before remembering, format-specific options, sizing/resampling, previews and estimates, profile-aware export, and quick-export handling.
- Save identity tests cover successful Save/Save As adoption, failed encode/write preserving prior identity and dirty state, Save Copy/export not changing editable identity, flat Save As, background save snapshots, and file-handling preferences.
- Export dialog tests cover malformed settings, replayed exports, scaling/rounding, exact pixels, JPEG sampling/edges, WebP/TGA options, profile tagging, previews, estimates, and preset restoration. Tests are defined but were not run.

### Remaining risks / checks

- No real filesystem failure injection was run, and atomic replacement semantics were not verified on Android SAF or Windows providers.
- Android SAF and desktop picker request/reply parity remain platform checks; engine path correctness does not prove that every UI picker can return selected URI/bytes to its requesting command.
- Large-document save/export responsiveness remains deferred. Preview/estimate workers exist, but every actual save/export route still needs workload tracing and device measurement.
- Continue checking overwrite prompts, same-file aliases, case-insensitive collisions, symlink races, permission errors, disk-full behavior, cancellation, and relaunch/reopen behavior.
- No code defect was confirmed in this limited source pass, so no speculative code change was made. This is not a declaration that save/export is complete.

### Updated next actions

1. Complete shape and type option-to-command tracing.
2. Audit remaining non-File tool families and every File export/save submenu invocation path.
3. Trace synchronous heavy work and move confirmed UI-blocking operations into bounded background jobs where safe.
4. Run focused tests and then full CI only after source audit coverage is complete.
5. Build APKs and perform phone/device verification last; none of these stages has been run.


## Crop, selection, magnetic lasso, and retouching audit — 2026-12-21

### Files inspected

- crates/ui-egui/src/tools/crop_ui.rs
- crates/ui-egui/src/tools/crop_mode.rs
- crates/ui-egui/src/tools/crop_mode/tests.rs
- crates/ui-egui/src/tools/perspective_crop_ui.rs
- crates/ui-egui/src/tools/lasso_ui.rs
- crates/ui-egui/src/tools/lasso_ui/tests.rs
- crates/ui-egui/src/tools/magnetic_lasso_ui.rs
- crates/ui-egui/src/tools/magnetic_lasso_ui/tests.rs
- crates/ui-egui/src/tools/retouch_ui.rs
- crates/ui-egui/src/tools/retouch_ui/tests.rs

### Crop and Perspective Crop

- Crop supports default and Classic modes, frame drawing/movement/resize/rotation, ratio constraints, straighten, keyboard nudges, frame history, and document-scoped pending state.
- Default mode maps gestures into view/image movement while keeping the crop frame upright; Classic mode moves/rotates the frame. Crop hit-testing and geometry reject non-finite/degenerate input in the inspected paths.
- Perspective Crop supports a four-corner quadrilateral, convexity validation, edge/corner editing, grid overlay, W/H sizing, commit/cancel, and document-switch cleanup.
- Existing crop-mode tests exercise camera/frame synchronization, snapping, undo/redo, keyboard behavior, mode switching, straighten, zoom/pan during resize, document switching, and degenerate input. Perspective Crop tests cover drawing, moving corners, commit sizing, options-bar W/H swap, scrolling at canvas edges, temporary zoom, and document switching.

### Lasso and Magnetic Lasso

- Lasso supports freehand and polygonal segments, modifier-driven add/subtract intent, vertex undo, close/cancel, selection dragging, Freeform Pen handoff, and document-owned drafts.
- Phone behavior intentionally keeps an outline open across finger lifts; a floating 44px action bar provides close, undo-last-piece, and cancel. Pinch/pan can leave the outline open without accidentally closing it.
- Magnetic Lasso traces the visible composite where applicable, supports fastening frequency/width, stylus pressure when enabled, freehand/straight segments, close/cancel, and batched pointer movement with bounded stepping.
- Existing UI tests exercise actual canvas pointer flow, phone finger-lift behavior, pinch, close/cancel, keyboard undo, edge snapping, modifier segments, pressure settings, tool/document switching, and hostile input.

### Retouch and smart-selection tools

- The retouch module routes brush-like strokes through engine commands and handles clone/healing source offsets, pattern-stamp phase, paint targets, and error reporting.
- Remove-after-each-stroke queues preserve each stroke's brush settings and original document/layer/channel/paint target; pending work is cancelled if the tool/target changes, and failed commits keep the queued strokes available for retry.
- Patch and Content-Aware Move bind their drag to the document pressed on, hide/restore selection previews only when appropriate, constrain Shift drags, and clamp offsets to the canvas.
- Options bars include touch-height sizing, Mixer Brush controls, Remove queue actions, Patch modes, sample-layer settings, clone/healing settings, and Content-Aware Move transform controls.
- Existing tests cover Clone/Healing/Pattern Stamp, brush opacity/flow, layer masks, sample-all behavior, object selection fallbacks, Mixer Brush, Patch and Content-Aware Move, Remove queue lifetime/retry, Red Eye, Art History, and History Brush.

### Findings and unresolved verification

- No definite source defect was established in the inspected paths, so no behavior change was made merely to create a code diff.
- These files contain substantial UI-harness tests, but this pass did not execute them. No Android touch device, stylus, low-memory device, or full CI run was available in this pass.
- Still required: verify touch target geometry on narrow phone layouts; test crop/perspective crop with long drags and multitouch transitions; test Magnetic Lasso edge tracing on high-resolution and noisy manga pages; measure retouch operations on large layers and low-memory devices; validate smart-selection engine result quality separately from UI wiring.
- A GitHub Actions lookup for the documentation commit returned no push workflow runs. This does not constitute a test pass.

### Next audit slice

1. Inspect Brush/Pencil/Eraser and shared stroke sampling, pressure, spacing, stabilizer, symmetry, and brush preset wiring.
2. Inspect Gradient, Fill, Eyedropper, Paint Bucket, and color/profile interactions.
3. Inspect vector/pen/direct-selection and shape stroke/gradient options end-to-end.
4. Continue mapping every toolbar and menu command to its implementation and tests, then execute focused tests and CI before any final completion claim.


## Brush, Pencil, Eraser, symmetry, gradients, fill, eyedropper, and colour management — 2026-12-21

Branch: `pixo-dev`  
Inspected tree head: `3720eca5d5b367ea88b87cbb93114a9c77ef2283`  
Scope: source and test-inventory inspection. No test command, build, CI run, APK install, stylus session, or physical-device session was executed in this pass.

### Brush / Pencil / stroke model

Files inspected:
- `crates/paint/src/brush.rs`
- `crates/paint/src/symmetry.rs`
- `crates/engine/src/cmd/brush_cmds.rs`
- `crates/engine/src/cmd/brush_preset_cmds.rs`
- `crates/ui-egui/src/canvas/paint_mouse.rs`
- `crates/ui-egui/src/panels/brush_panel.rs`
- `crates/ui-egui/src/panels/brush_sections.rs`
- `crates/ui-egui/src/panels/brushes_tab.rs`
- `crates/ui-egui/src/dialogs/brush_preset_dialog.rs`
- `crates/ui-egui/src/brush_options_tooltips_tests.rs`
- `crates/ui-egui/src/pencil_tests.rs`
- `crates/engine/src/brush_pressure_size_default_tests.rs`
- `crates/engine/tests/it/brush_smoothing.rs`
- `crates/paint/src/brush_tests.rs`

Findings:
- Brush settings are a structured serializable model with round and sampled/stored tips, dynamics, pressure/tilt/wheel/rotation controls, jitter, scattering, texture and other Photoshop-style sections. The engine validates stroke point count and finite coordinate/stylus ranges before rendering.
- Stroke rendering is deterministic for replay through an explicit or points-derived seed. The engine exposes brush/pencil/mixer/color-replacement commands and preset organisation commands.
- The UI keeps per-tool brush settings; a first-use tool gets the documented initial smoothing and tool-specific defaults rather than blindly sharing later edits. The canvas routes actual paint gestures into the live-stroke path.
- Brush options include preset selection, blend mode, opacity, flow, smoothing, pressure-for-size/opacity, and symmetry. Brush panels and preset dialogs are separate modules with dedicated tests.
- Pencil has a separate aliased live-stroke path, Auto Erase, pixel-grid cursor, Shift-click line support, resize shortcuts, and a dedicated UI test suite. The source tests assert one history step per stroke and pixel-alpha behavior.
- Existing test files cover brush rendering/dynamics, smoothing, pressure defaults, pencil, preset picker/panel interactions, and options-bar accessibility. They are source-present only; not run here.

Remaining checks:
- Trace every brush settings subsection and preset action to its exact command and confirm import/export/duplicate/delete/reorder persistence end-to-end.
- Run pressure curves and tilt/rotation/wheel on real supported styluses; mouse/touch harness input does not prove hardware pressure delivery.
- Measure dab count, memory use, and frame pacing on large manga canvases and low-memory Android devices; confirm long-stroke cancellation and live-preview/commit pixel parity.
- Verify stabilizer modes and spacing visually under slow/fast strokes and touch sampling rates. Source contains smoothing and brush spacing fields, but this pass does not claim physical-device validation.

### Eraser family

Files inspected:
- `crates/engine/src/cmd/eraser_cmds.rs`
- `crates/ui-egui/src/tools/eraser_ui.rs`
- `crates/ui-egui/src/eraser_block_right_click_tests.rs`
- `crates/ui-egui/src/eraser_range_alert_tests.rs`
- `crates/ui-egui/src/background_eraser_*.rs`
- `crates/engine/src/cmd/eraser_cmds/tests.rs`
- `crates/engine/src/cmd/eraser_cmds/magic_eraser_tolerance_tests.rs`
- `crates/engine/tests/it/eraser_locked.rs`

Findings:
- The eraser command family includes normal erase, background erase, and magic erase paths; the engine checks target layer/content and bounded work sizes.
- Magic Eraser supports tolerance, anti-alias, contiguous mode, sample-all-layers, opacity, and channel/lock-aware behavior. Background Eraser uses sampled colour and live-dab preview/commit logic.
- The options UI exposes sample-all, opacity where applicable, sampling controls, angle, and pressure-for-size with touch-height controls.
- Engine and UI test files cover locked layers, transparency lock interactions, tolerance, option ranges, popup state, and input edge cases. Tests were not run.

Remaining checks: real alpha/channel/mask combinations, edge quality on manga line art, large-area responsiveness, and parity between live preview and committed erase on device.

### Painting symmetry

Files inspected:
- `crates/paint/src/symmetry.rs`
- `crates/engine/src/cmd/symmetry_cmds.rs`
- `crates/ui-egui/src/tools/symmetry_ui.rs`
- `crates/ui-egui/src/tools/symmetry_ui/tests.rs`
- `crates/engine/src/cmd/symmetry_cmds/preset_tests.rs`
- `crates/engine/examples/bench_symmetry.rs`

Findings:
- Preset symmetry supports vertical, horizontal, dual-axis, and diagonal modes, rotated axes, bounded finite centres, reflected stroke passes, and clipping guide segments to document bounds.
- Engine symmetry is document-scoped and also supports sampled Bézier-path symmetry. It maps symmetry when canvas geometry changes and validates path complexity/coordinates.
- UI transform is an isolated preview with explicit commit/cancel controls sized for touch. The source tests cover preset transforms and path behavior.
- No confirmed source defect was found in the inspected symmetry paths; tests were not executed.

Remaining checks: confirm every painting command that should honour symmetry actually consumes the reflected passes (including retouch/mixer/pencil where intended), and test multi-axis performance and guide manipulation on touch hardware.

### Gradient and fill

Files inspected:
- `crates/ui-egui/src/tools/gradient_ui.rs`
- `crates/ui-egui/src/tools/gradient_ui/tests.rs`
- `crates/ui-egui/src/tools/gradient_ui/editor_tests.rs`
- `crates/ui-egui/src/tools/gradient_ui/properties_panel.rs`
- `crates/engine/src/cmd/gradient_fill_cmds.rs`
- `crates/engine/src/cmd/gradient_fill_cmds/tests.rs`
- `crates/compose/src/gradient_fill.rs`
- `crates/engine/src/presets/gradients.rs`
- `crates/ui-egui/tests/it/paint_bucket_all_layers.rs)

Findings:
- Gradient UI supports live, non-destructive Gradient Fill layers and classic destructive gradient painting. Live editing uses preview state and commits one command on release; selected gradient layers expose on-canvas handles and a properties/editor path.
- Engine gradient fill supports linear, radial, angle, reflected, and diamond styles, colour/transparency stops, midpoints, presets, and editable geometry. The source documents parity between live Gradient Fill rendering and equivalent painted gradients.
- Paint Bucket has an integration test for all-layer sampling. Gradient engine and UI have dedicated tests for editor stops, interactions, and command behavior.
- The inspected code separates live gradient creation/editing from classic gradient painting; no definite defect was established in this pass.

Remaining checks: trace Paint Bucket UI options and every fill mode/selection boundary, test contiguous vs non-contiguous and all-layer sampling on real documents, inspect tolerance/anti-alias/opacity/foreground-background behavior, and verify gradient PSD round-trip and preview/commit parity. Test files were not run.

### Eyedropper

Files inspected:
- `crates/ui-egui/src/tools/eyedropper_ui.rs`
- `crates/ui-egui/src/eyedropper_context_menu_tests.rs`
- `crates/ui-egui/src/eyedropper_mask_sample_tests.rs`
- `crates/ui-egui/tests/it/eyedropper_ring.rs`

Findings:
- Options expose point sample and square average sample sizes, source-layer policy, and sampling ring.
- The same sample-size setting is shared with modifier-click eyedropper, dialog colour pickers, and the Info panel.
- Source tests cover average sampling, modifier-click reuse, source selection, mask targeting, and ring behavior. Not executed.

Remaining checks: verify sampling in RGB/CMYK/Gray/Lab documents, hidden/adjustment layers, masks and GPU/CPU canvas paths, plus touch sampling-ring placement and latency.

### Colour management

Files inspected:
- `crates/engine/src/cmd/color_cmds.rs`
- `crates/engine/src/cmd/color_cmds/profile_dither.rs`
- `crates/cms/src/profile.rs`
- `crates/cms/src/transform.rs`
- `crates/cms/src/pipeline.rs`
- `crates/cms/src/builtin.rs`
- `crates/ui-egui/tests/it/color_managed_canvas.rs`
- `crates/cms/profiles/photocraft-coated-cmyk.icc`

Findings:
- The colour-management layer parses ICC v2/v4 profiles, preserves original profile bytes for embedding, supports profile equality checks, and builds transforms through a CMS pipeline.
- Engine commands cover Assign Profile, Convert to Profile, document mode conversion, soft proofing, gamut checks, working profiles, and monitor-profile selection. Untagged documents have a documented assumed working space.
- The canvas has a GPU/CPU integration test for Display P3 conversion and native save/reopen colour consistency; that test can skip on adapters without the required float render-target support.
- Important limitation is documented in the implementation: compositing is currently performed in sRGB after per-layer conversion for some paths, so documents tagged with non-sRGB RGB/CMYK profiles may display approximately until compositing is mode-native. This is a known fidelity limitation to track, not something this audit silently labels fixed.
- No colour-management tests were executed in this pass.

Remaining checks:
- Verify import/export ICC preservation for PSD/PSB, PNG, JPEG, TIFF and native format.
- Exercise Assign vs Convert semantics, rendering intent, black-point compensation, proof paper simulation, gamut warning, monitor profile auto-detection and invalid-profile handling.
- Validate CMYK/Lab/Gray compositing, adjustment layers, GPU/CPU parity, and profile round-trip with reference fixtures. Track the documented sRGB-compositing limitation as a release gate for professional colour-critical use.

### Audit result and status

- Source coverage was expanded across Brush/Pencil/Eraser, brush presets and dynamics, symmetry, Gradient, Paint Bucket integration, Eyedropper, and ICC colour management.
- No confirmed defect justified a speculative code edit in this source-only pass. Therefore no application logic was changed; this is intentional, not a claim that all tools are complete.
- Test definitions exist in the named files, but **zero tests were run in this pass**. No build, CI, APK, Android stylus/touch, low-memory performance, or device verification was performed.
- The next stage is command/menu-to-widget coverage for the remaining toolbar families, then execute focused suites and resolve any reproducible failures before full CI/build/device validation.


## Vector paths, Direct Selection, Pen family, shape styling, toolbar and menu invocation — continuation

Branch: `pixo-dev`  
Inspected source head: `c5f3fb201e98d76365e952b60eea177f258b076a`  
Scope: source and existing test inventory. No tests/build/CI/device session was run.

### Vector and path editing

Files inspected:
- `crates/ui-egui/src/tools/vector_ui.rs`
- `crates/ui-egui/src/tools/vector_ui/pen.rs`
- `crates/ui-egui/src/tools/vector_ui/curvature.rs`
- `crates/ui-egui/src/tools/vector_ui/path_ops.rs`
- `crates/ui-egui/src/tools/vector_ui/overlay.rs`
- `crates/ui-egui/src/tools/vector_ui/options.rs`
- `crates/ui-egui/src/tools/vector_ui/paths_panel.rs`
- `crates/ui-egui/src/tools/direct_select.rs`
- `crates/ui-egui/src/tools/direct_select/tests.rs`
- `crates/ui-egui/src/tools/vector_ui/pen_draw_tests.rs`
- `crates/ui-egui/src/tools/vector_ui/pen_path_ops_tests.rs`
- `crates/ui-egui/src/tools/vector_ui/path_selection_tests.rs`
- `crates/ui-egui/src/tools/vector_ui/path_drag_preview_tests.rs`
- `crates/ui-egui/src/tools/path_components/tests.rs`
- `crates/engine/src/cmd/vector_cmds.rs` and its `params.rs`, `paths.rs`, `shape.rs`, and `tests.rs` modules.

Findings:
- The vector tool family has Pen, Freeform Pen, Curvature Pen, Path Selection, Direct Selection, anchor-point operations, path overlays, and a Paths panel. UI edits route through engine `shape.*` and `path.*` commands.
- Pen state is explicitly document-owned and guarded against stale ownership. It supports closing a path at its first anchor, continuing open paths from endpoints, editing the draft while drawing, undoing the last anchor, and retaining a draft when a commit fails rather than silently discarding it.
- Curvature Pen recomputes handles from anchors/corner points and has explicit behavior for carried-on open paths and double-click corner/smooth conversion.
- Direct Selection targets work paths, saved paths, shape paths, vector masks, type paths, and the active Pen draft. Anchor hit reach expands for touch without relaxing desktop precision. Drag previews use vector edits and commit through engine commands such as `path.moveAnchors`, `path.moveHandle`, `path.bendSegment`, and `path.convertPoint`; the documented interaction is one history step per drag.
- Path Selection supports component selection, multi-selection modifiers, moving selected components, changing boolean operations, and applying an operation to subsequent Pen components. Existing tests cover stale selections and history behavior.
- Engine vector commands define path parsing, shape creation/editing, vector masks, selection-to-path/path-to-selection, path fill/stroke, clipping paths, shape rasterization, component operations, and shape fill/stroke copy/paste.
- Existing tests cover anchor hit-testing on touch reach, drag preview/commit parity, undo, handle editing, Pen path creation/continuation, path selection and component operations. Test definitions are present but were not run.

Remaining checks:
- Exercise freeform path sampling on real touch hardware at varied speeds; inspect smoothing and point-count bounds on high-resolution pages.
- Verify every anchor/handle interaction at narrow viewport and high zoom, including multi-touch interruption and accidental canvas pan.
- Verify path and vector-mask serialization in native, PSD and PSB round trips, including type paths and saved paths.
- Confirm all vector menu actions use the intended target when multiple paths, masks, or shape layers coexist.

### Shape fill, stroke, geometry and options

Files inspected:
- `crates/ui-egui/src/tools/shape_paint_ui.rs`
- `crates/ui-egui/src/tools/shape_gradient_ui.rs`
- `crates/ui-egui/src/tools/shape_stroke_ui.rs`
- `crates/ui-egui/src/tools/shape_stroke_ui/editor.rs`
- `crates/ui-egui/src/tools/shape_stroke_ui/tests.rs`
- `crates/ui-egui/src/tools/shape_stroke_ui/shortcut_tests.rs`
- `crates/ui-egui/src/dialogs/shape_fill_ui.rs`
- `crates/ui-egui/src/dialogs/shape_fill_ui/tests.rs`
- `crates/ui-egui/src/dialogs/shape_dialog/tests.rs`
- `crates/ui-egui/src/tools/shape_bounds_box_tests.rs`
- `crates/engine/src/cmd/vector_cmds/shape.rs`

Findings:
- Fill and stroke swatches are shared by the toolbar options and Properties panel. Solid and gradient paint are represented in the engine's fill model; gradient editing preserves colour model and the other gradient parameters when one property changes.
- The shape stroke editor models alignment, caps, joins, dash arrays/offset, width, and paint. It stages validated options and previews through the committed vector rasterizer.
- Stroke editor tests cover line samples, child dropdown lifetime, Escape ownership, click-outside dismissal, focus, shortcuts, undo invalidation, and avoiding accidental Pen commit while editing style.
- Engine shape commands validate shape path/stroke data, support copy/paste fill and complete stroke, shape transforms, rasterization, component merges, and cache refresh.
- Shape fill/gradient dialogs and shape bounds have dedicated tests in source. None were run.

Remaining checks:
- Verify custom shape preset loading and parameter persistence for every shape type.
- Confirm dash arrays, alignment, caps/joins, gradient fills and multi-instance effects survive PSD/PSB round-trip.
- Validate stroke preview and final render parity at fractional zoom and non-integer scale factors.
- Touch-check all fill/stroke popovers and nested dropdowns on narrow phone screens.

### Toolbar and menu routing

Files inspected:
- `crates/ui-egui/src/panels/toolbar.rs`
- `crates/ui-egui/src/menus.rs`
- `crates/ui-egui/src/menus/bar.rs`
- `crates/ui-egui/src/menus/items.rs`
- `crates/ui-egui/src/menus/invoke.rs`
- `crates/ui-egui/src/menus/enable_rules.rs`
- `crates/ui-egui/src/menus/parity.rs`
- `crates/ui-egui/src/menus/state.rs`
- `crates/ui-egui/src/menus/menu_nav.rs`
- `crates/ui-egui/src/menus/native_menu.rs`
- `crates/ui-egui/src/menus/search.rs`
- `crates/ui-egui/src/menu_catalog.rs`
- `crates/ui-egui/src/toolbar_group_order_tests.rs`
- `crates/ui-egui/src/toolbar_more_slot_flyout_tests.rs`
- `crates/ui-egui/src/menus/tests.rs`
- `crates/ui-egui/src/menus/menu_nav/tests.rs`
- `crates/ui-egui/src/menus/native_menu/tests.rs`
- `crates/ui-egui/src/menus/menu_keys/harness_tests.rs`

Findings:
- Toolbar source has grouped flyouts for related tools; drag-open and release-on-row behavior is implemented rather than requiring hover-only selection. The inventory remains 71 declared tools across five sections per the current audit docs.
- The Photoshop-style menu catalogue has ten top-level menus: File, Edit, Image, Layer, Type, Select, Filter, View, Window, Help. The recorded catalogue inventory is 805 rows including separators/repeated IDs, 666 non-separator rows, and 665 unique command IDs. These are catalogue counts, not counts of implemented features.
- Menu items are considered live through the engine command registry, tool shortcut registry, or shell/UI command registry. Menu enablement is separately evaluated against document/layer/selection/modal state; presence in the catalogue is not evidence of a working action.
- The shared invocation dispatcher has explicit routing for tool shortcuts, crop commit, panel docking, analysis/workspace/preset/type/timeline/plugin handlers, dialogs and shell commands, then engine commands. This is a useful central choke point for auditing actions, but it does not alone prove every menu entry reaches the correct target.
- The parity module can generate per-menu live/missing reports from the catalogue and command registry via the repository's parity task. That generated report was not run during this pass.
- Existing tests cover menu navigation, keyboard handling, native menus, item labels, toolbar group order and flyout interaction. Tests were not run.

Menu/toolbar risks still open:
- The 10 top-level menu titles are laid out in one horizontal menu bar. Source inspection cannot prove all remain reachable on narrow Android screens or that nested menus are touch-comfortable.
- The catalogue intentionally includes disabled/not-yet-live entries. Each must be reconciled against the generated parity report and product scope; do not call the entire Photoshop catalogue implemented based on the menu tree being visible.
- Need a command-by-command parity export and a route audit for each top-level menu and submenu, including disabled reasons, missing platform providers, and UI-only handlers.
- Need Android checks for scrollable nested menus, submenu opening without hover, RTL placement, touch target size, menu switching, keyboard/physical shortcuts, and canvas height impact.
- Toolbar flyouts need a device pass for all groups, not just source tests.

### Status and next stage

- This pass confirms substantial vector/path/shape/menu infrastructure and multiple UI/engine test suites in source.
- No confirmed reproducible source bug was established, so no speculative behavior change was made.
- No tests, parity task, build, CI, APK or physical-device checks were executed. The menu catalogue counts are source inventory only.
- Next: run the generated command/menu parity task and focused vector/shape/menu tests in the repository environment; triage actual failures, then continue remaining toolbar families and all menu subtrees. Device validation remains a separate gate.


## Artboards, Frames, Slices, Object Finder, and analysis tools — source continuation

Branch: `pixo-dev`  
Inspected source head: `5705018321890cf4e99fdb1d631cccaa70a11c57`  
Scope: source/test inventory only; no tests or device checks executed.

### Artboard

Files inspected:
- `crates/ui-egui/src/tools/artboard_tool.rs`
- `crates/ui-egui/src/tools/artboard_tool/add_mode.rs`
- `crates/ui-egui/src/tools/artboard_tool/bar.rs`

Findings:
- Artboard supports drawing, selecting, moving with contents, resizing edges/corners, add-beside actions, and an Add New Artboard placement mode.
- Options include presets, width/height, portrait/landscape, background choices, and alignment controls.
- Gestures are routed through engine commands such as `layer.new.artboard`, `layer.artboard.set`, and `layer.artboard.addBeside`; the module documents one undoable command per gesture.
- The source pass did not inspect every engine artboard command or run the associated suites.

Remaining checks: selection of multiple boards, constraints and flipping while resizing, background persistence, alignment/distribution, and export of artboards to files/PDF; verify all controls fit a phone options bar.

### Frame Tool

Files inspected:
- `crates/ui-egui/src/tools/frame_tool.rs`
- `crates/ui-egui/src/tools/frame_tool/tests.rs`

Findings:
- Frames are persistent placeholders with separate frame/content targeting and independent selection/geometry.
- UI state tracks document identity/revision and original/proposed transforms during a drag, helping prevent stale commits.
- Existing tests cover rectangular and elliptical creation, one-step undo, marker persistence after release, and resizing without accidentally creating another frame.
- Tests are present but not run.

Remaining checks: image placement/replacement within frames, nested frame groups, content-vs-frame transform semantics, clipping, empty-frame deletion, and PSD/native save/reopen.

### Slice and Slice Select

Files inspected:
- `crates/ui-egui/src/tools/slice_ui.rs`
- `crates/ui-egui/src/tools/slice_ui/tests.rs`

Findings:
- Slice tools support drawing, selecting, moving, resizing, hiding auto slices, promoting auto slices, dividing and deleting through engine commands.
- Stored slices take precedence over auto-slice hits. The tests cover draw/select/move, auto-slice promotion and locked-slice behavior.
- Tests are source-present only.

Remaining checks: export each slice, overlapping slice priority, lock/hide interaction, keyboard options and phone overlay/touch accuracy.

### Object Selection / Object Finder

Files inspected:
- `crates/ui-egui/src/tools/object_finder.rs`
- `crates/ui-egui/src/tools/analysis_ui.rs`
- `crates/ui-egui/src/tools/analysis_ui/tests.rs`
- `crates/ui-egui/src/tools/analysis_ui/sampler_drag_tests.rs`
- `crates/ui-egui/src/tools/analysis_ui/sampler_menu_tests.rs`

Findings:
- Object Finder previews a hover candidate after a delay, caches found objects by document pixels, and reuses the cached object on click. Cache/preview invalidation considers document revision, sampled layer, Sample All Layers, pointer departure, tool change, and pointer press.
- The source explicitly separates finder UI wiring from object-finding quality. The quality of segmentation must be evaluated independently; the existence of a preview is not evidence that the selected object is correct.
- Ruler, Count, Note, and Color Sampler share the analysis UI shell. Their state changes route through engine commands, while sampler points live in document state so multiple front ends share them.
- Analysis tests cover pointer dragging, sampler menu behavior, and analysis tools; not executed.

Remaining checks:
- Benchmark object detection latency and memory on large manga pages; inspect cache invalidation after undo, layer visibility changes and compositing changes.
- Compare segmentation quality across line art, screentones, speech bubbles and complex backgrounds.
- Validate Ruler units/scale, Count marker persistence, Note placement/deletion, Color Sampler saved points and measurement-log output across save/reopen.
- Check touch target sizes and hover-only affordances: a phone has no hover, so every preview must have an equivalent tap/drag path.

### Status

- These source paths show substantial implementation and dedicated test coverage for Artboard, Frame, Slice, Object Finder, and analysis tools.
- No reproducible defect was confirmed in this source-only pass; no speculative code changes were made.
- No tests, build, CI, APK, export workflow, or device interaction was executed.
- Next audit target: remaining paint/filter tools and their engine commands, then finish command/menu parity and execute the focused test matrix.


## Retouching and selection-tool continuation — 2026-12-21

### Retouch family inspected

Files inspected:
- `crates/ui-egui/src/tools/retouch_ui.rs`
- `crates/ui-egui/src/tools/retouch_ui/tests.rs`
- `crates/engine/src/cmd/retouch_cmds.rs`
- `crates/engine/src/cmd/retouch_cmds/tests.rs`
- `crates/engine/src/cmd/retouch_cmds/clone.rs`
- `crates/engine/src/cmd/retouch_cmds/heal.rs`
- `crates/engine/src/cmd/retouch_cmds/patch.rs`
- `crates/algo/src/retouch.rs`
- `crates/paint/src/retouch.rs`
- `crates/algo/src/blur.rs`
- `crates/algo/src/blur2.rs`
- `crates/algo/src/sharpen.rs`
- `crates/compose/src/effects/blur.rs`

Findings:
- The options/gesture layer routes Blur, Sharpen, Smudge, Dodge, Burn and Sponge through distinct engine commands. Their shared dab-parameter builder supplies the tool-specific options: strength/sample-all, protect-detail, finger-painting, tonal range/exposure/protect-tones, and sponge mode/vibrance.
- Alt temporarily swaps Dodge↔Burn and Blur↔Sharpen without changing the selected tool. UI tests explicitly assert both the swap and the command emitted on stroke completion.
- The engine registers the six commands separately and routes them through the common sequential-dab path. The dab renderer edits a working region sequentially (so later dabs observe earlier dabs), then mixes the result back using stroke opacity and the active selection.
- Retouch strokes have an explicit maximum coverage budget (67,108,864 pixels), with an early estimate and a second bound based on the rendered dab extent before allocating the dense coverage buffer. This is a meaningful protection against pathological large strokes, not proof that every device memory profile is safe.
- The paint layer documents and implements selection-weighted mixing and transparency-lock handling. Its tests include sequential dab behavior, selection boundaries, smudge colour movement, transparency-edge behavior and a bit-for-bit smudge reference comparison.
- Pixel kernels cover Dodge/Burn tonal ranges and tone protection, Sponge saturation/vibrance, local blur and local sharpen. Algorithm tests include variance changes and transparent-colour handling; blur/sharpen also have dedicated algorithm modules and exact/FFT paths.
- The retouch UI test inventory checks that only Clone Stamp and Healing Brush wrap in Pattern Preview, Alt tool swaps, and brush opacity/flow effects. Additional command and integration tests exist for exact blur/sharpen behavior and retouch command validation.
- Source review did not establish a concrete defect requiring a behavioral code change. These tests were inspected, not executed.

### Selection family inspected

Files inspected:
- `crates/ui-egui/src/tools/lasso_ui.rs`
- `crates/ui-egui/src/tools/lasso_ui/tests.rs`
- `crates/ui-egui/src/tools/magnetic_lasso_ui.rs`
- `crates/ui-egui/src/tools/magnetic_lasso_ui/tests.rs`
- `crates/ui-egui/src/tools/magnetic_lasso_ui/caps_lock_cursor_tests.rs`
- `crates/ui-egui/src/canvas/selection.rs`
- `crates/ui-egui/src/marquee_tests.rs`
- `crates/ui-egui/src/tools/retouch_ui.rs` (Quick Selection and Object Selection routes/options)
- `crates/engine/src/cmd/selection_cmds.rs`
- `crates/algo/src/selection.rs`
- `crates/algo/src/selection/lasso.rs`
- `crates/algo/src/selection/marquee.rs`
- selection command test modules: color-range performance/window, Magic Wand parameter and outside-seed, selection-brush mode, polygon-selection mode, lasso input validation, and modify-window tests.

Findings:
- Freehand Lasso supports mixed freehand and modifier-driven straight segments, captures selection intent at the initial press, and on phone layout keeps an unfinished outline open across finger lifts. The floating controls support finish, undo-last-piece and cancel; pinch gestures are accounted for separately.
- Magnetic Lasso maintains a document snapshot for edge tracing, snaps/fastens points according to width/contrast/frequency, supports pressure-sensitive width when a stylus sample exists, and exposes freehand segments. Its UI tests exercise edge tracing, closure, straight/freehand segments, point removal and selection result.
- Rectangular and Elliptical Marquee tests cover modifier capture, square/circle constraints, fixed-size mode, centered drawing, pixel snapping, rotated views, live-preview/commit parity, single-row/column selections, add/subtract/intersect and deselection behavior.
- The engine selection command module validates explicit combine modes (replace/add/subtract/intersect) rather than silently accepting malformed values in the checked path. Selection masks are grayscale coverage surfaces, with algorithms for anti-aliased lasso, marquee, combining, inverse/modify, morphology and color-range/flood selection.
- Quick Selection routes brush-like point strokes to `select.quick`; Object Selection supports Object Finder clicks or Quick Selection fallback, and rectangular object selection through `select.object`. Both expose selection-combine modes and Sample All Layers; Select Subject is routed through a shared helper.
- Canvas selection handling distinguishes moving the outline from moving/floating selected pixels, with separate command paths and visual cursor states.
- Source and test inventory are substantial, but this pass did not run them. No verified runtime defect was identified, so no speculative behavior changes were made.

### Remaining verification gaps

- Run focused retouch and selection UI/engine/algo tests; record exact commands, results and any failures.
- Exercise sequential dab tools with stylus pressure, finger input, narrow phone layout, large canvases and low-memory Android constraints. Confirm preview/commit parity and sample-all behavior across adjustment/hidden/locked layers.
- Verify Quick Selection/Object Selection/Select Subject segmentation quality and responsiveness on representative real images; source presence alone does not establish selection quality.
- Verify Magic Wand, Color Range, Quick Selection, Object Selection, Lasso, Magnetic Lasso and both Marquees through complete toolbar → gesture → command → saved/reopened document paths.
- Continue with the remaining tool families and reconcile submenu commands against actual command registration/invocation.
- No tests, CI, build, APK or physical-device checks were run in this pass. Do not mark these items as test-run or device-verified.


## Crop, transform and geometric-distortion continuation — 2026-12-21

### UI and interaction sources inspected

- `crates/ui-egui/src/tools/crop_ui.rs` and `crop_ui/tests.rs`
- Crop support modules: `crop_mode.rs`, `crop_overlay.rs`, `crop_presets.rs`, `crop_size.rs`, `crop_straighten.rs`, `crop_task_bar.rs`, `crop_shield.rs`
- `crates/ui-egui/src/tools/perspective_crop_ui.rs`
- `crates/ui-egui/src/tools/transform_tool.rs` and its `begin.rs`, `commit.rs`, `pointer.rs`, `preview.rs`, `options_bar.rs`, `drag_modes.rs`, `warp.rs`, `draw.rs`, `cylinder.rs` modules
- `crates/ui-egui/src/tools/transform_tool/tests.rs`
- `crates/ui-egui/src/tools/puppet_ui.rs` and its tests
- `crates/ui-egui/src/tools/perspective_ui.rs`
- `crates/ui-egui/src/tools/zoom_tool.rs`

### Engine and algorithm sources inspected

- `crates/engine/src/cmd/image_cmds.rs` and `image_cmds/tests.rs`
- `crates/engine/src/cmd/perspective_crop_cmds.rs` and `perspective_crop_size_tests.rs`
- `crates/engine/src/cmd/transform_cmds.rs`, `transform_cmds/tests.rs`, `transform_cmds/multi_tests.rs`
- `crates/engine/src/cmd/distort_cmds.rs` and `distort_cmds/tests.rs`
- `crates/engine/src/cmd/warp_cmds.rs` and `warp_cmds/tests.rs`

### Findings

- Crop has a distinct pending-frame state, rotated-frame hit testing, resize/move/turn operations, ratio and fixed-size fitting, straighten support, and its own frame Undo/Redo while a crop is pending. The crop frame is tied to its originating document and stale state is cancelled. Commit/cancel/reset and leaving the tool have explicit paths.
- Crop UI tests cover default and selection-derived frames, ratio changes, frame undo/redo, rotated crop geometry, commit fill behavior, no-op/default handling, and keeping document history separate from crop-box history.
- Perspective Crop uses a four-corner convex quadrilateral, has explicit pending/dragging/cancel/commit paths and touch-sized commit/cancel controls. Its engine validates finite bounded coordinates, output dimensions, resolution and interpolation, then applies the homography across layers, masks and channels in one compound history operation. Tests cover rectification, dimensions and sampler movement.
- Free Transform is a session with a document-specific preview, revision tracking and damage tracking. It supports selection/path/layer/frame targets, multiple transform modes, keyboard nudges, pivot handling, warp and cylinder editing, and a separate session history. Commit failures can restore the editable session rather than discarding the user's work; large commits may run as background jobs with explicit completion/cancellation handling.
- Transform UI tests are extensive (4,079 lines in the inspected module) and include toolbar layout, cancel/commit, transform modes, history, background commit behavior, and warp interactions. This is inventory evidence only; tests were not executed.
- Warp editing supports moving anchors/handles, pulling the surface, preset-to-custom conversion, grid splitting and cylinder-specific behavior. Engine tests cover type-layer Warp Text semantics, cylinder parameter validation, identity/no-op cases, smart-object source-space storage, and undo.
- Puppet Warp keeps editable pins, per-session undo/redo, pin removal and commit/cancel controls. Its engine validates finite pin coordinates and bounded expansion, caps stored mesh vertex counts, moves linked masks consistently, respects selections, and refuses excessively stretched content. Tests cover identity, translation, masks, extreme pin displacement, empty meshes, multi-pin bending and smart-filter persistence.
- Perspective Warp uses editable planes and a mesh preview, with commit/cancel and retained session state on refused commits. Engine parameter validation rejects non-finite or invalid plane geometry and handles selection-limited pixel/mask deformation.
- Zoom tool implements pointer-anchored zoom and drag/scrub zoom. Source inspection found no confirmed issue in the reviewed paths.
- No behavioral source changes were made because this inspection did not prove a defect. All listed tests were inspected, not run.

### Open verification items

- Run crop, perspective crop, transform, warp and distortion test suites and record actual outcomes.
- Verify mobile finger target sizes and precision for crop handles, transform handles, warp anchors, puppet pins and perspective planes at realistic zoom levels.
- Measure preview texture memory and transform commit peak memory on large documents and low-memory Android devices. Source-side pixel limits and background jobs do not establish safe device behavior by themselves.
- Validate round-trip fidelity for PSD/PSB and native documents involving smart objects, linked masks, type/shape layers, channels, sampler points and transformed frames.
- Exercise cancellation and stale-document behavior under rapid document switching, undo/redo, background jobs and tool switching.
- Remaining tool families and full menu-command parity audit are still outstanding. No build, CI, APK or physical-device verification was performed in this pass.


## Type, typography and font workflow continuation — 2026-12-21

### UI sources inspected

- `crates/ui-egui/src/tools/type_tool.rs`
- Type submodules: `editing.rs`, `layout.rs`, `pointer.rs`, `keys.rs`, `defaults.rs`, `fonts.rs`, `options_bar.rs`, `panel.rs`, `insertion_style.rs`, `ime.rs`, `ime_edit.rs`, `overlay.rs`
- Type UI tests: canvas, commit, font commit, font picker, IME, locked-layer alert, mask replacement, vertical alignment, tooltips and general type tests.

### Engine sources inspected

- `crates/engine/src/cmd/type_cmds.rs`
- `type_area_cmds.rs`, `type_caret_cmds.rs`, `type_extra_cmds.rs`, `type_mask_cmds.rs`, `type_spell_cmds.rs`, `type_styles_cmds.rs`
- `font_library_cmds.rs` and its tests
- Type command, type-area and type-style test modules.

### Findings

- Type tool supports point and paragraph text, inline editing, caret/selection management, text-on-path targeting, vertical orientation and type-mask editing. The UI keeps editing state associated with the active document/layer and has explicit commit/cancel/end-if-left handling.
- Font discovery includes bundled, system and served fonts; installed-font scanning is asynchronous, and the menu has a loading state rather than blocking the UI. Family/style resolution includes variable-font axes and localized family labels, while preserving the raw family/style keys for engine use.
- Options bar exposes family/style, size, orientation, paragraph alignment/direction and related character/paragraph controls. The engine models character and paragraph runs separately and applies style changes to the selected range or insertion point.
- Engine validation covers finite/ranged metrics including tracking, leading, baseline shift and horizontal/vertical scaling. Font resolution supports family and PostScript-name lookup and retains missing-font behavior rather than silently substituting an unrelated face.
- Type extras include anti-aliasing, horizontal/vertical orientation, point/paragraph conversion, Create Work Path, conversion to shape, attach/detach text on path, Warp Text, OpenType features, Paste Lorem Ipsum, Update All Text Layers and missing-font replacement.
- Character and Paragraph Styles support create/duplicate/delete/rename/set/apply/redefine/clear override/list operations. Style definitions are resolved into runs while local overrides remain distinct.
- IME handling tracks context owner/generation, document and layer identity, composition/preedit state and bounded surrounding-text snapshots. Dedicated UI tests cover composition, edits, caret/selection and stale context transitions.
- Font favorites have an explicit bounded maximum (1,000) and are stored in preferences; recently used fonts are handled by the shell.
- The source includes RTL paragraph direction in the document model and style validation. This source audit does not by itself prove correct Arabic shaping, mixed-direction punctuation, Kashida/justification, fallback glyph coverage or export parity for every font.
- No confirmed implementation defect was established in this pass, so no behavioral code was changed. Test files were inspected but not executed.

### Open verification items

- Run the complete type/font/IME test groups and capture actual results.
- Test Arabic shaping and bidi with Arabic + Latin + Japanese mixed runs, punctuation, numerals, parentheses, vertical text, line wrapping, justification and text-on-path.
- Verify missing-font fallback and substitution across Windows and Android, variable fonts, OpenType features, emoji/color glyphs and fonts with large CJK coverage.
- Check text rendering and editing on low-memory Android hardware, especially font-scan startup, large multi-run layers and documents with many text layers.
- Verify save/reopen and PSD/PSB round trips for text styles, paragraph direction, vertical text, path text, Warp Text, font variations and missing-font replacement.
- No tests, CI, build, APK or physical-device checks were performed in this pass.


## Layers, masks, smart objects, adjustments, channels, and history — 2026-12-21

Branch: `pixo-dev`
Scope: source and test-inventory inspection only. No test, build, CI, APK, or device execution was performed.

### UI sources inspected
- `crates/ui-egui/src/panels/layers.rs`
- `layer_tree_ui.rs` and `layer_tree_ui/tests.rs`
- `layer_props_ui.rs`
- `mask_props_ui.rs`
- `mask_thumbs_ui/tests.rs`
- `layer_filter_ui.rs`, `attribute.rs`, `effect.rs`, `group.rs`, `find.rs` and their test modules
- `channels_panel.rs` and `channels_panel/tests.rs`
- `history.rs`
- `adjust_ui.rs`

### Engine and compositor sources inspected
- `crates/engine/src/cmd/layer_mask_props_cmds.rs`
- `layer_multi_cmds.rs` and its align/moves/selection/structure modules
- `smart_cmds.rs` and `smart_cmds/tests.rs`
- `adjust_cmds.rs` and `adjust_cmds/tests.rs`
- `channel_cmds.rs` and `channel_cmds/tests.rs`
- `crates/compose/src/masks.rs`
- `crates/compose/src/adjust.rs`

### Findings — Layers and masks
- Layers panel exposes blend mode, opacity, Fill, lock controls and multi-layer targeting. The simple lock toggle converts Background to a normal layer; otherwise it clears existing locks or applies Lock All. Multi-selection excludes Background from changes in the inspected path.
- Layer tree rows are generated top-to-bottom with nested group children. Closed groups hide descendants unless a filter mode explicitly requests showing matches; group disclosure state is stored on the group and is documented as a view change without a history step.
- Layer Properties includes content-bound transform fields, alignment/distribution and kind-specific sections. Pixel-mask Properties expose density, feather and enabled state through engine commands; vector-mask targeting is distinct from pixel-mask targeting.
- Mask compositor builds an effective mask from pixel and vector masks, applies feathering and caches results. Cache retention is bounded by entry count and accounted pixel bytes; in-flight work can be shared for identical cold masks.
- Existing UI tests cover group tree pointer interactions, mask thumbnails, link chains, red-X state, layer mask channel representation and channel thumbnail aspect ratio. These tests were inspected, not run.

### Findings — Layer filters and structural operations
- Layers filter criteria include Kind, Name, Effect, Mode, Attribute, Color, Smart Object, Artboard and Group. Criteria are stored in UI state; smart-object missing-link filtering consults session link state.
- Filtered tree behavior is explicit: most active filters reveal matching descendants in closed groups, while Group filtering preserves group open/closed state.
- Engine multi-layer commands cover selection, alignment/distribution, link, merge, group, reverse, lock, rename, duplicate, delete and visibility. Structural changes are documented as history operations; selection itself is UI/document-state selection and does not create a history step.
- Layer drag/drop, transfer and effect-row support exist as separate UI modules in the repository tree; full pointer-by-pointer audit of every drop target remains outstanding.

### Findings — Smart Objects and Smart Filters
- Smart Objects preserve embedded source bytes or linked source paths, transforms and a stack of smart filters. The engine owns rerendering and caches source, placed and intermediate filter stages to reuse common stack prefixes.
- Filter output is blended using filter blend mode/opacity and a filter mask. Tests include alpha preservation and interpolation across sample depths, filter-mask painting, selection behavior, source flattening, SVG profile handling and stack-cache behavior.
- The source comments describe PSD placed-layer preservation and export mapping for embedded sources, smart filters and filter masks. This is implementation documentation, not a verified round-trip result in this pass.
- Linked-file availability, missing-link relink flows, nested smart-object editing and large-stack performance still require runtime and file round-trip validation.

### Findings — Adjustments
- Adjustment layers are evaluated by the compositor; the adjustment module covers tone, channels and colour operations. The engine also exposes destructive adjustments including Shadows/Highlights, Replace Color, Match Color and HDR Toning.
- The inspected adjustment tests cover multiple colour modes and sample depths, parameter validation, no-pixel enablement, adjustment-layer creation, adjustment-brush masks, one-step undo/redo, and selective-colour properties.
- Adjustment Brush creates or reuses an adjustment layer with a mask and preserves the user's selection in the inspected tests. First brush stroke and layer creation are expected to form one undo step.
- The adjustment UI includes Color Lookup LUT selection; file input is decoded as UTF-8 before being passed to the engine. LUT parsing/error behavior and platform picker completion still need execution and platform checks.

### Findings — Channels and History
- Channels panel represents composite, colour, alpha/spot and Quick Mask rows, with a temporary selected-layer mask row. It routes channel operations through engine commands and supports drag-to-footer actions for duplicate, delete and load-as-selection.
- Channel engine tests cover save/load selection with replace/add/subtract/intersect, inversion, transparency/composite/colour/mask sources, channel creation/duplication/rename/reorder/delete, visibility/target state and depth handling. Tests also assert that view-only targeting does not add history and that deleting an earlier channel preserves the surviving target.
- History panel reads undo/redo entries and supports selecting history states, source selection and drag-to-trash behavior. Full history options, snapshot/source semantics and multi-document transitions still need complete command-to-UI tracing.

### Risks and next verification
- No reproducible defect was established from this source inspection, so no behavioral code change was made.
- Tests listed above exist in source but were not executed. No claims of passing tests, build, CI, APK install or device verification are made.
- Remaining checks: run focused layer/mask/smart/adjustment/channel/history suites; exercise layer drag/drop and effect reordering; test mask density/feather and vector-mask composition; validate linked/missing Smart Objects and PSD/PSB round trips; test channel and history behavior through save/reopen; measure cache and adjustment memory use on large canvases and low-memory Android.
- Next audit slice: filter/effect tool families and their menu invocation paths, remaining document/navigation tools, then command-to-menu parity. Full audit is still in progress.


## Filters, effects, Navigator, Zoom, and Rotate View — 2026-12-21

Branch: `pixo-dev`
Scope: source and test-inventory inspection. No tests, build, CI, APK, or physical-device run was performed.

### Filter dialogs and preview pipeline
Files inspected:
- `crates/ui-egui/src/dialogs/filter_dialog.rs`
- `filter_dialog/tests.rs`
- `filter_preview_ui.rs`
- `filter_preview_worker.rs`
- `smart_filter_dialog.rs` and `smart_filter_dialog/tests.rs`

Findings:
- Generic filter dialogs are generated from engine command parameter specifications, rather than maintaining an unrelated parameter UI for every filter. The preview path is documented to execute the same engine command against a downsampled proxy, scaling pixel-sized parameters by the proxy factor.
- The parser handles ranges with units, choice/bool/int/text/document/grid/JSON/colour parameters, and ignores the layer routing field. Tests explicitly cover range bounds with units, Lens Flare centre ranges, installed profile filtering, random seed bounds, source labels and indexed-matte colour conversion.
- The in-dialog preview has a separate view state with bounded zoom, pan and click-to-centre behavior, press-and-hold comparison to the original, and cache keys that include document/command/preview identity. The preview worker runs off the UI thread, permits one active native preview, avoids queuing every slider intermediate, and cancels stale work after the request settles. It also discards previews when dialogs close.
- Smart Filter blending dialogs capture a filter snapshot and weak document-allocation guard. Validation rejects stale document/filter targets, including a document reopened with the same document ID. Blend mode and percentage opacity are applied to the specific filter, with tests for undo/redo and dialog preview behavior.
- These source tests are present but were not executed.

### Engine filters and effect compositor
Files inspected:
- `crates/engine/src/cmd/smart_cmds/filters.rs`
- `smart_cmds/rendering.rs`
- `crates/algo/src/denoise.rs`
- `noise.rs`, `distort.rs`, `distort2.rs`
- `crates/compose/src/effects.rs` and `effects/tests.rs`
- `crates/engine/src/cmd/render_cmds.rs`

Findings:
- Smart filter commands append filters to Smart Objects, preserve selection as a filter mask when appropriate, and rerender through cancellation-aware job contexts. Editing a filter stack is routed through a job path so lengthy rerenders can expose progress/cancellation instead of requiring the dialog to synchronously recompute the full stack.
- Smart filter blending accounts for alpha-coverage changes in non-Normal modes; the renderer distinguishes alpha-preserving filters from filters that change coverage, such as blur. The source includes caching for source images and filter-stack stages.
- Algorithm modules include edge-preserving Reduce Noise, noise generation, geometric distortions and remapping operations. The inspected distortion source includes bounded wave-generator settings and displacement-map sampling; algorithm behavior still needs execution and visual comparison against reference images.
- Layer effects have a documented compositing order and include shadows, glows, bevel/emboss, overlays, satin and strokes. Geometry helpers include distance fields and exact outer stroke distance handling; tests cover Euclidean distance transforms, blur mass preservation, gradient geometry, effect gradient sampling and chamfer behavior.
- Procedural render commands include Flame, Picture Frame and Tree, with normalized parameters and bounded/typed input conversion. The full registry of all filter IDs and their UI/menu reachability was not exhaustively enumerated in this slice.

### Navigator, Zoom, and Rotate View
Files inspected:
- `crates/ui-egui/src/panels/navigator.rs`
- `crates/ui-egui/src/canvas/navigator.rs`
- `crates/ui-egui/src/canvas/rotate_view.rs` and tests
- `crates/ui-egui/src/menus/view_cmds.rs` and tests
- `crates/ui-egui/src/tools/zoom_tool.rs` and tests

Findings:
- Navigator renders a document overview, supports click/drag to reposition the viewport, and command-drag to zoom to a selected rectangle. Wheel/pinch zoom is handled separately from canvas wheel behavior. Its preview can use the GPU canvas texture; the CPU thumbnail is used as fallback, and stale/dragging/adjustment previews have explicit cache/settling behavior.
- Zoom supports pointer-anchored scrubby zoom and rectangle zoom, with zoom levels clamped to document bounds. The inspected tests cover continuous monotonic zoom, anchoring, click stepping, animated-zoom preferences, and no document-history mutation for view-only zoom.
- Rotate View changes the camera rather than document pixels. It supports pointer drag, 15-degree Shift snapping, reset, flipped-view direction correction, trackpad rotation, and preference-gated touch twist. Tests cover hostile/non-finite angle handling, snapping, command parameter validation, trackpad event handling and touch-gesture preference behavior.
- View menu state includes show/hide overlays, snap targets, extras, horizontal flip, pixel aspect correction, screen modes and document arrangement. The inspected tests cover malformed toggle input rejection and platform-dependent command enablement.
- Source-level tests exist but were not run; this pass does not establish GPU behavior or touch-device ergonomics in practice.

### Remaining checks
- Enumerate every registered `filter.*` command and reconcile it against dialog generation, preview support, menu placement and engine registration; verify unsupported parameter shapes are surfaced rather than silently omitted.
- Run filter dialog/parser/worker, smart filter, algorithm and effect-compositor suites. Compare previews with committed full-resolution results for representative blur, sharpen, denoise, noise, distort, render and layer-style cases.
- Measure proxy/texture/stack-cache memory and cancellation responsiveness on large manga documents and low-memory Android hardware.
- Verify Navigator GPU fallback and cache invalidation across edits, masks, channels, adjustment previews, document switches and GPU loss; validate touch drag targets.
- Trace Hand/Pan and canvas navigation gestures, including spacebar handoff, pinch, rotate, scroll, rulers and zoom, through the actual phone layout.
- Full menu-command parity and remaining file/document tool audits are still outstanding. No behavioral code change was justified by this source-only review; no tests/build/CI/APK/device checks were performed.


## File I/O, document open/save/export, clipboard and drag-and-drop — 2026-12-21

Branch: `pixo-dev`. This pass inspected source and existing test inventory; it did not execute tests, builds, CI, APK installation or device checks.

### Open/import and document lifecycle
Inspected:
- `crates/engine/src/cmd/file_cmds.rs`
- `crates/engine/src/cmd/file_cmds/open.rs`
- `crates/engine/src/cmd/file_cmds/save.rs`
- `crates/engine/src/cmd/file_cmds/export.rs`
- `crates/engine/src/cmd/file_cmds/paths.rs`
- `crates/ui-egui/src/app/files.rs`
- `crates/ui-egui/src/file_open.rs`
- `crates/ui-egui/src/file_dialog.rs`

Findings:
- File command routing covers Open/Open As, Revert, Close All/Others, Save a Copy, Place Embedded/Linked, File Info, batch/automation, Load Files into Stack, and layer exports. Native filesystem commands are explicitly unavailable on wasm; byte-based open/place paths remain available.
- The shared import path performs an allocation checkpoint, delegates format dispatch to `photocraft_io::import_for_open`, maps I/O errors, and refuses preview-only imports outside the interactive Open warning path. PSD/PSB recovery warnings and source-read-only provenance are explicitly tracked.
- Revert reloads the saved source and replaces document content as a history edit while preserving document identity and tab name; saved revision is updated after reload.
- Open Recent is preference-backed, de-duplicated, capped to 100, and invalidates thumbnail-cache entries on add/remove/eviction/clear.
- File dialogs are asynchronous and non-blocking, with one pending dialog at a time and distinct desktop path, web byte-content, save-target and unavailable replies.
- File reads are bounded through the format crate. Writes use atomic temp-file/fsync/rename semantics so a failed save does not overwrite the prior file.

### Save/export and supported formats
- Save options explicitly model JPEG quality/format, TIFF layers/compression/transparency/pyramid, Targa/DPX depth, DDS compression/mipmaps, PSD previews/merged compatibility image, and optional full-size .pcraft composite.
- Layer export writes one top-level layer per file, reports skipped layers with reasons, and shares its byte-writing implementation with automation to avoid divergent output behavior.
- The IO crate documents PSD/PSB import/export with retained unmodelled tagged blocks, layered TIFF, ORA import/export, PDN import, KRA/KRZ import, XCF read-only import, Affinity import (including preview-only fallback), camera RAW development, and codec-backed flat formats. Flat exports necessarily lose document structures and should be treated differently from layered formats.
- Export As UI exposes PNG, JPG, WebP, TIFF, TGA, ICO and JPEG XL in the inspected dialog source, with validated remembered settings. This is a UI inventory, not proof every encoder is available on every target or every format round-trips losslessly.

### Clipboard and drag/drop
- OS SVG clipboard import retains original SVG bytes plus a raster mirror; failed reads/imports leave the previous clipboard intact. SVG clipboard paste supports explicit pixel/path/shape modes with validation of destination type, channel/mask targeting, coordinates, size and editable-path constraints.
- Window file drops distinguish canvas (place as layer), tab strip (open tabs) and elsewhere (normal open). Canvas drops retain the destination document identity and queue pending placements; browser byte drops have explicit queue-count and total-byte bounds.
- Place operations support background jobs. Existing tests cover equivalence between background and inline placement at multiple bit depths, linked-source retention, byte-based dropped files, cancellation without document mutation, and refusal/discard behavior when the destination changes while a job runs.
- The inspected clipboard and drop paths contain explicit guards for stale state and memory pressure; practical OS clipboard interoperability and multi-file touch workflows still require runtime checks.

### Remaining verification
- Inspect the complete save/open UI callback paths and platform-specific picker implementations, including Android SAF/content URI behavior and Android activity intent delivery.
- Run file command, save identity, PSD open/recovery, export dialog, clipboard, file dialog, drop queue and place-job tests.
- Exercise save/reopen and round trips for PSD/PSB, layered TIFF, ORA, .pcraft, PNG/JPEG/WebP/JXL, and document features that may be flattened or retained only as tagged blocks.
- Validate linked Smart Object relinking/missing-source behavior, overwrite/collision handling, atomic-write failure recovery, large-file memory admission, and export cancellation/progress.
- Verify Android file picker, share/open intents, content URI permissions, external storage access, clipboard and drag/drop on real devices; source inspection alone does not establish Android runtime support.
- Hand/Pan and remaining canvas gesture routing plus exhaustive menu-command parity remain outstanding.

No reproducible defect was established in this source-only pass, so no behavioral code change was made. Tests and runtime checks remain unexecuted; the full audit is still in progress.


## Hand/Pan, touch navigation and Android picker follow-up — 2026-12-26

Branch: `pixo-dev`. This is a source audit only; no tests, Android build, CI run, APK install or physical-device interaction was performed.

### Hand/Pan and navigation source reviewed
Inspected:
- `crates/ui-egui/src/canvas/drag.rs`
- `crates/ui-egui/src/canvas/gesture.rs`
- `crates/ui-egui/src/canvas/tool_input.rs`
- `crates/ui-egui/src/canvas/wheel_nav.rs`
- `crates/ui-egui/src/canvas/rotate_view.rs`
- `crates/ui-egui/src/canvas/zoom_hold.rs`
- `crates/ui-egui/src/canvas/scroll_all_windows.rs`
- `crates/ui-egui/src/canvas/tool_cursor/hand.rs`
- `crates/ui-egui/src/canvas/canvas_tool_menu/hand_menu_entries_tests.rs`
- `crates/ui-egui/src/input/touch_twins.rs`

Findings:
- Hand tool menu intentionally exposes Fit on Screen, 100%, 200% and Print Size; tests assert the exact menu and that zoom menu remains unchanged, and these view actions do not add document history.
- Hand cursor has separate open/closed hand shapes; platform-specific cursor mapping is documented.
- Hand's Scroll All Windows behavior is isolated in `scroll_all_windows.rs`, including Shift override, per-view zoom/rotation preservation, overscroll clamping and glide choice. Extensive unit tests exist for main view, document windows, floating/docked views and dialog overlay cases.
- Wheel navigation distinguishes pan, continuous zoom and snap zoom; supports trackpad pinch with preference gating, Windows precision touchpad compatibility, animated zoom and finite-input checks.
- Rotate View is camera-only, handles trackpad Rotate events and optionally touch multi-gesture rotation when gestures are enabled. Zoom hold has frame-rate-independent behavior and pointer anchoring.
- Gesture state stores document-space points, modifiers, selection movement mode and document ownership; stale vector gestures are cancelled rather than committed against another target.
- Browser pointer/touch duplicate events are filtered by `touch_twins`; tests cover repeated taps and quick double taps.
- These tests establish intended source behavior only; Android touch hardware, palm rejection, stylus pressure/tilt, multi-touch interactions, narrow-device hit targets, frame pacing and low-memory performance remain unverified.

### Android open/save and SAF follow-up
Inspected:
- `android/app/src/main/java/IA/photodroid/PhotoCraftActivity.java`
- `android/app/src/main/java/IA/photodroid/PointerInputDispatch.java`
- `apps/photocraft-android/src/intake.rs`
- `apps/photocraft-android/src/platform.rs`
- `apps/photocraft-android/src/protocol.rs`
- `apps/photocraft-android/src/shell.rs`
- `android/tests/pointer_input_dispatch_test.sh`
- `android/tests/user_folders_test.sh`

Findings:
- Android uses Storage Access Framework `ACTION_OPEN_DOCUMENT`, `ACTION_CREATE_DOCUMENT` and `ACTION_OPEN_DOCUMENT_TREE`; Save As retains a URI grant and returns a document-scoped virtual save target to the Rust exporter.
- The picker bridge can pass a file descriptor or copy provider content to app cache; the Rust intake reader runs off the UI thread and attempts a bounded up-front allocation from the provider size hint.
- User folder access is scoped to the PhotoDroid folder through a persisted SAF tree grant; the inspected comments explicitly avoid broad all-files permission.
- NativeActivity pointer dispatch requests unbuffered pointer events on attached API 30+ decor views. Existing host scripts test the pointer-dispatch policy and user-folder path policy, but are not device simulations.
- Android shell selects phone layout and applies window insets; this is not proof every panel/dialog is usable on small screens.

### Outstanding items before the checklist can be closed
- Trace Android incoming share/open intents and lifecycle restoration, not just the in-app picker callbacks.
- Run the two Android host policy scripts and relevant Rust test suites; record actual results.
- Inspect complete Hand pointer routing and flick/glide panning implementation, then exercise on a touch device.
- Run the menu parity generator and reconcile every catalog item against live handlers/engine commands; inventory numbers alone are not completion.
- Finish remaining unreviewed tool families and filter command registration/preview/commit parity.
- Run Android build workflow, retrieve APK artifact, install and test on a real device; measure memory/performance on constrained hardware.

No verified behavioral defect was established in this pass, so no runtime behavior was changed. The audit and verification checklist remains open.


## AI foundation and validation reactivation — 2026-12-28

### AI source audit

Inspected:
- `crates/ai/src/lib.rs`
- `crates/ai/Cargo.toml`
- `docs/pixo/AI_MODEL_CATALOG.md`
- `docs/pixo/AI_MODEL_STRATEGY.md`
- `crates/algo/src/inpaint.rs`
- `crates/algo/src/segment.rs`
- Android manifest, Gradle configuration, Android Rust crate entry point and platform services.

Confirmed:
- `photocraft-ai` is a runtime-independent foundation crate and is already a workspace member.
- Model metadata/lifecycle, backend selection, U²-Netp preprocessing, saliency-mask resize/application, and overlap tile planning exist with unit tests.
- U²-Netp manifest pins source URL, expected byte length, SHA-256, license and attribution; model weights are not bundled in the APK.
- Classical segmentation and content-aware inpainting are present in `photocraft-algo`, but neither is neural inference.
- Android currently has no ONNX Runtime/LiteRT dependency, no native inference session adapter, no model download/checksum installer, and no UI-to-AI command bridge. The Android app crate does not yet depend on `photocraft-ai`.
- Therefore no neural AI feature is currently usable in the editor. The existing U²-Netp preprocessing code is not proof of inference integration.

### AI integration status and safe order

1. Keep AI optional and lazy; do not load model weights at startup.
2. Add a verified model-package installer (temporary file, byte-length and SHA-256 checks, atomic promotion, cancellation and deletion).
3. Implement and benchmark a real Android inference adapter for the chosen runtime/ABI before selecting it as supported.
4. Connect U²-Netp output to a previewable non-destructive mask/new layer; preserve source RGB and document history.
5. Add neural inpainting and super-resolution only after independently validating licensed model artifacts, tensor contracts, operator support and low-memory behavior.
6. Gate every AI action on installed model + working runtime; otherwise leave the manual tools available and explain why AI is unavailable.

No inference adapter or model installer was added in this source-only pass. Do not mark AI as integrated or release-ready.

### CI and APK validation

- The Android workflow previously had `if: false` on host tests, UI tests and APK build, so pull-request runs were intentionally skipped.
- Removed those three job-level disables. The workflow now schedules host tests (including `cargo test -p photocraft-ai`), focused UI tests, Android native build and debug/release APK packaging according to available signing secrets.
- Workflow execution is still pending; no test, build or APK result is claimed here.
- Real-device testing and performance/memory measurements remain outstanding.
