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
