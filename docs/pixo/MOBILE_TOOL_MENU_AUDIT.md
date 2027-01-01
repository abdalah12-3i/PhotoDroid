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

The Photoshop-style catalogue currently contains 805 source rows (including separators and possible repeated command IDs). The current catalogue has 666 non-separator rows and 665 unique command IDs; neither count is a measure of working commands.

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


## Toolbar inventory — source review

The toolbar source initially declared 69 tool entries; Selection Brush and Adjustment Brush have since been added, bringing the current Tool::ALL inventory to 71 entries across five visual sections and flyout groups. The entries below are the full current `TOOL_SECTIONS` inventory; this is a source inventory, not a claim that every gesture has been tested on a phone.

| Flyout group | Tools |
|---|---|
| Move | Move, Artboard |
| Marquee | Rectangular Marquee, Elliptical Marquee, Single Row Marquee, Single Column Marquee |
| Lasso | Lasso, Polygonal Lasso, Magnetic Lasso |
| Selection | Object Selection, Quick Selection, Selection Brush, Magic Wand |
| Crop and slices | Crop, Perspective Crop, Slice, Slice Select |
| Frame | Frame |
| Sampling | Eyedropper, Color Sampler, Ruler, Note, Count |
| Healing and retouching | Spot Healing, Remove, Healing, Patch, Content-Aware Move, Red Eye |
| Brush | Brush, Pencil, Color Replacement, Mixer Brush |
| Clone | Clone Stamp, Pattern Stamp |
| History | History Brush, Art History Brush |
| Eraser | Eraser, Background Eraser, Magic Eraser |
| Fill | Gradient, Paint Bucket |
| Blur and smudge | Blur, Sharpen, Smudge |
| Tone | Dodge, Burn, Sponge |
| Adjustment | Adjustment Brush |
| Pen and anchors | Pen, Freeform Pen, Curvature Pen, Add Anchor Point, Delete Anchor Point, Convert Point |
| Type | Type, Vertical Type, Vertical Type Mask, Horizontal Type Mask |
| Path selection | Path Selection, Direct Selection |
| Shapes | Rectangle, Ellipse, Triangle, Polygon, Star, Line, Custom Shape |
| Navigation | Hand, Rotate View, Zoom |

The source also provides:
- A configurable one- or two-column toolbar width.
- Tool flyouts that show the current/last-used tool in each slot.
- Alt-click cycling and Shift+letter cycling for grouped tools.
- Edit Toolbar support to hide selected tools.
- An engine/UI consistency test requiring every `Tool::ALL` entry to have a unique live shortcut row and requiring the engine tool table to match the UI tool table.

## Tool option state found in source

Adjustment Brush options are now persisted independently from the pixel Brush: adjustment kind, size, hardness, opacity and mask erase mode. Numerical adjustment parameters are edited on the resulting adjustment layer through Properties.

The per-tool options state includes, among others:
- Selection: tolerance, contiguous, anti-alias, feather, marquee and slice sizing modes.
- Object selection: Object Finder.
- Remove/retouch: create-new-layer and apply-after-each-stroke settings.
- Gradient/fill: style, reverse, dither, classic/live mode, blend mode, opacity and pattern fill.
- Clone/healing: aligned sampling, sample source, spot-healing type, patch mode/structure/colour, content-aware move mode/structure/colour.
- Tone/paint: exposure, tone range, protect tones, strength, protect detail, finger painting.
- Pen/path/shapes: vector mode, path operations, curve fit, auto add/delete, shape mode/fill/stroke, gradients, polygon sides, star points/ratio and arrowheads.
- Type: font family/style/size, anti-aliasing, alignment, direction, and style defaults including OpenType/variable-font overrides.
- Move/transform: auto-select target, transform controls and hover-bound options.

This confirms that substantial option state exists. It does not prove every field is visible in the options bar, that every value reaches the correct command, or that touch interaction works. The next source pass must trace each option widget to the gesture/command that consumes it, and compare the option bar/flyout against the relevant Photoshop tool.

## Important distinction for the user-facing product

A tool may exist in `Tool::ALL`, appear in a flyout, and have persisted option state while still having a broken or incomplete canvas gesture. Conversely, a menu entry may be live but disabled because the current document/layer/selection does not meet its enable rule. Completion requires tracing and exercising the entire path:

`toolbar selection → options UI → pointer/touch gesture → command dispatch → document mutation → preview/history → save/export`.

No claim of end-to-end functionality should be made until this path is tested.


## Selection Brush implementation progress — 2026-12-20

**Source implemented (not yet test-run or device-verified):**
- Added the distinct `Tool::SelectionBrush` enum entry and included it in `Tool::ALL` and the Selection flyout.
- Added persisted per-tool size, hardness and opacity settings, with options-bar controls.
- Routed pointer input through a dedicated non-paint gesture path; it bypasses paint-layer rasterization and paint-target checks.
- Added a blue drag preview using the same soft-disk coverage model as the engine command, including pressure, hardness and opacity; authored a regression test for those settings.
- Updated the cursor outline to use the Selection Brush's independent size setting.
- Added the engine command `select.brush`, which rasterizes pressure-aware grayscale coverage and combines it with the current selection (replace/add/subtract/intersect).
- Added engine regression tests for selection coverage, combine modes, undo and invalid parameters.
- Added raster area and cumulative segment-work limits to bound memory and CPU use on mobile devices.

**Still incomplete:** the preview uses the same mathematical coverage model at a downscaled display resolution, so pixel-exact edge parity is not guaranteed; UI/engine integration tests, narrow-screen behavior, and device verification remain.

## Adjustment Brush implementation progress — 2026-12-20

**Source implemented (not yet test-run or device-verified):**
- Added the distinct `Tool::AdjustmentBrush` entry, toolbar slot, persisted adjustment kind/size/hardness/opacity/flow/erase options, and dedicated pointer gesture/command path.
- Added `adjustment.brush`: it creates an adjustment layer with a hidden mask when needed, paints into that mask, reuses a matching active adjustment layer, and preserves Properties-panel edits between strokes.
- Added an **Edit Adjustment…** action to the options bar to open the Properties panel for the active adjustment layer.
- Added a separately persisted Flow control; the gesture command and preview both consume it, independently of the pixel Brush.
- Changed the violet drag preview to use the pressure-aware dab renderer with the same size, hardness and opacity values used by the committed mask stroke; authored a regression test for soft-edge and opacity coverage.

**Still incomplete:** first-layer creation and its first stroke are grouped into one undo step in source; an Undo/Redo regression test is authored but not run; richer mask operations/refinement, complete UI/engine integration coverage, narrow-screen review, test execution and device verification remain. No tests, builds, APKs or device checks have been run.


## Smart Object deep review — 2026-12-20

A second source pass inspected the Open as Smart Object command, its engine tests, and the Layer > Smart Objects menu tests.

### Confirmed in source
- Open as Smart Object decodes the chosen file on the import job, flattens its rendered appearance into the smart-object preview, and embeds the original file bytes as the editable source.
- The new document inherits source dimensions, resolution, colour mode, bit depth, ICC profile, colour table, and duotone metadata where present.
- The new document is untitled (Save therefore asks for a destination), starts with one embedded Smart Object layer, and has a single initial history state named “Open As Smart Object”.
- The open flow can hold the document while damaged-file or colour-profile prompts are resolved.
- The menu test fixes the Smart Objects submenu order and labels, checks platform-specific “Reveal” wording, and verifies that Embed All Linked is disabled without linked content and enabled after a linked Smart Object is created.
- The menu test also confirms legacy Smart Object warp rows are absent from that submenu while the corresponding Edit-menu commands remain registered.

### Existing test source (not executed)
- PNG import, original-byte embedding, visible rendered pixels, and metadata preservation for a 16-bit PSD.
- Initial snapshot/history state, unique document naming, reopening after documents close, multi-file opening, ordinary Open remaining distinct, and invalid/missing-file error handling.
- Smart Objects submenu row order, labels, platform reveal label, and linked-object enable state.

### Still not established
- No tests were run and no Android device interaction was performed.
- Source review here does not establish end-to-end reliability for Edit Contents, relink/replace, update modified content, missing linked paths, linked-file movement, export contents, transform/warp preservation, PSD round-trip fidelity, or multi-document undo/redo.
- The “Open as Smart Object” path reviewed here specifically creates an **embedded** object. It must not be described as proof that linked placement and relinking are complete.

The next Smart Object implementation pass should target one of those unverified workflows only after tracing its command, UI invocation, file-picker contract, error handling, and history behavior together. Keep the evidence labels above: source reviewed / test exists / test run / device verified.


## Vector-mask parameter validation follow-up — 2026-12-20

- `layer.vectorMask.edit` now rejects non-boolean values for `enabled`, `linked`, and `invert` instead of silently treating malformed values as absent.
- Added engine regression-test source covering null, numeric, string, and array values for each toggle, asserting that rejected input leaves the document and history unchanged.
- This closes a narrow command-contract gap found during mask review; it does not add new mask modes or prove UI/engine runtime integration.
- Tests remain authored but unrun. No build, CI, APK, or device verification was performed.


## Vector-mask Properties controls — 2026-12-20

- The targeted Vector Mask Properties section now exposes Enable Mask, Link Mask, and Invert Mask controls in addition to Density and Feather.
- Enable and Link write explicit boolean values through `layer.vectorMask.edit`; Invert invokes the engine's inversion operation. Errors are surfaced through the normal status channel.
- Added UI regression-test source that checks all three controls are present and verifies each dispatch updates the selected vector mask.
- This extends the vector-mask editing surface; it does not imply advanced Select and Mask refinement or pixel-mask vector conversion is complete.
- Tests have not been run. No build, CI, APK, or device verification was performed.


## Pixel-mask Properties enable control — 2026-12-20

- The targeted pixel-mask Properties section now includes an Enable Mask toggle beside Density and Feather. It dispatches the existing `layer.layerMask.enabled` command with the active document and explicit layer ID; the layer thumbnail's Shift-click path remains available.
- Added UI regression-test source for disabling and re-enabling the targeted pixel mask from Properties.
- Pixel-mask linking remains represented by the chain control beside its thumbnail in the Layers panel; it was not duplicated in Properties.
- Test source has not been run. No build, CI, APK, or device verification was performed.


## Select and Mask remembered-settings validation — 2026-12-20

- `SmOpts::apply` now requires an object and validates supplied boolean, numeric, view, opacity, overlay-color, indication, and output fields instead of silently ignoring malformed types or clamping out-of-range values.
- Validation is atomic: values are applied to a clone and committed only after every supplied field passes, so a bad later field cannot leave earlier settings partially changed.
- Added test source for malformed types/ranges, unchanged state after rejection, and valid boundary values.
- This is settings-contract hardening only. It does not implement the disabled Refine Hair / Object Aware model features noted in the workspace source.
- Tests have not been run. No build, CI, APK, or device verification was performed.


## Color Range command-parameter validation — 2026-12-20

- The `select.colorRange` engine boundary now rejects malformed Boolean fields (`invert`, `detectFaces`, `sampleAllLayers`, `localized`) instead of silently treating them as false.
- Explicit selection-combine modes must be one of `replace`, `add`, `subtract`, or `intersect`; unknown or non-string values are rejected rather than falling back to Replace.
- Fuzziness and localized Range values are checked for finite values within the dialog's supported limits. Eyedropper point collections are type-checked and capped at 10,000 entries before further processing.
- Added engine test source for malformed values, no-history/no-selection-change on rejection, and supported boundary values.
- This does not constitute full Color Range parity or device validation. Tests have not been run; no build, CI, APK, or device verification was performed.


## Selection combine-mode validation — 2026-12-20

- Added a shared checked parser for explicit selection-combine modes. Magic Wand, Selection Brush, Color Range, and polygon selection commands now reject non-string or unknown `mode` values instead of silently falling back to Replace.
- Omitted `mode` still preserves the existing Replace default.
- This is command-parameter hardening, not a claim that every selection tool is feature-complete. Test sources have not been run; no build, CI, APK, or device verification was performed.


## Selection Brush combine-mode application fix — 2026-12-20

- Fixed the Selection Brush command to pass the already-validated `selection_mode` into `combine_band` instead of reparsing the raw parameters through the permissive legacy helper.
- Added regression-test source for Add preserving the previous selection while adding the stroke, Replace replacing the previous selection, and malformed modes leaving both history and selection unchanged.
- The fix addresses a gap between validation and execution; it does not establish runtime correctness until the tests are run. No tests, build, CI, APK, or device verification were performed.


## Polygonal Lasso combine-mode application fix — 2026-12-20

- Fixed the non-feathered polygon-selection path to apply the checked `selection_mode` value, matching the feathered path. It no longer reparses raw parameters through the permissive legacy helper after validation.
- Added regression-test source for Add preserving the prior selection while including the polygon, and for invalid modes leaving selection and history unchanged.
- This closes a second validation/application mismatch in selection tools. Tests remain authored but unrun; no build, CI, APK, or device verification was performed.


## Lasso point-input validation — 2026-12-20

- The Lasso/Polygonal Lasso command now requires an explicit points array containing 3–10,000 samples. Every sample must be an array with numeric x/y coordinates; malformed points are rejected instead of silently filtered out and potentially changing the drawn polygon.
- Coordinates must be finite and remain within the engine's ±1,000,000 coordinate limit before conversion to the internal float representation.
- Added test source for malformed point shapes, missing/non-numeric coordinates, out-of-range coordinates, too few points, unchanged selection/history on rejection, and a valid polygon input.
- This hardens the command input boundary; it does not validate every Lasso option or establish pointer/UI behavior. Tests remain unrun; no build, CI, APK, or device verification was performed.


## Lasso option-type validation — 2026-12-20

- Polygon selection now rejects non-boolean `antiAlias` values and non-numeric `feather` values instead of silently substituting defaults. The Lasso command also rejects a non-boolean `polygonal` flag.
- Added test source covering malformed option types and asserting no history/document mutation on rejection.
- Numeric Feather values still use the existing 0–1000 range guard. This does not claim full Lasso option parity. Tests remain unrun; no build, CI, APK, or device verification was performed.


### Selection Brush pressure parameter validation

- Explicit pressure values in both supported point forms (`[x, y, pressure]` and `{x, y, pressure}`) must now be numeric. Omitted pressure retains the documented default of `1.0`.
- Previously, malformed explicit pressure values silently fell back to full pressure, which could turn an invalid input into a stronger-than-intended selection stroke.
- Added regression test source for string and null pressure values in both point forms, asserting rejection without history or selection mutation.
- This is command-boundary validation only; it does not change pressure clamping or prove pointer/UI integration.
- Tests have been authored but not run.


### Magic Wand command parameter validation

- Explicit `x` and `y` coordinates must be numeric, finite, and within ±1,000,000; omitted coordinates retain the origin default.
- Explicit `tolerance` must be numeric, finite, and within the command's documented 0..255 range.
- `contiguous`, `antiAlias`, and `sampleAllLayers` must be booleans when supplied; omitted values retain their documented defaults.
- Added test source for malformed types, nulls, out-of-range coordinates/tolerance, and both tolerance boundaries. Invalid inputs are asserted to leave selection history and selection state unchanged.
- This hardens the engine command boundary. It does not validate the complete UI gesture path or establish device behavior. Tests have been authored but not run.


### Magic Wand, Grow, and Similar parameter validation

- Magic Wand now validates explicit coordinates as numeric, finite, and within ±1,000,000; tolerance as numeric, finite, and 0..255; and `contiguous`, `antiAlias`, and `sampleAllLayers` as booleans.
- Grow and Similar now validate explicit tolerance as numeric, finite, and 0..255, and `sampleAllLayers` as boolean. Omitted values keep their existing defaults.
- Added test source for malformed inputs, no-history/no-selection-mutation behavior, and documented tolerance boundaries. Magic Wand tests are registered in a dedicated module; Grow/Similar tests are added to the existing selection command tests.
- These changes harden command parameter handling only. They do not prove UI gesture integration, algorithmic parity with Photoshop, or device behavior. Tests have been authored but not run.


### Selection-tool parameter integrity pass — 2026-12-20

This pass covers the selection families together at the command boundary. It is source work and authored regression coverage only; no test, build, CI, APK or Android device run was performed.

#### Source changes

- **Quick Selection:** point samples must now be a non-empty list of finite, bounded `[x, y]` pairs (maximum 100,000); malformed samples are rejected instead of silently discarded. Size, combine mode, Enhance Edge and Sample All Layers are type/range checked before the selection job starts.
- **Object Selection:** explicit point and rectangle payloads are validated strictly. Rectangles require exactly four finite numeric values; negative width/height remain supported and are normalized. Point coordinates are bounded. Combine mode and Sample All Layers are validated for both point and rectangle paths.
- **Select Subject:** combine mode and Sample All Layers are checked before cache lookup or segmentation.
- **Focus Area:** range/noise are finite and within 0..1; Sample All Layers and combine mode are strict booleans/enums rather than permissive defaults.
- **Select Sky:** threshold/softness are finite and within 0..100; Sample All Layers and combine mode are validated.
- **Isolate Layers:** an explicitly supplied `on` must be boolean; malformed values no longer silently toggle the filter.
- **Transform Selection:** explicit frames, quadrilaterals, matrices, affine parameters and interpolation names are validated before mutation. Invalid numeric types, non-finite/out-of-range coordinates, malformed matrix/quad shapes, unsupported interpolation labels and invalid frame dimensions are refused. Existing documented bicubic aliases and negative scale semantics remain supported.

#### Regression source added

- **Select and Mask / Refine Edge:** radius, smart-radius, smooth, feather, contrast, shift-edge, decontamination, amount, output, target and Sample All Layers now reject malformed types and out-of-range values at the command boundary. A regression test covers the malformed option families and confirms no document/history mutation.

- Smart-selection tests exercise malformed Quick Selection points/options, malformed Object Selection point/rect/mode/sample flags, malformed Subject and Focus Area options, and confirm rejected requests leave document/history unchanged.
- Boundary tests cover Quick Selection's minimum brush size, the documented `new` alias, negative Object Selection rectangles and Focus Area range/noise endpoints.
- Select-extra tests cover invalid Sky/Isolate Layers options and malformed Transform Selection frames, matrices, quads, affine values and interpolation, checking document/history atomicity.

#### Existing selection coverage reviewed

- Marquee UI source already has focused regression suites for rectangular/elliptical marquee modifiers, fixed-size selection, square constraints, one-row/one-column marquee movement and touch/pointer interactions.
- Lasso/Polygonal Lasso, Selection Brush, Magic Wand, Color Range, Grow/Similar, Select and Mask, channels/save-load selection and Transform Selection have existing source tests and prior validation work recorded above.
- The UI suites are source evidence, not proof that every tool/option combination is correct on Android. This pass did not add new marquee gesture behavior or claim full parity.

#### Remaining verification and implementation boundary

- No tests were run. All new tests are authored source only; compilation is not confirmed.
- No build, CI, APK or device verification was performed.
- The command-level validation pass does not complete Photoshop-only AI/object-aware/refine-hair services or prove every toolbar gesture, keyboard modifier, options-bar control and menu command works end-to-end.
- Next selection review should inspect remaining menu commands and UI-to-engine wiring as a matrix, then defer execution/device checks until the project-wide feature audit release gate is lifted.


### Selection options-bar dispatch correction — 2026-12-20

A source-level UI routing review found that `selection_specific_options()` already contained dedicated controls for Selection Brush and Adjustment Brush, but `is_selection_options_tool()` did not include either tool. As a result, the normal options-bar dispatcher could bypass those controls and fall through to the generic branch. This was a real dispatch omission, not merely a missing label.

- Added `Tool::SelectionBrush` and `Tool::AdjustmentBrush` to the options-bar dispatch predicate so their existing dedicated controls are reachable through the normal desktop/mobile options strip.
- Expanded the cross-theme options-bar regression inventory to include Quick Selection, Object Selection, Selection Brush and Adjustment Brush, in addition to the existing marquee/lasso tools.
- Object Selection and Quick Selection retain their existing dedicated `retouch_ui::options_bar` path; the added inventory checks that those controls remain present across themes.
- Regression source was authored but not run. No compile, test, build, CI, APK or Android-device verification was performed.

## Object Selection combine-mode correction — 2026-12-20

A source pass found that Object Selection was inconsistent with the other selection tools:

- Its options bar exposed Object Finder and Sample All Layers but omitted New / Add / Subtract / Intersect.
- The shared selection-mode resolver explicitly ignored the toolbar mode for Object Selection, so an Intersect selection could not be chosen there.
- Object Finder clicks and rectangle drags had separate hand-written modifier mappings; rectangle drags did not support Intersect.
- When Object Finder was disabled, a click fell back to a Quick Selection dab that hard-coded Add (or Alt+Subtract), ignoring the toolbar's selected mode.

**Source correction committed:**
- Added the four shared combine-mode controls to the Object Selection options bar.
- Unified Object Selection with the shared resolver used by Quick Selection and the other selection tools. Shift, Alt, and Shift+Alt remain modifier overrides.
- Routed Object Finder clicks, rectangle selections, and the Quick Selection fallback dab through the same effective mode.
- Updated the cursor badge expectations so Object Selection reflects the toolbar's chosen mode.

**Regression-test source added/updated (not executed):**
- Object Selection options-bar control visibility.
- All four toolbar modes for the no-Finder click fallback.
- Shift+Alt intersection override when a selection already exists.
- Intersect mode for rectangle selection and Object Finder click.
- Shared cursor badge coverage for New/Add/Subtract/Intersect.

This is a focused parity correction, not a claim that Object Selection's segmentation quality, Object Finder hover detection, or all selection-tool gestures are fully verified. Tests remain authored but unrun; no build, CI, APK, or device verification was performed.

## Select Subject option propagation — 2026-12-20

A follow-up trace found that the Select Subject buttons in Magic Wand, Quick Selection and Object Selection invoked `select.subject` with an empty parameter object. As a result, the engine's supported `mode` and `sampleAllLayers` parameters were not receiving the current toolbar mode or each tool's own Sample All Layers checkbox.

**Source correction committed:**
- Added one shared Select Subject action that resolves the active tool's current New/Add/Subtract/Intersect mode and passes its per-tool Sample All Layers value.
- Routed all three Select Subject buttons through that action.
- Kept the existing empty-result status feedback.

**Regression-test source added (not executed):**
- Verifies all three selection tools pass the selected Subtract mode and `sampleAllLayers: true` to `select.subject`.

This corrects option propagation only; segmentation quality and real-image selection accuracy still require runtime and device verification.

## Selection tools batch review — 2026-12-20

The selection-tool pass traced the toolbar/options path, canvas pointer path, command dispatch, engine command, and the source tests for the following families:

| Tool family | UI / gesture path reviewed | Engine path reviewed |
|---|---|---|
| Rectangular / Elliptical Marquee | Options, fixed-size/style controls, drag preview, click-to-deselect and selection movement | `select.rect` |
| Single Row / Single Column Marquee | One-pixel line geometry, preview and release | `select.rect` line modes |
| Lasso / Polygonal Lasso | Freehand, straight-segment, close/cancel, phone open-outline behavior, selection mode | `select.lasso` |
| Magnetic Lasso | Edge tracing, anchors, close/cancel, mode latched at first press | `select.magneticLasso` |
| Magic Wand | Tolerance, contiguous, anti-alias, Sample All Layers, click and Select Subject | `select.magicWand`, `select.subject` |
| Quick Selection | Brush size, Sample All Layers, Enhance Edge, stroke preview/commit, combine modes | `select.quick`, `select.subject` |
| Object Selection | Object Finder hover/click, rectangle drag, click fallback, four combine modes, Sample All Layers | `select.object`, `select.quick`, `select.subject` |
| Selection Brush | Dedicated non-paint gesture, pressure-aware preview, size/hardness/opacity, combine modes | `select.brush` |

The shared mode path was also reviewed for New / Add / Subtract / Intersect, modifier overrides, cursor badges, and the options-bar controls. Select and Mask, Color Range, selection transforms, Select Sky, Focus Area, selection modification, and the relevant command-boundary validation paths were included in the source review.

**Source fixes in this batch:** Object Selection now exposes and obeys all four combine modes for Finder clicks, rectangle drags, and the Quick Selection fallback; Select Subject now receives each tool's current combine mode and per-tool Sample All Layers option.

**Evidence status:** source reviewed; regression-test source exists or was extended for the changed paths. No tests were executed, no build or CI was run, and no Android/desktop device interaction was performed. This is not a claim of full Photoshop parity or verified segmentation quality. Select and Mask capabilities that depend on unavailable refinement algorithms remain explicitly incomplete.

## Pen tool options-bar coverage — 2026-12-20

The Pen-family source review confirmed the shared options-bar branch exposes Mode, Path Operations, shape stroke controls when in Shape mode, Pen Auto Add/Delete, Freeform Pen Curve Fit, and tool-specific usage hints. Existing source tests already cover anchor placement, smooth/corner handles, Alt handle breaking, Shift angle constraints, close-path behavior, undo, path ownership, Freeform fitting, Curvature Pen smoothing, and shape/path commits.

A missing regression area was the options-bar dispatch itself: unlike Shape and Path Selection, there was no focused test asserting that the three Pen-family tools each received their own controls. Added `pen_family_options_bars_expose_their_distinct_controls` to assert Mode and Path Operations plus Auto Add/Delete, Curve Fit, or the Curvature Pen hint as appropriate.

This is test-source coverage only. The test has not been executed, and narrow-phone layout, touch-target behavior, and real-device curve editing remain unverified.

## Pen Rubber Band option parity — 2026-12-20

The Pen options-bar audit found a Photoshop parity gap: PIXO always drew the live dashed segment from the last anchor to the pointer, but exposed no Rubber Band toggle. The Pen options bar already had Auto Add/Delete; Rubber Band is a separate Pen-only preference in Photoshop.

**Source correction committed:**
- Added persisted `pen_rubber_band` state, defaulting to enabled for existing projects and new sessions.
- Added the Rubber Band checkbox beside Auto Add/Delete in the Pen options bar.
- The Pen overlay now suppresses only the live dashed rubber-band preview when the option is off; the committed draft path, anchors, handles, close cue, Freeform Pen behavior and Curvature Pen preview are unchanged.
- Added regression-test source asserting the Pen-family options are routed and the Rubber Band checkbox toggles the state.

The test is authored but unrun. The preview toggle has not been exercised on a device, and no build or CI was performed.

## Remaining Pen parity gap identified — 2026-12-20

The Freeform Pen options branch currently exposes Curve Fit and the Alt-click straight-segment workflow, but no Magnetic mode or its edge-detection controls. The Magnetic Lasso's width/contrast/frequency settings are a separate tool and must not be presented as Freeform Pen Magnetic support. This remains a real Photoshop parity gap; it was deliberately recorded rather than adding a nonfunctional checkbox. Implementing it requires a dedicated edge-following path-trace workflow and regression coverage, not merely reusing the Lasso UI labels.

## Pen family completion pass — 2026-12-20

### Magnetic Freeform Pen
- Added a persisted `freeform_magnetic` option (off by default, preserving existing Freeform Pen behavior).
- The Freeform Pen options bar now exposes Magnetic plus Width, Contrast, Frequency and Stylus Pressure controls, reusing the Magnetic Lasso edge detector settings rather than duplicating a second edge engine.
- On gesture completion, the captured Freeform Pen trace is edge-snapped and curve-fitted into a vector path; Alt-marked straight segment endpoints remain unsnapped/straight. Frequency controls anchor resampling, Curve Fit controls the Bézier fit, and stylus pressure can narrow the edge-detection width.
- The result is committed through the existing Freeform Pen owner and path commit flow; it creates a Work Path / shape path, not a pixel selection.
- Regression-test source added for edge snapping, Alt-straight preservation, and vector-path commit.

**Known limitation:** edge snapping is currently applied when the gesture is committed; the in-progress Freeform Pen preview still follows the raw pointer trace. This is not yet a complete live Magnetic Pen preview parity with Photoshop. The edge trace is bounded to 100,000 input samples and 1,000,000 generated points to avoid unbounded work on mobile.

### Touch hit targets
- Pen handle dragging now uses the same 22-point phone hit reach as Direct Selection, while desktop remains at the tighter 6-point radius.
- Added source tests for phone-vs-desktop handle and anchor hit reach. Anchor hit radius remains 20 points on phone, 6 on desktop; Direct Selection handle/anchor hit testing uses the 22-point phone radius.
- This validates the coordinate-space policy in source only; it does not replace stylus/finger testing at different DPIs, zooms or device densities.

### Undo / redo and path conversions
- Existing command/UI coverage was reviewed for anchor movement, handle movement/breaking, segment bending, point conversion, add/delete anchor, path-operation changes, Make Shape and one-step gesture coalescing.
- Extended engine source tests so anchor movement explicitly checks redo and Curvature Point conversion explicitly checks undo then redo.
- Path and shape conversions remain one-history-step operations where their existing commit flows specify that behavior. Tests are authored only and were not executed.

### PSD saved-path / Work Path compatibility
- Reviewed PSD path records (open/closed subpaths, linked/unlinked Bézier knots, fixed-point coordinates, path operations), saved path resources 2000–2997, Work Path resource 1025, import mapping and export resource generation.
- Added an integration-test source that exports and reopens a named saved path and Work Path containing Bézier handles plus a subtract component, then performs a second PSD round-trip. Comparisons allow the expected sub-pixel drift from PSD 8.24 fixed-point coordinate storage.
- Existing `psd_raw` preservation remains in place for unchanged imported saved paths; changed paths are regenerated from the document model. The Work Path is regenerated from the current model.

**Evidence status:** source reviewed and changes/tests authored. No tests executed, no build or CI run, no APK generated, and no real Android/desktop device verification. Magnetic live-preview parity and real Photoshop interoperability still require runtime checks with representative PSD/PSB files.

## Retouch and Clone Source parameter-integrity pass — 2026-12-20

A source trace across Clone Stamp, Healing Brush, Spot Healing, Patch, Content-Aware Move, Remove, Pattern Stamp and the shared retouch brush parser found permissive parsing at the engine boundary: malformed stroke samples could be silently dropped, a malformed pressure could fall back to 1.0, and several malformed option types could silently select defaults.

**Source corrections committed:**
- Shared retouch stroke parsing now requires every sample to be an array of exactly `[x, y]` or `[x, y, pressure]`; malformed points are rejected rather than filtered out. Pressure must be finite and within 0..1. The input is capped at 1,000,000 samples before allocation.
- Explicit size, hardness, opacity, flow and spacing overrides are checked for numeric type, finiteness and their documented ranges before the UI/default clamping helper runs.
- Clone/Healing sampling modes and blend modes now reject wrong JSON types. Aligned/wrap, Spot Healing type/Sample All Layers, Patch mode/content-aware/Sample All Layers, Content-Aware Move mode/Sample All Layers, Remove closeLoops/Sample All Layers/newLayer and Pattern Stamp aligned/impressionist options are type-checked before use.
- Clone Source mapping now validates explicit source/offset/anchor coordinates, mutually exclusive source vs offset, scale pairs, rotation and flip/aligned flags. Malformed explicit values no longer disappear into the active slot's defaults.
- Clone Source slot edits now stage on a copy and commit atomically; offset overflow cannot leave a partially changed source. Linked W/H dimensions are kept in the supported range. Clone Source overlay values are validated before any setting changes.

**Regression-test source added:** malformed stroke samples across five retouch commands, malformed brush scalar overrides, wrong-type tool switches/enums, malformed Clone Source mapping, atomic slot updates including offset overflow, and atomic overlay updates.

**Evidence status:** source reviewed after edits; test source added but not executed. No engine/UI tests, build, CI, APK, or device verification was run. This pass hardens command contracts; it does not establish visual equivalence of the retouch algorithms to Photoshop.

### Sequential-dab retouch controls

The same option-type audit was extended to Blur, Sharpen, Smudge, Dodge, Burn and Sponge. Their explicit `strength`, `exposure`, `range`, `mode`, `protectTones`, `protectDetail`, `fingerPainting`, `vibrance` and `sampleAllLayers` values are now validated for type and documented range before the effect is built. Wrong-type values no longer silently fall back to defaults. Regression-test source now includes wrong-type cases for each sequential-dab family; it has not been executed.

### Color Replacement and Mixer Load controls

The retouch pass also hardened Color Replacement's explicit Tolerance (finite 0–100) and Anti-alias (boolean) options, and Mixer Load's Sample All Layers switch (boolean). Added regression-test source checks malformed values do not change pixels, mixer reservoir state or history. These tests remain unrun.

## Next audit checkpoint

The next source-review group is the shared Brush / Pencil / Eraser input path (`brush_cmds::parse_points`, `resolve_brush`, live stroke preview vs committed stroke), followed by transform, crop, fill/gradient and shape-tool gesture parity. This is a continuation checkpoint, not a claim that the remaining tools have been reviewed.

## Core drawing, transform, fill and vector-input integrity pass — 2026-12-20

This pass moved beyond retouching into the shared drawing and core editing command boundaries.

**Source corrections committed:**
- Brush/Pencil and live-stroke parsing now rejects malformed samples instead of filtering them out. Samples are capped, coordinate bounds are enforced, and pressure, tilt, rotation, timestamp and wheel values are checked both when parsed and when live batches arrive.
- Brush stroke overrides now reject wrong types and out-of-range size, hardness, opacity, flow, spacing and smoothing. Invalid preset/brush/color/erase values no longer silently fall back to session defaults.
- Free Transform now validates explicit rectangles, all four quad corners, exact six-value affine matrices, relative scale/rotation/translation ranges and interpolation names. Malformed quad/matrix input is not silently ignored in favor of another transform form.
- Paint Bucket validates coordinates, tolerance, color, source and boolean options. Gradient validates endpoints, style, interpolation method, smoothness, blend mode, colors and boolean controls.
- Magic Eraser and Background Eraser reject wrong-type boolean controls.
- Gradient Fill layer creation validates preset names, reverse/dither booleans, opacity and blend mode.
- Vector path parsing now rejects malformed knots, handles, flags, operations, fill rules, non-finite/out-of-range coordinates and oversized subpath/knot arrays. Shape create/edit validates kind, IDs, names, operation, fill rule, subpath index, transform and move arrays.

**Regression-test source added:** brush sample parsing and stylus channels, invalid brush overrides, transform malformed geometry/matrices/interpolation with document/history atomicity, Paint Bucket/Gradient invalid inputs, eraser boolean options, vector path malformed structures, and Shape create/edit invalid values.

**Evidence status:** source changes and test cases were authored and reviewed from repository files. No tests, compilation, CI, APK build or device verification were run. These changes harden input contracts; they do not prove every tool's visual parity with Photoshop.

### Image geometry, Warp and adjustment command pass

- Image Size now rejects malformed resampling names, dimensions and boolean switches; Canvas Size validates relative mode, dimensions and extension colors; Crop validates Delete Cropped Pixels; Trim validates its reference source and each side toggle.
- Warp preset parsing now validates numeric ranges, orientation type, cylinder value count/number types, custom grid dimensions, and interpolation names. Explicit warp objects have their bounds and values checked for finite, bounded, non-degenerate geometry.
- Destructive Shadows/Highlights, Replace Color, Match Color and HDR Toning now reject malformed numeric/boolean inputs. Replace Color sample points are bounded and strictly parsed; HDR curves reject malformed points rather than silently dropping them.
- Adjustment Brush rejects malformed kind, erase and adjustment payload types before it can create a new adjustment layer.

Regression-test source was added for Image Size/Canvas Size/Crop/Trim, Warp parameter parsing, destructive adjustments and Adjustment Brush pre-creation validation. As elsewhere in this pass, tests and compilation have not been run; no APK or device verification was performed.

### Type and typography command pass

- Type creation now rejects non-string text, empty/invalid names and malformed paragraph boxes instead of silently falling back to point text.
- Type editing validates replace/runs character ranges, text types, geometry arrays, positive paragraph dimensions and antialias mode before editing; malformed transform arrays no longer partially apply.
- Warp Text validates style, bend/distortion numbers and horizontal/vertical orientation.
- OpenType toggles validate explicit on/off and character ranges. Paste Lorem Ipsum validates its new-layer flag and point size.

Regression-test source covers malformed type creation/editing, Warp Text and OpenType options with document/history unchanged on rejection. Tests remain unrun.

### Artboards, slices, floating selections and layer utilities

- Artboard rectangle parsing no longer filters malformed coordinates out of an array. Preset, name, move-contents, side and duplicate controls are type-checked before board edits.
- Remove Background rejects wrong-type Sample All Layers and Refine switches before launching its job; the existing regression expectation was updated accordingly.
- Layer-based Slice metadata and the Lock Slices toggle now reject wrong types. Float Selection validates copy and history step-name values. Smart Object Reveal validates dry-run, Layer Style effect transfer validates copy, and Blend If channel parsing no longer treats an unknown value as Gray.

Regression-test source was added or updated for Artboard atomicity, Slice metadata/lock, Float Selection, Smart Object Reveal, Layer Style transfer, and Remove Background. None of these tests has been run.

### Vector shape, stroke and fill parsing

- Live rectangle/ellipse/polygon/line geometry now requires exact-size finite coordinate arrays. Corner radii, polygon sides/star ratio/corner radius, line weight and arrowhead dimensions/flags are validated instead of falling back to previous/default values.
- Solid color arrays require three or four normalized finite components. Gradient parsing now rejects malformed or missing stop pairs, invalid positions/colors, unsupported styles, bad angle/scale, malformed opacity stops/midpoints/offsets, and wrong-type reverse/dither/align controls.
- Pattern fills require a non-empty name and a valid finite scale. Invalid gradient stops are rejected atomically instead of silently disappearing and changing the gradient.

Regression-test source covers malformed live shape geometry and parameters, malformed gradient stops and options, and document/history invariance on rejection. No tests or compilation have been run.

### Pattern tools and texture placement

- Pattern lookup now rejects non-string pattern IDs/names instead of silently choosing the default library entry.
- Define Pattern validates an explicit rectangle instead of converting malformed coordinates to zero and falling back to the selection.
- Pattern export validates every selected ID/name rather than silently dropping non-string entries.
- Pattern placement validates finite scale, exact two-coordinate phase and the link boolean. Brush Texture validates enabled/scale before touching the active brush, preventing a failed request from changing the texture first.

Regression-test source covers invalid lookup, placement, brush texture atomicity, Define Pattern geometry and Pattern export lists. Tests remain unrun.

### Color management and proofing controls

- Proof Setup validates profile names, rendering intent, Black Point Compensation and Simulate Paper switches.
- Proof Colors and Gamut Warning validate explicit toggles; Gamut Warning validates finite threshold values and profile type.
- Profile inspection and embedded-profile mismatch resolution reject wrong-type profile/action values rather than falling back to the current document or Preserve behavior.

Regression-test source covers malformed proof/profile options. No tests, compilation, or runtime verification were run.

Color Settings now also validates reset, working/monitor profile strings, policy enums, mismatch/paste/missing toggles, rendering intent and blend-text gamma before updating preferences. Mode conversion and Convert to Profile validate explicit profile and Black Point Compensation inputs.

### Channels and Apply Image controls

- New Alpha/Spot Channels validate fill type and supported fill values, names, indicates mode, opacity/solidity ranges and selection-source toggles.
- Duplicate Channel validates name, invert and destination-document options. Channel visibility rejects malformed explicit toggles.
- Apply Image / Calculations validates inversion, blend-mode name, scale and offset instead of silently substituting Multiply/default values.

Regression-test source checks channel creation/visibility and blending rejection without document/history changes. Tests remain unrun.

### Symmetry and Gradient Fill stop controls

- Painting Symmetry now rejects non-string or empty path-source names instead of silently selecting the work path.
- Gradient Fill stop editing validates the explicit stop kind as color or opacity; invalid kinds no longer fall through to color-stop editing.

Regression-test source covers both cases and verifies no state/history change on rejection. Tests remain unrun.

### Smart Filter stack controls

Smart Filter visibility, parameter replacement, blend mode/opacity and filter transfer now validate their explicit switch, object, enum and numeric types. Malformed parameters are rejected before the filter stack is changed. Regression-test source covers visibility, parameter replacement and blending with document/history unchanged on rejection; tests remain unrun.

### Shared brush and transform follow-up — 2026-12-20

The shared Brush/Pencil/Eraser input audit was extended to reject malformed point objects/arrays and invalid stylus channels (pressure, tilt, rotation, time, wheel) instead of silently accepting or dropping bad samples. Explicit brush overrides now validate type and range, including size, hardness, opacity, flow, spacing, smoothing, erase, preset, brush patch and colour. Source regression cases cover malformed samples and option values; they have not been run.

A transform contract mismatch was also corrected: the command specification advertised Photoshop's `bicubicSharper`, `bicubicSmoother`, and `bicubicAutomatic`, while the parser rejected them. They are now accepted and routed to the current Bicubic renderer, matching the documented renderer limitation. Source regression cases cover all three aliases and reject unknown/wrong-type interpolation values. Tests remain unrun.

**Remaining before broad verification:** continue source review of Crop, Paint Bucket/Fill and Gradient edge cases, shape/path command validation, UI gesture/preview/commit parity, and persistence/undo/redo/PSD round trips. No test, build, CI, APK, or device verification has been executed.


## Crop, Fill, Gradient and Shapes — source audit follow-up — 2026-12-20

### Crop

Reviewed `tools/crop_ui.rs`, `canvas/gesture.rs::commit_crop`, `engine/cmd/image_cmds.rs`, `engine/crop_fill.rs`, and their UI/engine test sources.

- The crop UI keeps a pending frame separate from document history. Its frame-level Undo/Redo is intercepted while a crop is pending; after commit, document Undo/Redo resumes. History jumps that would invalidate the pending frame are blocked.
- Commit rounds the frame to pixel coordinates, passes Delete Cropped Pixels / Content-Aware / angle / output-size options to `image.crop`, and restores the pending frame if the engine command fails.
- The engine validates the four explicit rectangle values as a complete set, rejects coordinate overflow and excessive crop dimensions, validates the relevant Boolean switches, and applies crop/resample in one edit transaction.
- The Content-Aware crop implementation labels uncovered components, bounds the canvas/work allocations, uses the pre-crop held pixels for turned crops, and applies the active/background target rules described in its module contract.
- Existing crop UI test source covers default and selection frames, ratios, reset, frame Undo/Redo, modifiers, touch handle reach and several commit cases. Engine test source covers coordinate overflow and crop edge cases.

**Not established:** these tests have not been run. Rotated/extended crops with Delete on/off, Content-Aware Fill, Background layers, artboards, masks, smart filters and representative PSD/PSB round trips still need executable integration coverage and device interaction.

### Fill and Paint Bucket

Reviewed `engine/cmd/fill_cmds.rs`, `engine/crop_fill.rs`, `ui-egui/dialogs/fill_ui.rs`, and the engine/UI test sources.

- Edit > Fill routes Foreground, Background, Color, Content-Aware, Pattern, History, Black, 50% Gray and White through one engine command and one document edit.
- Selection bounds are intersected with the document canvas before reading/writing. Content-Aware input and history-source reads have explicit allocation/error paths; the blend path handles selection coverage, opacity, blend mode, alpha preservation and CMYK-picked colours.
- The source test explicitly documents that Edit > Fill opacity is clamped to 0–100, including extreme finite values; this is current intentional behavior, not a missing validation fix.
- The existing engine tests cover constant contents, history/pattern/content-aware sources, alpha preservation, dissolve, depth handling, sparse selections, memory bounds and invalid parameters.

**Not established:** a full touch-driven dialog pass, Paint Bucket preview/commit parity, sampling modes (current layer/all layers), contiguous/gap/anti-alias edge cases, and undo/redo across every fill target have not been run or device-verified.

### Gradient and Gradient Fill

Reviewed `ui-egui/tools/gradient_ui.rs`, `engine/cmd/gradient_fill_cmds.rs`, gradient preset parsing, and UI/engine test sources.

- Live Gradient mode creates an editable Gradient Fill layer; the classic destructive gradient remains a separate path.
- UI drag previews use the same pure `apply_set` / `apply_stop` logic as the command commit. The gesture commits one command on release; stop add/move/delete/color/opacity/midpoint edits use the same engine boundary.
- The engine checks endpoint coordinate shape/range, style, scale, blend mode, opacity, Boolean options, stop structure, stop count, stop indices and stop kinds. The maximum stop count is bounded.
- Existing UI test source covers live creation, handle edits, stop add/delete, midpoint movement, angle snapping, hidden-layer editor behavior and preview geometry. Engine tests cover all five gradient styles, classic/live pixel parity across depths, selection masking, transparency stops, undo, and invalid stop indices/types.

**Not established:** full Classic Gradient parity, all preset-panel actions, opacity-stop pointer gestures, high-depth colour fidelity, mobile touch precision and PSD Gradient Fill round trips have not been run.

### Shapes, Paths and Stroke

Reviewed `engine/cmd/vector_cmds.rs`, `vector_cmds/shape.rs`, `vector_cmds/params.rs`, shape paint/stroke UI, shape dialog/fill/stroke tests, and the shape preview renderer.

- Shape creation distinguishes live parametric shapes from custom paths. Shape kind, geometry arrays, coordinate bounds, radii, polygon parameters, arrowhead flags/dimensions, IDs, names and path operations are checked before document mutation.
- Path parsing validates subpath/knot structure, handles, flags, operations, fill rule and coordinate bounds. Shape edits render/update the vector cache within the engine edit path.
- Stroke parsing validates geometry, alignment/cap/join enums, opacity, miter limit, dash offset and dash array; the UI exposes stroke geometry controls and preserves the paint separately.
- Shape drag preview uses the vector renderer and a bounded proxy resolution rather than allocating a full document-sized preview. This is intentionally a preview approximation; the committed shape is rendered by the engine path.
- Existing test source covers shape dialog click-vs-drag behavior, shape fill/stroke picker preview/cancel/commit, stroke options, live geometry, invalid command parameters and path transformations.

**Not established:** all seven Shape tool variants and Pen/Path workflows have not been exercised end-to-end on touch devices; preview-to-commit pixel parity, complex compound paths, pattern/gradient shape fills, all stroke joins/dashes, and PSD shape-layer round trips still need runtime checks.

## UI, history and Android file persistence — source trace

Reviewed the shared canvas gesture entry points, crop commit flow, Gradient pointer/commit flow, shape preview/commit path, engine session Undo/Redo, file encode/save path, Android service adapter, and Android activity Save As implementation.

- Undo/Redo refuses to move history while a background job is active, clears coalescing state, restores active layer/channel targets, carries non-undoable visibility where required, and computes canvas damage for the restored state. Crop has its own pending-frame history before document commit.
- File encoding runs through the shared export layer before bytes are handed to the platform service. Android ordinary saves stage bytes in app-private storage and publish them through MediaStore into Projects or Output; Save As uses the system create-document picker and writes to the selected content URI. Open uses the system picker and an inbox/reader path rather than blocking the UI thread.
- Android's current source explicitly reports Place Embedded/Linked, scripts, preset import and notes import as unavailable because the platform adapter does not provide the required synchronous picker workflow. These are platform limitations, not implemented operations.
- Crash recovery and incremental autosave are separate from ordinary document export; they use app-private recovery storage and offer recovered documents at launch.

**Source-level persistence risks found and now corrected:** the earlier basename-key collision was fixed by the URI-token virtual path and persisted export-index mapping described below. A second cross-launch issue was then found: Java stored the URI but did not retain its persistable write grant. The Save As activity now requests and takes that grant before returning success. These are source-level fixes only; provider compatibility and restart behavior still require Android runtime verification.

## Status after this pass

| Area | Source reviewed in this pass | Test source found | Tests run | Device verified |
|---|---:|---:|---:|---:|
| Crop UI + engine + Content-Aware crop | Yes | Yes | No | No |
| Edit > Fill + Content-Aware Fill | Yes | Yes | No | No |
| Live/classic Gradient + Gradient Fill | Yes | Yes | No | No |
| Shapes, paths, fill and stroke | Yes | Yes | No | No |
| Undo/Redo core and crop-local history | Yes | Yes | No | No |
| Android Open / Save / Save As / recovery integration | Partial source trace | Some | No | No |

**Next implementation target:** continue the remaining tool-by-tool UI-to-engine traces and file-format round-trip audit, then run the full test/build/device matrix only after the source audit is complete. This is still a source audit; no automated test, compilation, CI, APK build, or device verification was performed.


## Android Save As destination collision — source fix — 2026-12-20

The duplicate-basename risk above was addressed in source on `pixo-dev`:

- Save As now returns a virtual document path containing a hex token derived from the exact selected content URI, with the original filename as its final path component. The shared exporter therefore still sees the selected extension.
- The live target map is keyed by that full virtual path, not by the basename.
- The Saver looks up the exact virtual path in the live map and the persisted export index. It stores the URI mapping under that same key after a successful write, so subsequent Save and recovered-document saves retain the same destination.
- If a virtual Save As path has lost its URI mapping, saving now reports an error rather than silently writing to the default Projects/Output folder.
- Added protocol test source proving two different provider URIs with the same basename produce distinct virtual paths while retaining the extension; added Android service test source proving both URI mappings survive export-index reload.

**Evidence status:** source correction and regression-test source are committed. Tests have not been executed, and no Android build, CI, APK, or device verification has been performed. The UI display of virtual paths, action-journal replay, recovery after process death, and provider-specific URI write behavior remain in the final integration test matrix.


### Paint Bucket UI-to-engine trace — additional source pass

The Paint Bucket path was traced from `panels/options_bar.rs` through `canvas/tool_input.rs` into `engine/cmd/paint_cmds.rs`:

- The options bar exposes Foreground/Pattern, blend or Clear mode, opacity, tolerance, anti-alias, contiguous and per-tool Sample All Layers.
- A canvas press dispatches `paint.bucket` with the pointer's floored document coordinates, all those option values, and the current paint target (pixels, mask, filter mask, quick mask or channel).
- The engine validates coordinates, tolerance, colour, mode, opacity, source, pattern placement and Boolean switches before the edit. Sample All Layers computes the region from the visible composite but writes only to the chosen target. Selection coverage and target alpha locks are applied during the fill.
- Engine test source covers blend/Clear modes at 8/16/32-bit, visible boundaries from other layers, hidden-layer exclusion, selection opacity, undo/redo, off-canvas samples, and pattern fills.

**Integration gap retained:** the source tree has engine tests for Paint Bucket and the UI dispatch is present, but this pass did not find a focused UI regression test asserting that a real canvas press forwards every Paint Bucket option to the engine on desktop and phone layouts. Add that test before marking this tool's end-to-end audit complete. No tests were run.


## Paint Bucket coverage correction — 2026-12-20

A closer search of the UI test modules found existing canvas-level integration coverage that was missed in the earlier note:

- `canvas/tests.rs::fills_on_an_adjustment_layer_edit_its_mask_when_the_icon_is_targeted` sends a real `ToolEvent::Down/Up` through the canvas tool dispatcher and verifies that Paint Bucket changes the targeted adjustment mask.
- `canvas/paint_mouse/tests.rs::shift_right_menu_rows_set_what_the_options_bar_sets` verifies that the Paint Bucket's Clear and blend-mode flyout rows update the same persisted option state used by the options bar.
- `canvas/paint_mouse/tests.rs::behind_and_clear_are_greyed_on_the_background_layer` checks Clear is unavailable on the Background layer and that a disabled row does not mutate tool options or history.

The earlier statement that no focused Paint Bucket UI regression test existed was too broad. The more precise remaining gap is narrower: no test was located that sets distinct values for **all** Paint Bucket controls (pattern source, blend/Clear, opacity, tolerance, anti-alias, contiguous, Sample All Layers) and asserts the exact `paint.bucket` command payload produced by a canvas press. The engine separately has coverage for many fill semantics. This parameter-by-parameter dispatch assertion remains open; the existing canvas-to-engine path is source-confirmed, not runtime-verified.


## Tool options and gesture-dispatch delegation — 2026-12-20

A further source pass compared the shared options strip with the canvas pointer dispatcher and its delegated tool modules.

### Options-bar ownership found

The shared options strip delegates tool-specific controls to dedicated modules rather than keeping every control in `options_bar.rs`:

- Retouch and smart-selection options: `retouch_ui::options_bar` (Spot Healing, Remove, Patch, Clone/Healing, tone tools, Quick Selection, Object Selection, Red Eye, and related tools).
- Eraser variants: `eraser_ui::options_bar`.
- Vector/path/shape controls: `vector_ui` and the shape option helpers.
- Ruler, Count, Note and Color Sampler: `analysis_ui::options_bar`.
- Slice/Slice Select, Frame and Artboard: their respective option modules.
- Type tools, Crop/Perspective Crop, Gradient, Paint Bucket and selection tools have dedicated branches in the shared options bar.

The options strip also shares the same implementation between desktop and the phone's bottom options bar, uses horizontal scrolling, and raises phone interaction height to 44 logical points. This is source evidence only; it does not establish that every control remains visible or comfortable on every physical screen.

### Canvas gesture routing found

The canvas dispatcher has explicit early routes for Pen/Curvature Pen, Path Selection, Magic Wand, Selection Brush, Adjustment Brush, Magic Eraser, Paint Bucket, Red Eye, Polygon Lasso and Type tools. Other painting/retouching tools enter the shared drag/live-stroke lifecycle and are finalized through the retouch command dispatcher. Ruler/Count/Note/Color Sampler, Slice, Frame, Artboard, Crop, Gradient, lasso and transform overlays get earlier dedicated pointer handlers.

This reduces the risk of a toolbar-only tool with no event path, but it does not prove all 71 toolbar entries are complete. Each delegated module still needs its own option-to-command and undo/save trace, including the mobile touch path.

### Current findings and open checks

- No new UI-only placeholder was confirmed in this pass.
- `retouch_ui::finish_stroke` maps the reviewed retouch family to distinct engine commands or explicit pending workflows; Quick Selection uses `select.quick`, while brush-based retouch commands receive the current paint target.
- The Paint Bucket test coverage correction above stands: canvas-to-engine behavior is covered for a mask-target scenario, but exact forwarding of every independent option remains untested.
- The phone options strip's 44-point interaction height and horizontal scroll are source-confirmed; actual reachability, focus scrolling, popup placement and accidental canvas interception remain device checks.
- This pass did not run tests or build the application.


## Selection and retouch option-to-command trace — 2026-12-20

The smart-selection and retouch option controls were traced into their command builders:

- **Magic Wand:** the press handler forwards floored canvas coordinates, tolerance, contiguous, anti-alias, per-tool Sample All Layers and the resolved New/Add/Subtract/Intersect mode to `select.magicWand`.
- **Quick Selection:** the shared drag finalizer forwards the brush size, sampled path points, resolved selection mode, Enhance Edge and its own Sample All Layers flag to `select.quick`.
- **Object Selection:** the finish handler has three explicit routes: Object Finder click to `select.object`, non-Finder click as a one-point `select.quick` dab, and rectangle drag to `select.object`. All use the resolved selection mode and Object Selection's own Sample All Layers setting.
- **Select Subject:** the shared button uses the active selection tool's combine mode and its Sample All Layers value.
- **Content-Aware Move:** the option builder supplies offset, mode, bounded Structure/Color values, Sample All Layers and the current paint target.
- **Retouch strokes:** Spot Healing, Remove, Clone/Healing, Pattern Stamp, History Brush, Art History Brush, Color Replacement, Blur/Sharpen/Smudge, Dodge/Burn and Sponge each resolve to their own command or explicit pending-removal workflow. The shared finalizer adds sampled points and the active paint target where applicable.

This is a source trace of parameter ownership and routing. It does not establish image-quality parity with Photoshop, correct results on every document mode/bit depth, cancellation behavior on device, or successful history/save round trips. Those remain in the final automated and device matrix. No tests were run during this pass.


## Vector paths and Type tool interaction audit — 2026-12-20

### Vector / Pen / Curvature Pen

The pointer and command chain was traced through Pen draft creation, anchor/handle edits, curvature conversion, commit and fallback:

- Pen drafts support close/continue detection, point undo, handle break/grab, stale-document cancellation and explicit commit.
- Commit destinations include a new vector shape, an existing selected shape component, a targeted vector mask, a resumed saved path, or the Work Path.
- If a commit is refused, the draft is retained with an error; when ending the tool, the implementation attempts to preserve it as the Work Path rather than silently dropping it.
- Freeform Pen has a separate finish path, and path-to-shape / path-to-selection operations call engine commands.
- Engine path editing exposes anchor movement, handle movement, point conversion, anchor insertion/deletion and segment bending. Source tests cover history grouping, shape/vector-mask re-rendering, path operations, locked layers and path merge behavior.
- UI tests cover Pen anchor/handle gestures, close-path behavior, saved/hidden path selection, keyboard path loading, shape operations and refused-commit fallback.

This is substantial source and test-source coverage, but still requires execution and device testing for touch precision, multi-touch interruption, undo/redo and saved-file round trips.

### Type tool: concrete silent-error path fixed

The Type tool pointer-up handler previously ignored failures from `type.create`, and discarded errors from applying a non-default anti-alias setting or hiding a Type Mask's working layer. That could leave the user with no visible explanation when a command failed.

Changes committed:
- `crates/ui-egui/src/tools/type_tool/pointer.rs`: command failures are now surfaced in the status bar; a successful response without a layer identifier is also reported. Follow-up anti-alias and Type Mask visibility errors are no longer discarded.
- `crates/ui-egui/src/tools/type_tool/tests.rs`: added a regression test for Type creation failure when no document is open.

The Type pointer path otherwise routes creation, area type and text-on-path through `type.create`, `type.fillPath` and `type.attachToPath`; it opens the text editor only after a valid layer identifier is returned. Type engine modules provide dedicated commands for text formatting, area/path attachment, styles and extra operations. Existing UI test sources cover IME composition, keyboard editing, font selection/commit, vertical alignment, Type Mask behavior, locked layers and canvas hit-testing.

**Verification status:** the new regression test and all existing tests remain unrun, as requested. No build or device validation has started.

## Deep tool audit — Analysis, Slices, Frames, Artboards and Erasers — 2026-12-20

**Scope inspected (source only; no tests executed):**
- UI: `tools/analysis_ui.rs` and its tests; `tools/slice_ui.rs` and tests; `tools/frame_tool.rs` and tests; `tools/artboard_tool.rs`, `artboard_tool/add_mode.rs`, and `artboard_tool/bar.rs`; `tools/eraser_ui.rs`.
- Engine: `cmd/analysis_cmds.rs`, `cmd/slice_cmds.rs`, `cmd/frame_cmds.rs`, `cmd/artboard_cmds.rs`, and `cmd/eraser_cmds.rs`.

### Analysis and measurement tools

- Ruler: pointer routing creates, edits and clears the ruler; endpoint dragging, Shift angle constraint, Alt protractor arm and Straighten Layer availability/refusal are represented in source. Straighten is an engine edit and checks the active target's visibility/lock/type constraints.
- Count: add, move, remove, clear, group management and group appearance/settings have separate engine commands. UI tests cover add/move/remove and option values.
- Note: note creation uses the configured author/colour; selecting existing notes updates the options state; movement, deletion confirmation, Notes panel and import path are present.
- Color Sampler: sampler points are stored in document state and have add/move/remove handling, overlay/readout, per-document behavior and crop-removal reporting.
- Measurement scale, data-point selection, scale marker placement, record measurements, Measurement Log listing/deletion and CSV export are routed through UI dialogs and engine commands. CSV export uses the save picker and configured writer; failure is surfaced through the command/picker result.
- Existing UI test source includes ruler/protractor/clear, count add/move/remove, note create/move/panel, sampler place/move/remove/per-document behavior, dialogs, measurement controls, and Straighten Layer disabled/refusal cases.
- Source-level caution: ruler state is measurement metadata rather than a pixel edit, so its no-history behavior is intentional; count/note and other document mutations use their engine command/history paths. Actual serialization and PSD interoperability still require the later file round-trip pass.

### Slice and Slice Select

- The UI supports drawing slices, fixed-ratio/fixed-size modes, selecting, moving, resizing handles, hiding auto slices, promoting auto/layer slices, dividing, editing Slice Options, deleting, and Slices From Guides.
- View › Lock Slices is checked in the pointer and command paths; locked operations are refused with a visible status message. UI tests cover locking, geometry modes, handle resize, covered-slice movement, keyboard deletion and option controls.
- Engine commands provide new/from-guides/set/promote/delete/divide/list/layer-based/lock/clear operations with validation and history journaling for mutations.
- **Functional boundary to carry forward:** `slice_cmds::specs()` contains no slice-image export command. This module manages slice metadata and geometry; the separate File > Export / Save for Web path must be checked before claiming Photoshop-style slice export is available. Do not count slice creation as proof of slice export.

### Frame tool

- UI source handles drawing rectangular/elliptical/custom-shape frame placeholders, selecting frame/content/both, moving, resizing, rotation/transform previews, keyboard nudges, cancellation, and content drag/drop/auto-commit behavior.
- Engine commands create frames, create frames from selected layers, set properties, convert shape/type layers to frames, replace frame content, and fit content/frame. Frames retain a vector clipping mask in the document model so compositing/export paths share the clip.
- Existing UI tests cover creation/undo, handles and resize, move, live preview cancellation, content selection, modifiers, hidden ancestors, invalid pointer coordinates, keyboard nudges, content replacement/cancellation, and smart-object double-click behavior.
- Source review did not establish real-device hit-target quality or complete PSD/PSB round-trip fidelity; those remain in the deferred verification phase.

### Artboard tool

- UI supports drawing/selecting/moving/resizing boards, proportion-preserving Shift resize, side "+" creation and Alt duplicate, add-at-click mode, size presets/custom dimensions, backgrounds and options/gear actions.
- Engine source supports new artboards, artboard-from-group/layers, properties/background changes, add-beside, guide clearing, exporting artboards to files and PDF, and creating an artboard document. Export implementations are present in the engine; picker/writer integration and actual output files still need end-to-end verification.
- UI tests cover draw/move/resize, rotated-view cursors, plus buttons, proportional behavior and shortcut cycling. Engine and I/O test sources also cover artboard structure/export naming and format round trips.
- Remaining checks: narrow-screen options-bar reachability, touch precision, export picker integration, large-board memory behavior, and PSD/PSB round trips.

### Eraser family

- Eraser Brush/Pencil/Block modes are routed through the shared paint path; Pencil uses hard aliased erase behavior and Block uses a fixed screen-space square. The ordinary brush mode inherits brush size/hardness/opacity/flow controls.
- Magic Eraser click builds a command payload from tolerance, anti-alias, contiguous, sample-all-layers and opacity settings. Engine validates the active pixel target/locks, applies selection coverage, handles Background-to-layer conversion and locked transparency, and bounds work for mobile safety.
- Background Eraser stroke parameters carry sampling mode, limits, tolerance, protect-foreground and deterministic stroke seed. The engine has a shared setup path for live preview/commit and supports colour-channel targets as well as normal raster erase.
- UI source contains explicit command-error reporting and a bounded angle input path. Existing related UI/engine test sources cover Background Eraser popup/tolerance/angle/alternate-click behavior, lock handling, reset behavior and Magic Eraser tolerance/transparency cases.
- Remaining checks: ordinary Eraser brush/Pencil/Block end-to-end option forwarding, preview-vs-commit parity on the phone, stylus pressure, and undo/redo after each eraser mode.

### Verification and open gaps

| Area | Source reviewed | UI/engine test source found | Tests run | Device verified |
|---|---:|---:|---:|---:|
| Ruler / Count / Note / Color Sampler / Measurement Log | Yes | Yes | No | No |
| Slice / Slice Select | Yes | Yes | No | No |
| Frame | Yes | Yes | No | No |
| Artboard | Yes | Yes | No | No |
| Eraser / Background Eraser / Magic Eraser | Yes | Yes, across related test files | No | No |

No test, build, CI job, APK installation, or device interaction was performed as part of this source audit.

## Retouch / selection deep pass — 2026-12-20

**Source reviewed (not test-run):**
- UI: `tools/retouch_ui.rs`, `tools/lasso_ui.rs`, `tools/magnetic_lasso_ui.rs`, `tools/object_finder.rs`, and `tools/retouch_ui/tests.rs`.
- Engine: `cmd/retouch_cmds.rs` and its Clone/Healing/Patch/Content-Aware Move/Remove implementations; `cmd/selection_cmds.rs`.

### Confirmed source paths

- Clone Stamp and Healing Brush carry sampled source/offset, aligned behavior, sample-layer choice, blend mode, target and pattern-preview wrapping through their engine commands. UI tests cover brush hardness/opacity/flow, source refusal, sample-all forwarding, mask targets and live-vs-commit behavior.
- Spot Healing, Remove, Patch, Content-Aware Move, Red Eye, Blur, Sharpen, Smudge, Dodge, Burn, Sponge, History Brush and Art History Brush have distinct command registrations and journaled engine routes.
- Remove supports deferred multi-stroke collection, per-stroke brush snapshots, tint preview, Enter commit, Escape cancel and target-identity invalidation. Tests cover these behaviors, including preserving the original target when layer/channel/mask targeting changes.
- Patch and Content-Aware Move route lasso creation vs dragging an existing selection, selection replacement/visibility, document-stale cancellation, bounded movement, content-aware settings, and optional transform-on-drop. Their engine implementations include bounded/coarse preview paths and background jobs.
- Object Selection uses Object Finder for click selection when enabled, Quick Selection dab when disabled, and rectangle selection for larger drags. Combine modes and Sample All Layers are forwarded. Select Subject uses the active selection tool's combine mode.
- Lasso and Magnetic Lasso have explicit vertex/point editing, undo-last-point, close/commit/cancel and stale-document handling. Magnetic Lasso includes edge tracing, live fastening, freehand segments and keyboard operations.
- Selection engine commands include Magic Wand parameter validation and asynchronous region finding, pressure-aware Selection Brush coverage with memory/work caps, Color Range, selection modification, lasso and grow-similar paths. Engine command specs journal document selection changes.

### Concrete defect fixed

The deferred Remove commit previously removed queued strokes and cleared their preview **before** calling `paint.remove`. If the engine rejected the command (for example, the target layer became pixel-locked without changing target identity), the user's queued work was lost.

**Source fix committed:** `remove_pending_commit` now keeps the pending strokes, tint and original target until `paint.remove` accepts the job. It clears the queue only on success; on refusal it reports the error and leaves the queue available for correction/retry.

**Regression test source added:** `rejected_queued_remove_keeps_strokes_available_for_retry` locks the same target after queuing a stroke and asserts that a rejected commit preserves the stroke queue and preview. This test has **not** been executed.

### Remaining limitations / deferred verification

- Object Finder's asynchronous hover preview and click commit need device testing under rapid pointer movement, tool switching, and document changes.
- Heavy selection/retouch jobs need cancellation, progress, memory and thermal/performance checks on the target Android device.
- Preview/commit pixel parity and visual quality for content-aware operations cannot be established from source inspection alone.
- Tests listed in the repository remain test-source evidence only. No tests, build, CI, APK installation or device checks were run.

## Crop / Transform and File–Edit–Image menu routing pass — 2026-12-20

**Source inspected (no tests executed):**
- Crop UI: `tools/crop_ui.rs`, `crop_mode.rs`, `perspective_crop_ui.rs`, `crop_ui/tests.rs`, and perspective-crop UI tests.
- Transform UI: `tools/transform_tool.rs`, `transform_tool/pointer.rs`, `transform_tool/commit.rs`, and `transform_tool/tests.rs`.
- Menu shell: `menu_catalog.rs`, `menus/items.rs`, `menus/state.rs`, `menus/invoke.rs`, `menus/parity.rs`, and `menus/tests.rs`.
- Engine: `cmd/image_cmds.rs`, `cmd/transform_cmds.rs`, `cmd/perspective_crop_cmds.rs`, `cmd/file_cmds.rs`, and `cmd/edit_menu_cmds.rs`.

### Crop and Perspective Crop

- Crop UI supports classic and default modes, free/ratio/fixed W×H×resolution frames, centered/ratio resize, rotate/straighten, content-aware extension, delete-vs-retain cropped pixels, selection-bounds initialization, keyboard nudging, space-pan, autoscroll, and a separate frame Undo/Redo stack.
- Crop UI tests cover ratio fitting, selection/canvas initialization, no-op default frames, undo/redo, reset, 8/16-bit crop, and crop option-bar behavior. Engine crop validates dimensions/coordinate overflow, checks memory budget, supports rotation/resampling/content-aware extension, preserves crop metadata, and journals the document edit.
- Perspective Crop UI supports click-four-corners and drag-box creation, corner move, quad move, Shift/Alt constraints, invalid-coordinate rejection, stale-document cancellation, W/H/resolution options, Enter commit and Escape cancel. Its UI tests cover invalid zero-area drags, edge scrolling, temporary zoom, four-corner creation, size swap and document switching. Engine tests cover perspective rectification, sampler remapping, uncovered background and invalid quadrilaterals.

### Free Transform / Warp

- Transform UI has separate paths for pixel layers, multiple layers, selection, paths, frames, content-aware scale and type/warp; pointer routing covers corner/edge/pivot/rotation hit regions, outside-pasteboard acceptance, snapping, and transform-mode changes.
- Commit keeps the transform open and preview intact when the engine rejects an operation; async warp jobs retain the session until job completion. Undo/Redo while a transform is open steps the transform box rather than document history.
- Existing tests cover transform hit zones, rotation vs outside click, pivot, interpolation persistence, bar controls, undo/redo, multiple layers, type transforms and warp behavior. These are source tests only and have not been run.

### Menu catalog and command dispatch

- The menu catalog count was refreshed on 2026-12-20: **805 tuple rows including separators, 666 non-separator rows, and 665 unique non-separator command IDs**. The per-menu row counts recorded in this earlier pass are historical and were not recalculated in the refresh.
- Menu rendering derives live state from the engine command registry plus explicit shell handlers (tool shortcuts, panel/workspace aliases, view/analysis/preset/type/timeline handlers). Unknown catalog entries remain visible but disabled rather than pretending they work.
- Menu enablement additionally checks document/layer kind, locks, selections, pending crop/transform state, and tool-specific conditions. The existing tests check registry discoverability, selection-menu completeness, disabled/enabled command behavior, and that enabled commands perform a meaningful operation in tested cases.
- Invocation has explicit routing for shell-owned file/export workflows, view/workspace/panel actions, type editing, interactive transform setup, paste, and pending Crop. Commands not intercepted by the shell fall through to the engine registry. Engine specs inspected confirm Image Size, Canvas Size, Crop, Trim, Duplicate, common color modes/bit depths, File automation/import/export operations and Edit operations have registered implementations. The catalog is broader than the engine-only specs because some entries are shell-owned or intentionally disabled pending support.
- The parity module defines a non-regression floor of 663 live unique catalog commands out of the 665 unique IDs. This is a test threshold, **not** a fresh measured parity result; the parity test has not been run in this audit.

### Concrete defect fixed: pending Crop falsely reported success

The File/Image menu shell previously called `commit_crop`, which swallowed an engine refusal into the status bar, then unconditionally returned `{"committed":true}`. Thus automation/menu callers could receive success even when the crop was rejected and the frame was restored.

**Fix committed:** added `try_commit_crop` returning `Result<bool, String>`; the keyboard/tool wrapper retains status-bar reporting, while the menu invocation now propagates the real error and returns the actual committed flag. The crop frame and its undo state are restored on refusal, and the refusal remains visible.

**Regression test source added:** `image_crop_menu_propagates_a_refused_pending_crop` forces an over-limit crop and asserts the menu call errors, the frame remains, and the status bar reports the refusal. Not executed.

### Remaining gaps

- The full File/Edit/Image menu still needs item-by-item reconciliation of every catalog ID against the exact handler and its enabled conditions; the source pass above confirms dispatch architecture and representative command families, not every individual row.
- Open/Save/Save As/Export/Place/Print must still be exercised through actual Android pickers/providers and Windows file dialogs, including failures, overwrite/cancel, and same-name targets.
- Transform and crop precision, stylus/touch hit regions, and preview-vs-commit visual parity remain device/runtime checks.
- No tests, builds, CI, APK install, or device checks were run.


## Layer / Type / Select / Filter menu deep pass — 2026-12-20

**Source inspected (no tests executed):**
- Menu catalogue and routing: `menu_catalog.rs`, `menus/enable_rules.rs`, `menus/invoke.rs`, `menus/tests.rs`, and `menus/parity.rs`.
- Layer engine commands: `cmd/layer_menu_cmds.rs` and related layer command families in the engine registry; layer-specific multi-selection, Background, mask, rasterize, clipping and style enablement rules were traced.
- Type engine/UI: `cmd/type_cmds.rs`, `type_area_cmds.rs`, `type_extra_cmds.rs`, `type_styles_cmds.rs`, `type_styles_cmds/tests.rs`, `menus/invoke.rs`, and the Type panel shell route.
- Select engine/UI: `cmd/selection_cmds.rs`, `cmd/select_extra_cmds.rs`, menu shell handlers and selection-menu parity tests.
- Filter engine/UI: `engine/src/filters.rs`, `cmd/smart_cmds/filters.rs`, menu shell routing for Camera Raw, Liquify/distortion, Wide Angle and plug-ins, plus the filter dialog and preview path.

### Menu catalogue and routing findings

- Current catalogue rows: Layer **204**, Type **84**, Select **32**, Filter **79**. These are catalogue rows, not counts of fully implemented features.
- Layer commands are split between engine command specs and explicit shell/dialog handlers. The enablement layer adds Background restrictions, selected-layer-aware applicability, layer-kind checks, mask availability, rasterize eligibility, hidden-layer checks and multi-layer behavior. The menu invocation path falls through to the engine registry unless a shell handler owns the interaction.
- Type commands are split between engine text operations and UI-owned editing/panel actions. The Type shell route applies the active text selection/range to formatting commands, while explicit layer/range parameters remain available to automation. Character/Paragraph style operations use a shared target resolver and history-backed commit path.
- Select has separate engine paths for selection masks, modification, Grow/Similar, Color Range, Sky, Isolate Layers and Transform Selection. Find Layers and Select and Mask are shell/panel actions; Color Range opens its dialog when invoked without parameters and executes the engine command when parameters are supplied.
- Filter's engine registry currently contains **31 parameterized filter operations plus Last Filter**. Camera Raw, Liquify, Puppet/Perspective Warp, Adaptive Wide Angle, plug-ins and related dialogs are intercepted by dedicated shell routes. The remaining catalogue entries without a live engine or shell route stay disabled; catalogue presence alone is not evidence of implementation.
- Select Color Range's `detectFaces` parameter is explicitly documented by the engine as unavailable and refused; it must not be presented as a working feature.
- The parity module's 663-item floor remains only a non-regression threshold. No fresh parity count was produced because tests were not run.

### Concrete defect fixed: Type style queries swallowed target errors

The Type Character/Paragraph style `current` helper previously converted `target_ranges` failures into `None` with `.ok()?`. As a result, a style-list request with an invalid explicit layer could return success with a null current-style value instead of reporting the invalid target.

**Source fix committed:** `current` now returns `Result<Option<Value>>`; an ordinary empty type-layer selection still returns `None`, while target resolution failures propagate to the calling list/apply/clear/redefine command. All callers now propagate that result.

**Regression test source added:** `style_list_propagates_invalid_explicit_layer_instead_of_returning_no_current_style` verifies that requesting the style list for a nonexistent named layer returns the original target-resolution error. The test has **not** been executed.

### Remaining work from this pass

- Finish per-ID reconciliation for all 204 Layer and 84 Type catalogue rows, including every UI-owned alias and every intentionally disabled placeholder; this pass traced command families and the routing architecture but is not a claim that every row has been individually runtime-verified.
- Finish the complete 79-row Filter mapping and document each unsupported filter separately; only the 31 engine filter operations and the named shell-owned routes above were traced in detail.
- Select still needs a complete row-by-row enablement/dispatch matrix. Color Range face detection remains unsupported.
- Runtime checks for Type shaping/RTL/font fallback, filter preview-vs-commit pixel parity, layer multi-selection behavior, and touch operation remain pending.
- No tests, builds, CI, APK installation, or device checks were run.


### Additional Type parameter-validation defect fixed

The shared Character/Paragraph Style Options parser previously used `filter_map(Value::as_str)` for the `clear` parameter. A non-array value or a non-string array member was silently discarded, allowing a malformed command to succeed while ignoring the requested clear operation.

**Source fix committed:** `clear` must now be an array of strings. A malformed container or member returns a command parameter error before the style document is committed.

**Regression test source added:** `style_options_reject_malformed_clear_lists_without_mutating_styles` checks both a non-array value and a non-string member, and asserts that neither document styles nor revision changes. Not executed.


## File Save / Place validation pass — 2026-12-20

**Source inspected (no tests executed):**
- Engine File command registry: `cmd/file_cmds.rs`.
- Open / Place and async job preparation: `cmd/file_cmds/open.rs`, `cmd/file_cmds/place_steps.rs`, `cmd/file_cmds/place_job_tests.rs`.
- Save encoding and format options: `cmd/file_cmds/save.rs`, `cmd/file_cmds/tests.rs`.
- Export paths and report behavior: `cmd/file_cmds/export.rs`.
- UI routing: `menus/invoke.rs`, including Open, Save, Save As, Open Recent and Export As.
- Print routing and spool behavior: `cmd/print_cmds.rs`.
- Android document-provider Save As path mapping: `apps/photocraft-android/src/protocol.rs`, `services.rs`.

### Concrete defects fixed

1. **Place errors could name the wrong command.** The shared Place input constructor hard-coded `file.placeEmbedded` for an invalid `approveHighMemory` value, even when the actual request was `file.placeLinked`. Invalid frame values and unavailable destination frames also returned generic errors without the actual Place command identity.
   - Source fix: derive the command from whether the Place is linked or embedded, and return `BadParams` with that command for invalid frame IDs, unavailable destination frames and invalid memory-approval values.
   - Regression test source: `place_parameter_errors_name_the_embedded_or_linked_command` checks both command identities, malformed frame and memory approval, and confirms no layer/history mutation. Not executed.

2. **Save silently ignored malformed TIFF Layers values.** `SaveOpts::from_params` previously treated any non-boolean `tiffLayers` value as `false`, potentially writing a flattened TIFF even though the caller supplied an invalid option.
   - Source fix: route `tiffLayers` through the shared strict TIFF boolean parser, consistent with `tiffTransparency` and `tiffPyramid`.
   - Regression test source: `save_options_reject_malformed_tiff_layers_checkbox` checks malformed string/number/array values, the absent default, and explicit true. Not executed.

### File workflow coverage and remaining gaps

- UI command routing for Open, Save, Save As, Open Recent, Export As and Quick Export was traced. Save routes distinguish layered formats that can retain the current document from formats that require Save As, and preserve disk-change prompts.
- Engine Open As validates high-memory approval and import options; Place has shared byte/path preparation, background/cooperative job paths, cancellation and one-step apply behavior covered by existing source tests.
- Save options include JPEG/TIFF/Targa/DPX/DDS and PSD/PSB compatibility/preview settings. PSD/PSB byte-level import/export coverage exists in the IO crate, but the full application-level Save As round trip and platform picker behavior are not yet verified.
- Layers to Files export reports hidden/adjustment layers as skips and propagates encoding/write failures. The trim path computes alpha bounds using banded composition; this source pass did not identify an actionable failure in that path.
- Print command generation, PDF output, native Windows printing and IPP routes are implemented, but physical printer discovery/driver behavior and native dialog flows require platform testing.
- Android Save As uses URI-keyed virtual paths to avoid same-basename collisions; provider permissions, process restart persistence and actual provider write failures still require device testing.
- Remaining menu work: finish item-by-item File/Edit/Image and Layer/Type/Select/Filter catalogue reconciliation, including exact command ownership and disabled placeholders. This pass is a source audit of representative file workflows, not a claim that every File menu row has been fully reconciled.
- No tests, builds, CI, APK installation, or device checks were run.


### Additional File Export and Filter menu fixes

3. **Layers to Files accepted malformed option types.** `format`, `trim`, `visibleOnly` and `prefix` previously fell back to defaults when callers supplied values of the wrong JSON type. This could silently change the requested export format, trim behavior, visibility scope or filename prefix.
   - Source fix: validate each supplied option and return `BadParams` before opening the document or writing output.
   - Regression test source: `layers_to_files_rejects_malformed_options_before_writing` checks all four option types and asserts the writer is never called. Not executed.

4. **Relight was implemented but missing from the Filter menu.** The engine already registered `filter.render.relight`, but the Filter > Render catalogue had no menu item for it.
   - Source fix: added **Relight…** under Filter > Render.
   - Regression test source: `relight_filter_is_exposed_in_the_filter_render_menu` checks the menu path, label and engine command registration. Not executed.

### Updated Filter catalogue comparison

- A source comparison of engine filter registrations against the menu catalogue found one implemented engine filter missing from the menu: `filter.render.relight`. It is now added.
- The remaining catalogue-only IDs include shell/dialog-owned entries (Camera Raw, Adaptive Wide Angle, Lens Correction, Liquify, Vanishing Point, Filter Gallery, Convert for Smart Filters) and legacy/render placeholders (Flame, Picture Frame, Tree). These are not counted as engine pixel-filter commands; their live/disabled state still depends on the shell handler or registered command. No unsupported item is being described as implemented.
- Filter parameter validation is already centralized in `filters/validation.rs` and `filters_ext` validation paths. Existing source tests cover invalid numeric/choice values; no broad parser rewrite was warranted in this pass.


5. **Save quality silently ignored malformed values.** `SaveOpts::from_params` used the optional numeric helper directly, so a supplied string/boolean/array for `quality` became `None` and the encoder silently used its default.
   - Source fix: absent/null remains unset; a supplied value must now be a finite number, with the command's actual ID included in the parameter error.
   - Regression test source: `save_options_reject_malformed_quality_values` covers wrong JSON types and confirms absent/numeric values retain their intended behavior. Not executed.


## File export / slice export / platform dialog follow-up — 2026-12-20

**Save for Web (Legacy) is the slice-image export route.** The earlier note that `slice_cmds::specs()` has no standalone slice-image export command is true, but it must not be read as meaning slice export is absent. The export workflow is implemented separately:

- `crates/engine/src/cmd/web_cmds.rs` registers `file.export.saveForWebLegacy` and documents whole-image export, per-slice output, optional HTML table, image formats, resizing, metadata and colour conversion.
- `crates/engine/src/cmd/web_cmds/save_web.rs` resolves all/user/selected slices, writes one image per selected visible slice, creates spacer/HTML outputs when requested, validates selected slice numbers, sanitizes generated filenames and remembers settings only after a complete export.
- `crates/ui-egui/src/dialogs/file_ui/web.rs` provides Original / Optimized / 2-Up / 4-Up previews, optimized format controls, image-size settings and slice selection/preview UI.
- Existing source tests in `crates/engine/src/cmd/web_cmds/tests.rs` cover slice image output, spacer and HTML sibling references, resized slice exports, overlapping slices, duplicate/sanitized names, selected-slice numbering and rejection of invalid/missing slice selections. `platform_writer_receives_slices_spacer_and_html_with_sibling_references` specifically verifies every generated file reaches the injected writer.
- This closes the earlier audit uncertainty about whether there is any slice export route. It does **not** establish that the Save for Web UI or platform file writing has been runtime-tested in this pass.

**File dialog and Android capability boundary:**

- `crates/ui-egui/src/file_dialog.rs` uses an asynchronous request/reply interface; it deliberately avoids blocking the UI event loop and refuses overlapping dialogs.
- Desktop file dialogs are supplied by platform services. Android implements Save As with the system create-document picker and maps the chosen content URI to a unique virtual document path, preserving the original extension and avoiding collisions between same-basename files in different provider folders.
- Android File › Open uses the system multi-file picker and delivers selected files through the inbox. Single-file Open requests and Folder requests are explicitly cancelled with a user-facing notice: placing files, scripts, presets and notes are not available on Android yet. Therefore Place Embedded/Linked, file-based scripts, preset import, notes import and folder-based export destinations are platform-limited, not verified as working Android flows.
- Android services leave desktop-only printer, spooler and native file-dialog facilities unset. The shared Print dialog/engine code exists, but Android printer enumeration/spooling is not established by this source review.
- Windows-specific print-driver behavior exists in `crates/engine/src/cmd/print_cmds.rs` and `crates/ui-egui/src/dialogs/file_ui/print.rs`; this pass did not exercise a real Windows printer or native dialog.

**Catalogue count refresh:** the current `menu_catalog.rs` has 805 tuple rows including separators, 666 non-separator rows, and 665 unique non-separator command IDs. These are catalogue counts only; they are not counts of working commands or a fresh parity result. `menus/parity.rs::FLOOR = 663` remains a non-regression threshold, not a measured current live count.

**Verification labels:** all findings in this section are source-reviewed. The listed engine/UI tests exist in source but were not run. No Android/Windows picker, export destination, printer, APK, or device interaction was performed.


## Android Save As persisted-grant correction — 2026-12-20

A real cross-launch defect was found in the Android Storage Access Framework flow:

- Rust persisted the selected content URI in its export index and reused it for subsequent ordinary Save operations.
- Java's `ACTION_CREATE_DOCUMENT` request did not explicitly request a persistable grant, and `onSaveAsResult` accepted the URI without calling `ContentResolver.takePersistableUriPermission`.
- Consequently, the initial Save As could succeed while a later Save after process/app restart could fail with a revoked/transient URI permission, despite the URI still being present in the index.

**Source fix committed:** `android/app/src/main/java/IA/photodroid/PhotoCraftActivity.java` now requests read/write plus persistable URI grants when launching Save As, requires a returned write and persistable grant, and persists the returned URI permission before emitting a successful `saveas` event. If the provider does not grant persistent write access, the flow cancels the pending Save As and shows an actionable error rather than storing a destination that cannot be reused reliably.

- Commit: `f5c4f2b644dbb6e4f09c5b2a329315ee5178143d`.
- This is a source-level correction only. No Android compile, instrumentation test, APK build, or device/provider test has been run.
- Provider compatibility remains a runtime verification item: test at least the Android system DocumentsUI provider and a third-party cloud/document provider, including relaunch followed by ordinary Save.


## PSD / PSB round-trip and fidelity boundaries — 2026-12-20

The PSD/PSB path has substantial source and integration coverage, but it is **best-effort compatibility**, not a guarantee that every Photoshop-specific feature round-trips with identical rendering.

**Confirmed from source:**
- Import dispatch maps Bitmap, Grayscale, Indexed, RGB, CMYK, Multichannel, Duotone and Lab modes; unknown modes fall back to RGB with a warning. Layered depth is preserved for supported layered modes; Bitmap/other flattened modes follow the importer’s documented fallback behavior.
- PSD/PSB import is guarded by memory preflight and a process-wide decode gate. Layer/channel decoding is banded, interruptible, and reports recoverable damaged channels instead of silently pretending those layers decoded correctly.
- Import keeps unknown adjustment blocks where possible, but an adjustment the app cannot interpret is retained as an unsupported adjustment with a warning and has **no rendered effect**. Photoshop Light adjustments are explicitly unsupported. Unreadable text/path data may be retained as pixels or with reduced editability and a warning.
- An unreadable layer-info block opens the merged composite only and warns that saving replaces the unreadable layer data. This is a data-fidelity boundary and must be treated as a potentially destructive recovery, not a normal editable-layer open.
- Export promotes documents over 30,000 px or encoded files exceeding the PSD 2 GB limit to PSB when applicable. It warns when the exported pixel mode differs from the document mode.
- PSD's channel ceiling is 56 channels: excess alpha channels are dropped with a warning; Quick Mask is dropped if no channel slot remains.
- PSD/PSB tests in source cover byte-level planes, PSD/PSB import/export, large PSB, malformed/damaged channels, banded 8/16/32-bit round trips, scratch-staged export, compatibility merged images, and linked/smart object handling. These tests remain unexecuted in this audit phase.

**Important verification distinction:** source tests and warning paths demonstrate intended handling, not that every external Photoshop file is faithfully preserved. A future runtime corpus pass should open/save/reopen representative Photoshop-authored PSD and PSB files (including unsupported adjustments, text-on-path, smart filters, channels, masks, and >2 GB PSB) and compare warnings, layer structure, and rendered pixels. No such external-corpus or Photoshop interoperability test was performed here.


## File › Import › WIA status correction — 2026-12-20

The File-menu audit found that `file.import.wiaSupport` returned `available: true` on Windows even though its own implementation comment confirmed that WIA COM enumeration and image transfer were not wired and it always returned an empty device list. This overstated the feature's implementation status.

**Source fix committed:** `crates/engine/src/cmd/wia_cmds.rs` now reports `available: false` on every platform until scanner/camera enumeration and transfer are implemented, with an explicit platform-aware "not implemented yet" note. The source test now asserts the command never claims availability before the implementation exists.

- Commit: `60ae9ce7bf5f90db0c4d84625752150e32b3f2ed`.
- The test was added/updated in source but not run. No Windows WIA hardware test was performed.


## File > Automate / Batch input validation — 2026-12-20

**Source reviewed:** `crates/engine/src/cmd/file_cmds/batch_run.rs`, including the shared `batch_inputs` path used by Batch and Image Processor array inputs.

**Concrete defect fixed:**
- Array inputs previously used `filter_map(Value::as_str)`, silently discarding non-string entries. A mixed list could therefore complete while omitting selected files without reporting why.
- The parser now validates every array element, rejects non-string and blank paths with an indexed `BadParams` error, and preserves the original order of valid paths.
- Added source regression test `batch_inputs_rejects_malformed_array_entries_instead_of_silently_dropping_them`, covering a number, null, whitespace-only path, and a valid two-file list.

**Commit:** `c943a8423b2e49ae89fde6d84130984293e715ea`.

**Verification:** source change and test definition committed; test not run. No build, CI, APK or device check performed.

**Remaining File-menu audit:** this pass does not establish complete coverage of Batch UI field validation, script execution, droplet generation/run, platform pickers, export dialogs, or printing. Those remain separate source and runtime checks.


## Automation input-array validation — 2026-12-21

**Files reviewed:** `crates/engine/src/cmd/automate_cmds.rs`, `crates/engine/src/cmd/file_cmds/processing.rs`, and `crates/engine/src/cmd/automate_cmds/tests.rs`.

**Concrete defects fixed:**
- `file.automate.runDroplet` and `file.automate.contactSheetII` silently discarded non-string entries from input arrays.
- `file.automate.conditionalModeChange` silently discarded malformed entries in its `from` mode list.
- `file.scripts.loadFilesIntoStack` silently discarded malformed paths, potentially producing an incomplete stack without reporting the omitted input.
- All four now reject non-string or blank entries with the offending array index and preserve valid input order.
- Added source regression test `automation_file_lists_reject_invalid_entries_instead_of_silently_dropping_them` covering all four command routes.

**Commits:**
- `990a607356c0a19aac6b0b1a5fa98a55358746d2` — droplet and contact sheet validation.
- `dc9720825456563ced8325ef67eabf54de098dbb` — conditional mode and stack path validation.
- `0336e0111e84947eb4578550b268293cdf1bdee0` — regression test.

**Verification:** source changes and test definition committed. Tests have not been run. No CI, build, APK or device checks performed.

**Remaining audit:** review Script Events Manager validation and event execution, script file decoding/error handling, Contact Sheet option parsing, Image Processor input/output validation, and remaining File menu handlers. This pass does not claim the File menu is fully audited.


## Script Events Manager validation — 2026-12-21

**Source reviewed:** `crates/engine/src/cmd/automate_cmds.rs` and `crates/engine/src/cmd/automate_cmds/tests.rs`.

**Concrete defects fixed:**
- Invalid types for `enabled`, `removeAll`, and `remove` were previously ignored or treated as absent.
- Empty script paths could be registered, creating a binding that cannot be loaded.
- A binding could specify both `script` and `steps`; execution silently preferred inline steps and ignored the script path.
- Parameters are now type-checked, script paths must be non-empty, and each binding must specify exactly one source.
- Added invalid-input cases to `script_events_fire_on_new_and_close` for malformed booleans, negative removal index, empty script path, conflicting sources, and malformed enable flag.

**Commits:**
- `c6d4d210c2d217524bd976b29b3e340d0fa87ebc` — validation.
- `36a2dc3ae356711b39b9fb3a0ecad748e219d60f` — regression coverage.

**Verification:** source and test definitions committed; tests not run. Runtime event timing and app-shell event hooks remain unverified.

**Outstanding:** script-file decoding currently uses lossy UTF-8 conversion in the Browse and Script Events routes; review whether malformed UTF-8 should be rejected rather than silently replaced. Continue auditing Contact Sheet and Image Processor option parsing and the remaining File menu routes.


## Automation script text decoding — 2026-12-21

**Source reviewed:** engine Browse and Script Events routes in `automate_cmds.rs`, plus the File > Scripts > Browse picker in `ui-egui/src/dialogs/file_ui.rs`.

**Concrete defect fixed:**
- Script files were decoded with lossy UTF-8 conversion in both Browse and Script Events, silently replacing invalid byte sequences and potentially changing commands or JSON before execution.
- Engine routes now reject malformed UTF-8 with an explicit error. The file picker validates bytes before submitting the script to the engine and displays a clear error instead of silently changing its contents.
- Added source regression test `script_files_reject_invalid_utf8_in_browse_and_script_events`.

**Commits:**
- `adc5cf37010fd00256135889ff1ff61dc8a3c5e2` — engine decoding.
- `c460419ba766ba2cb892451ef4945e5bb0b00b37` — file picker decoding.
- `85d3c9d0a1ed9bc70fc460bf96734a8e61fe78f2` — regression test.

**Verification:** source and test definitions committed; tests not run. UI error presentation and event execution are not runtime-tested.


## File > Automate / Scripts — Contact Sheet II and Image Processor (2026-12-21)

Source-level review continued through `automate_cmds.rs`, `file_cmds/processing.rs`, `batch_run.rs`, the File menu catalogue, the menu dialog front-end, and the existing automation/file-command test modules.

### Contact Sheet II

- The menu catalogue exposes Contact Sheet II and the UI opens a generic command dialog with page size, resolution, units, mode/depth, grid, spacing, rotation, caption/font and flatten settings.
- Before this pass, malformed numeric, boolean, unit, mode, and depth values were silently replaced by defaults or clamped. Invalid spacing could also produce a grid whose cells were effectively forced to one pixel.
- The engine now validates supplied values and supported ranges before creating any output document; it rejects unsupported units/modes/depths, malformed booleans, non-finite or out-of-range dimensions/resolution/font size, invalid row/column counts, malformed spacing and grids/caption sizes that leave no usable image area.
- Added source regression coverage for malformed settings and pre-creation rejection. Font-family existence and actual glyph coverage remain unverified; the current source pass validates that the font field is a non-empty string, not that a requested family is installed.

### Image Processor

- The File > Scripts menu routes Image Processor through the shared dialog front-end. The dialog's zero width/height values intentionally mean “no resize bound”; this sentinel is preserved.
- Before this pass, malformed output format, dimensions, and `convertToSrgb` values could be silently treated as defaults or omitted. The engine now validates non-empty output folder, supported Image Processor formats (JPEG, PNG, PSD, TIFF, WebP), finite dimension bounds, the boolean conversion option, and the 0–12 quality range before processing.
- Explicit null quality remains equivalent to an unset optional quality. A width/height value of zero remains the dialog's “unset” sentinel; negative, non-finite, non-numeric, and excessively large values are rejected.
- Added source regression coverage for invalid settings, no-output-on-validation-failure, and the dialog's zero-size defaults.

### Verification status and remaining File-menu work

- The changes above are source edits plus new test cases only. **No tests have been run**, and no CI, app build, APK build, or device test has been started.
- This pass did not complete the full File menu audit. Remaining Batch/Droplet option families and action edge cases, Statistics and other Scripts end-to-end dialog flows, Open/Save/Save As/Place/Export routing, platform picker behavior, and Print still require item-by-item review and targeted source corrections where warranted.


### Additional File automation validation pass

- `File > Automate > Fit Image`: malformed dimensions, `dontEnlarge`, and `resample` previously fell back to current dimensions/default bicubic. The engine now rejects invalid dimensions and wrong option types before issuing Image Size.
- `File > Automate > Conditional Mode Change`: malformed `from` values previously defaulted to `any`, and unsupported source-mode strings silently produced a no-op. The engine now validates supported source-mode names and rejects malformed scalar/array entries.
- `File > Scripts > Statistics`: malformed mode and `align` values previously fell back to median/false. Both are now validated before loading a stack.
- `File > Scripts > Load Files into Stack`: `align` and `createSmartObject` now reject non-boolean values instead of silently behaving as false.
- `File > Automate > Batch`: malformed `format` values previously defaulted to `same`; an empty output folder could pass initial parameter extraction; and out-of-range quality values were clamped later by the encoder. These are now rejected before processing, and extension-like format strings are normalized before use.
- Added source regression cases for these validation paths. Tests remain unexecuted.

- `Create Droplet` / `Run Droplet`: added strict validation for droplet path/name/shim and saved option types/ranges, validated the droplet schema version and options object before processing, and rejected malformed input/output paths. The legacy `suffix` option is explicitly refused because Batch does not implement it; use Batch naming settings instead. Regression cases cover malformed creation and execution options; they have not been run.

- `File > Scripts > Browse` now requires exactly one usable source (`path`, `script`, or `steps`) and rejects malformed/conflicting source fields instead of silently ignoring them. `Script Events Manager` now validates its flat dialog fields, binding names, and script suffixes; an empty script field remains a no-op so the dialog's default state is preserved. Added source regression cases; not run.

### File > Automate > Photomerge / Merge to HDR Pro

- Shared source loading no longer drops non-string entries from a `paths` array or treats malformed `useOpenDocuments` values as false. Empty paths and invalid path-field types are rejected.
- Photomerge now validates layout, boolean options, focal length, and a positive integer memory budget before loading sources.
- Merge to HDR Pro now validates mode, method, alignment/ghost-removal flags, tone-mapping numeric ranges, explicit EV arrays, and ghost-base index before allocating the additional full-image working buffers. Malformed exposure values are no longer silently converted to 0 EV.
- Added source regression coverage for malformed source arrays and representative Photomerge/HDR options. Tests have not been run.

### File > Automate > Lens Correction / Filter > Adaptive Wide Angle

- New Lens Correction commands and the Lens Correction batch route now validate boolean flags, numeric ranges, profile/edge choices, and the optional straighten-line geometry before applying filters or starting a batch. Stored smart-filter reapplication keeps its existing compatibility parser.
- Lens Correction batch now rejects malformed/empty format, output folder, and quality values rather than silently selecting the default format or relying on later encoder clamping.
- Adaptive Wide Angle now rejects unsupported interpolation values instead of silently falling back to bicubic. Its structured parameter deserialization and documented scale/crop safety clamps remain in place.
- Added source regression coverage for Lens Correction settings. Tests remain unexecuted.

- Additional Lens Correction and HDR regression cases were added for invalid interpolation, exposure data, ghost index, and dialog values. These remain source-only tests and have not been executed.

### File > Print / Package / Export Paths / Export LUTs / Preset Import

- `file.print` and `file.printOneCopy` now validate supplied dialog fields before rendering or spooling: boolean toggles, copy count, scale, offsets/bleed, orientation, color policy/intent, paper geometry, driver printable geometry, and driver settings. Invalid values no longer silently become defaults (for example copies=1 or portrait) or get clamped into a different print job. Missing/null optional fields retain their documented defaults.
- Paper dimensions now reject non-finite values explicitly; orientation is validated rather than treating every unknown string as portrait.
- Package now rejects blank directories and malformed/unsupported format types instead of treating a non-string format as the default PhotoCraft package. Illustrator path export validates the scope and output path instead of silently returning in-memory output when a malformed path was supplied.
- Color Lookup Tables export validates title and output path types/blank paths; previously invalid values could silently fall back to the document title or return an in-memory cube.
- ABR brush, image-brush and GRD gradient import now reject malformed `replace`/`select` flags before reading files or starting background work.
- Export As confirmation validates all supplied settings before remembering them or opening the destination picker, and rejects malformed selected-layer ID arrays instead of silently dropping invalid IDs.
- Added source regression cases for print, package, Illustrator export, LUT export, preset imports, and Export As validation. Tests have not been run.

- Print dialog defaults were checked against the actual UI seed: empty `printer` and `output` strings are intentional (default printer / no PDF destination) and remain valid; a regression source case covers the seeded Print dialog values. Manual `top`/`left` offsets retain their existing strict null rejection.


## File menu continuation — import notes, path validation, and File Info errors (2026-12-21)

**Branch:** `pixo-dev`.

### Concrete source fixes

- `File > Import > Notes…` was registered in the engine and menu catalogue, but the UI had no picker front-end. Invoking it without a path therefore fell through to the engine command, which requires a native path; the menu item could not perform the normal user-facing import flow.
- Added a filtered asynchronous picker for `.psd`, `.psb`, and `.pcraft`. The callback refocuses the document that was active when the picker opened, imports notes from the selected bytes through `notes_cmds::import_notes_from`, and synchronizes views. Explicit path-based invocations still fall through to the engine command.
- File Open, Video Frames to Layers, Variable Data Sets, Notes, Save, and Save As now validate an explicitly supplied `path` field. A wrong-type or whitespace-only path returns an actionable error instead of accidentally opening a picker or silently behaving like an omitted path. Missing and explicit-null paths retain the existing picker/default behavior.
- File Info no longer discards an engine error with `.ok()?`; the UI command now returns the actual error to the caller instead of silently disappearing.

### Source regression coverage added

- `file_commands_reject_malformed_paths_instead_of_opening_a_picker`
- `import_notes_menu_opens_a_filtered_file_picker`
- `file_info_dialog_reports_engine_errors_instead_of_silently_disappearing`

### Platform and verification boundaries

- Android's current file-dialog adapter still supports multi-file File Open and Save As, but explicitly cancels single-file Open requests and folder requests. Therefore Place, scripts, presets, Notes import, and folder-based Video Frames / export flows remain unavailable on Android until the adapter returns single-file bytes and a usable folder abstraction. The new Notes UI path does not claim to bypass that platform limitation.
- Android's Save As persistable URI grant correction remains source-only; provider compatibility and relaunch/save behavior still need device testing.
- WIA scanner/camera acquisition remains explicitly unavailable until the Windows WIA integration exists.
- Desktop file dialogs are asynchronous by design. This pass reviewed their request/reply lifecycle and the Windows print-specific code paths, but did not run native Windows picker, save-overwrite, or physical-printer tests.
- The new changes and regression cases are source edits only. **No tests, CI, builds, APK builds, or device checks were run.**


### Place Embedded / Place Linked parameter validation follow-up

- `PlaceInput::with_file` previously used `as_bool().unwrap_or(preference)` for `fit` and `smartObject`. A malformed caller value therefore silently selected a preference-dependent behavior and could change whether the placed image was resized or converted to a Smart Object.
- Both supplied options now require booleans (absent/null retain the existing preference defaults) and return a command-specific `BadParams` error before the place job is created.
- Extended `place_parameter_errors_name_the_embedded_or_linked_command` to cover malformed `fit` and `smartObject` for both Place Embedded and Place Linked.
- The existing non-panicking geometry test continues to cover malformed legacy `scale`/`center` values; those legacy fallback semantics were not changed in this patch.
- Source and test definitions only; tests remain unexecuted.


### WIA menu state correction

- The WIA command already reported `available: false`, but its command spec still reported the menu item enabled. That invited users to launch an acquisition flow that does not exist.
- The command now exposes an explicit unavailable enablement reason, so the menu item is disabled until WIA enumeration and transfer are implemented. The direct status command continues to report `available: false`.
- Extended the source test to assert both the disabled menu state and the unavailable response. Test not run.


## File menu reconciliation — Open As, EXR selection, Stack dialogs, and Android SAF (2026-12-21)

### Item-by-item File menu pass

Rechecked the 71 File-catalog rows (including separators) against the menu dispatch, shell-owned dialogs, engine command registry, and platform file-dialog adapter. Existing handlers for Open as Smart Object, Open EXR Parts, Save a Copy, Place Embedded/Linked, Print, and Export dialogs were confirmed in `view_cmds::dialogs` / `file_ui`; duplicate routes briefly explored in `menus::invoke` were removed rather than keeping two competing owners.

### Concrete fixes

- **Open As was routed to ordinary File Open.** The menu handler called `open_dialog_file()`, which opened files normally and never invoked `file.openAs`. It now uses a single-file picker and then calls the actual decoder-aware `file.openAs` command for native paths; content-based pickers use the exported `open_bytes_as` core. Added a source regression test that saves a PNG, chooses it through the picker, and checks the opened document/path.
- **Notes import picker filtering:** the real route is `analysis_ui::menu` (which runs before the generic File dispatcher). It now requests only PSD, PSB, and PhotoCraft files, refocuses the document that requested the picker, imports the notes, and opens the Notes panel after success. Added source tests for filter/contents handling and malformed explicit paths. This corrects the earlier exploratory duplicate branch: the duplicate in `menus::invoke` was not the route used for an ordinary menu click.
- **Load Files into Stack / Statistics dialog validation:** the dialog previously used `filter_map` and could silently discard malformed file-list entries; invalid source mode, booleans, and stack mode could also fall back to defaults. Confirmation now validates every supplied file entry, source mode, folder path, boolean option, and statistics mode before invoking the engine. Folder enumeration errors are surfaced in the status bar instead of being replaced with an empty list. Selected-row conversion now uses checked `usize` conversion.
- **Open EXR Parts parameter validation:** malformed `view` and `precomp` values previously defaulted, and malformed `part/<name>` / `group/<name>` flags were silently ignored. They now return command-specific parameter errors; empty selection names and non-boolean flags are rejected before file access. Added source regression cases.

### Android file-dialog parity

- The Android adapter currently implements multi-file Open through the normal Open inbox and Save As through the persistable document URI flow. It explicitly cancels single-file and folder requests; a multi-file Open reply is not delivered back to a command-specific dialog.
- To prevent menu actions from appearing usable and then silently falling into ordinary Open or cancellation, Android now disables the File menu routes that require those unsupported replies: Place Embedded/Linked, Open As, Open as Smart Object, Open EXR Parts, Video Frames to Layers, Variable Data Sets, Notes import, Scripts Browse, Load Files into Stack, and Statistics.
- This is an honest availability gate, not a replacement for SAF support. A future Android picker implementation must deliver the selected URI/bytes (and folder-tree grants where needed) to the original pending command rather than to the general Open inbox.
- Windows/desktop picker request/reply flow remains asynchronous in source. Native Windows overwrite, provider and physical-printer behavior still require runtime testing.

### Confirmed unavailable menu entry

- `File > Generate > Image Assets` has a catalogue row and stale checked-state plumbing, but no live engine or shell handler/export pipeline. The menu liveness gate therefore leaves it disabled; it is not counted as an implemented feature.

### Source regression coverage added

- Open As uses its own single-file picker and executes the Open As decoder command.
- Notes import requests the expected file extensions and restores the requesting document.
- Load Stack rejects malformed file arrays, source modes, booleans and stack modes.
- EXR Parts rejects malformed view/precomp/selection flags.
- Android-only menu availability checks cover the unsupported SAF routes.
- Image Assets is asserted not to have a live handler.

**Verification boundary:** all changes above are source edits and test definitions only. No test was executed, no CI was run, no Windows/Android build was produced, and no APK/device validation was performed. The full PIXO project audit is still not complete until remaining non-File tool families are reconciled and the deferred runtime/build/device verification is carried out.


## File menu continuation — Import, automation, and synchronous workload review (2026-12-21)

### Import routes confirmed and source correction

- \`File > Import > Variable Data Sets…\` is fronted by the CSV/text picker in \`menus/invoke.rs\`; it decodes UTF-8 strictly, refocuses the requesting document, and calls the engine's byte/text import path.
- \`File > Import > Notes…\` is fronted by \`analysis_ui::menu\` / the File shell picker, accepts PSD, PSB, and PCraft, refocuses the requesting document, and imports note data from the selected bytes.
- \`File > Import > Video Frames to Layers…\` asks for a folder. The engine imports a flat sequence of supported image files; a single animated GIF/WebP contributes all frames, and a multi-page TIFF contributes every page after page-chain validation. Frame count and retained-frame memory are bounded.
- The video sequence collector previously used \`filter_map\` on \`read_dir\`, silently discarding directory-entry errors. It now propagates a directory-read error instead of presenting an incomplete sequence as a successful import. Added \`image_sequence_collection_reports_directory_iteration_errors\`.
- \`File > Import > WIA Support…\` is deliberately disabled and reports \`available: false\`; Windows device enumeration and transfer are not implemented.
- Android continues to disable single-file and folder picker routes that its current SAF adapter cannot return to the requesting command. This is an availability limitation, not an engine import limitation.

### File dialogs and menu routing

- Reconciled the actual call order: \`invoke_shell_commands\` delegates to \`view_cmds::invoke\`, whose \`dialogs\` module owns Open As, Open as Smart Object, Open EXR Parts, Save a Copy, Place Embedded, and Place Linked. These routes already existed; a temporary duplicate route in \`menus/invoke.rs\` was reverted to preserve one owner.
- Open EXR Parts uses the EXR picker and a dynamic command form for part/group selection; the engine validates the view, precomp option, and every \`part/<name>\` / \`group/<name>\` boolean before opening.
- Existing menu tests cover single/multiple file picker requests, Place Embedded/Linked picker requests, Open As, Open as Smart Object, Save a Copy, and Android-only disabled routes. These tests remain unexecuted.

### Additional parameter validation fixes

- Place Embedded/Linked now reject malformed supplied \`scale\` values unless they are finite positive numbers, and reject malformed \`center\` values unless they contain exactly two finite coordinates. Missing/null values keep the documented defaults. Added malformed geometry cases to \`place_parameter_errors_name_the_embedded_or_linked_command\` and the non-panicking background-place test.
- Generate Image Assets already has a real engine command and export pipeline. Its menu item is live but disabled until Preferences > Plug-ins > Enable Generator is turned on. A stale UI test incorrectly treated \`is_live\` as preference enablement; it now asserts implementation liveness separately from the preference-driven enabled state.
- Generate Image Assets now rejects a non-boolean \`on\` value and an empty/non-string \`dir\` before changing the per-document toggle. Added \`image_assets_reject_malformed_toggle_and_output_directory\`.

### Automation coverage and performance risks

- File > Automate / Scripts commands have distinct implementations across \`file_cmds.rs\`, \`automate_cmds.rs\`, \`photo_cmds.rs\`, \`lens_cmds.rs\`, and \`web_cmds.rs\`: Fit Image, Conditional Mode Change, Batch, Contact Sheet II, Create/Run Droplet, Crop and Straighten Photos, Photomerge, Merge to HDR Pro, Lens Correction batch, Image Processor, Load Files into Stack, and Statistics.
- Source review shows that several potentially expensive operations still run inline in the menu command dispatch rather than registering a background \`jobs::run\` / \`run_stepped\` workload: Photomerge, Merge to HDR Pro, Lens Correction batch, Image Processor, Contact Sheet II, Statistics, Crop and Straighten Photos, and immediate/on-save Image Assets generation. On large inputs these paths can block the UI thread. This is a source-level responsiveness risk, **not a measured or reproduced freeze**; the fix requires converting the heavy computation into background jobs with safe snapshot/apply boundaries.
- The file/video and Image Assets parameter fixes above are source changes plus regression-test definitions only. No tests, CI, builds, APK builds, or device checks were run.

### Corrected status

- The earlier note claiming Image Assets had no live engine or shell handler was incorrect: \`web_cmds::specs()\` registers \`file.generate.imageAssets\`, and \`assets::image_assets\` implements it. The actual state is: implemented, menu-live, and preference-disabled by default.
- Full PIXO audit remains incomplete. Remaining work includes the deferred background-job conversion/responsiveness review, reconciliation of the other menu/tool families, and then the separately requested test, build, APK, and device verification phases.


## Variables and Image Rotation validation follow-up (2026-12-21)

### Data Sets and variable targets

- CSV import now rejects unterminated quoted fields, quotes embedded in unquoted fields, trailing non-whitespace text after a closing quote, and rows whose field count differs from the header. Quoted multiline values, escaped quotes, Unicode, BOM handling, LF/CRLF, and blank-record behavior are retained.
- Added source coverage for malformed quoting and ragged rows; invalid imports must leave existing Data Sets unchanged.
- Variable definitions now require Text Replacement to target a text layer and Pixel Replacement to target a raster pixel layer. Visibility variables may target any layer.
- Data Set values now reject duplicate variable entries, unknown or mismatched variable kinds, and blank Pixel Replacement paths. Applying a Data Set preflights every referenced layer and kind before changing any layer, so deleted or converted targets cannot produce a successful partial no-op.
- Added malformed-target, duplicate-value, and blank-pixel-path cases to the existing variable validation source tests. These tests remain unexecuted.

### Image Rotation — Arbitrary

- A malformed interpolation value was validated inside the document edit, after the session had queued sampler/symmetry transforms. With the default zero-degree angle, the early no-op return also bypassed interpolation validation entirely.
- Interpolation is now validated before the no-op return and before queuing the next-edit canvas map. The source regression case also checks that a rejected rotation does not remap Color Sampler points during the next unrelated edit.
- Source test only; not run.

**Verification boundary:** these are source changes and test definitions. No tests, CI, builds, APK builds, or device checks were run.


## View and Window panel interaction follow-up (2026-12-21)

- Reconciled Window panel menu ownership across panel docking, analysis UI, type panels, preset panels, the shell workspace UI, and the legacy panel aliases. The catalog entries are distributed across these owners; they are not all routed by the central View dispatcher.
- View toggles now reject malformed on values instead of treating them as a toggle request. Added source coverage for Show, Snap To, Extras, flip, pixel-aspect correction, pattern/pixel-art preview, and the Middle Eastern composer toggle.
- Modifier Keys validates show, shift, command, and alt before changing any state. Workspace Lock validates on. New Workspace validates its optional keyboard-shortcut/menu/toolbar booleans. Show Extras Options rejects non-object input and malformed checkbox values without partially changing the flags.
- Preset, Analysis (Measurement Log / Notes), and Type (Character Styles / Paragraph Styles / Glyphs) panel visibility now validates show; Type Style Options rejects non-integer/out-of-range style IDs.
- Added source regression tests for malformed toggle inputs and state preservation across these UI owners. The tests are not run.
- Panel Docking's own show/on parsing was already strict; it was left unchanged.

**Verification boundary:** this remains source-level review. No tests, CI, builds, APK builds, or device checks were run.


### Additional View/Window parameter edge cases

- The no-parameter check in Workspace and Analysis menu front ends previously treated every non-object JSON value as an empty parameter set. It now treats only null or an empty object as no parameters.
- Timeline, Preset, Analysis, Type, Panel Docking, Workspace, and View toggle owners now reject non-object command parameters instead of silently toggling. Timeline also accepts an explicit boolean show value.
- Check Spelling validates its optional UI and all-layers flags. The regression tests include non-object inputs as well as wrong-typed boolean values.
- These changes are source-only; the expanded UI tests have not been executed.


### Remaining View/File dialog edge cases

- Rulers, Grid, Guides, Snap, and Lock Guides now accept an explicit boolean on value or toggle when omitted; malformed or non-object payloads are rejected before state or ruler preferences change.
- The shared View dialog front end, File dialog front end, Liquify/Filter Gallery dialog front end, and Adaptive Wide Angle dialog front end now distinguish null/empty-object requests from malformed non-object payloads. This prevents invalid payloads from being mistaken for a request to open a dialog or toggle a setting.
- Added a File/Filter dialog regression test and View overlay toggle regression coverage. Tests remain unexecuted.


### Responsiveness inventory correction

- Photomerge **does** use the background job system for alignment, warping, and blending. It should not be counted among the synchronous freeze risks.
- Batch / Droplet file processing also uses the background job system.
- Print uses a background job for actual printer spooling; dry-run and file-output rendering remain synchronous.
- The remaining source-level synchronous risks from this pass are Merge to HDR Pro, Lens Correction batch, Contact Sheet II, Image Processor, Statistics, Crop and Straighten Photos, immediate/on-save Image Assets generation, Video Frames to Layers, and the Save / Export paths. Their command implementations do not register a background job in the inspected files.
- This is an implementation-path inventory, not a runtime benchmark. Whether a particular operation visibly stalls depends on input size, device, and the platform's scheduling.


## Notes tool and File › Import › Notes — source review (2026-12-21)

Reviewed `crates/engine/src/cmd/notes_cmds.rs`, `crates/ui-egui/src/tools/notes_import_tests.rs`, and the File-menu picker route in `crates/ui-egui/src/dialogs/file_ui.rs`.

- Notes are document annotations with add/edit/move/delete/list commands and history-backed mutations. Import appends notes from PSD, PSB, or PhotoCraft documents and adjusts positions to the destination canvas.
- The UI import path uses a filtered single-file picker and restores the requesting document after the asynchronous picker response; a source test covers the picker extensions and Notes panel opening.
- Fixed permissive parameter handling: malformed author/text/open fields on add/edit and malformed open/all/index/path values no longer silently fall back. Note indices are checked before conversion to the platform index type.
- Added a coordinate safety bound for note geometry so extreme finite values cannot create pathological annotation positions. Invalid operations are rejected before document mutation.
- Added source regression cases for malformed add/edit/delete fields and preservation of note data/history on rejection.
- **Verification:** source reviewed and tests added; tests have not been run. File picker/provider behavior has not been exercised on Android or Windows.

