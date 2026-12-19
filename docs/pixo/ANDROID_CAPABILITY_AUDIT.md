# PIXO Android capability audit — first pass

Audit target: `pixo-dev` after the PIXO 1.0 scope commit.
This is a source-tree audit, not a claim that every workflow has been exercised on a physical phone.

## Existing foundations confirmed in source

The Android shell creates the shared `PhotocraftApp`, enables `phone_layout`, and uses the shared editor UI. The phone layout is selected for narrow windows and already has a touch-oriented chrome, tool strip, contextual options row, collapsible panel sheet, menu search, and 44-point touch targets.

| Area | Evidence in current source | First-pass status |
|---|---|---|
| Phone workspace | `crates/ui-egui/src/mobile.rs`, `apps/photocraft-android/src/shell.rs` | Implemented; requires device usability/performance validation |
| Touch gestures | `mobile.rs`, `touch_guard.rs`, `virtual_mouse.rs`, `virtual_input.rs` | Implemented; test edge cases on real Android devices |
| Brush/paint/eraser | `panels/toolbar.rs`, `tools/`, `brush_panel.rs` | Broad tool families exist; audit individual Android usability |
| Selection | marquee, lasso, magnetic lasso, object selection, quick selection, magic wand entries in `TOOL_SECTIONS` | Tool entries and UI implementations exist; verify runtime behavior per tool |
| Retouch | spot healing, remove, healing, patch, content-aware move, red-eye entries | Exists in shared editor; AI model capability must not be inferred from tool names |
| Vector and shapes | pen variants, anchor editing, path selection, shape tools | Shared editor modules exist |
| Text | type tools, type panels, bidi text and CJK font modules | Existing foundation; Arabic/Japanese mixed-script QA required |
| Layers and masks | layers, layer tree, mask thumbnails/properties, channels panels | Existing foundation; verify on-device interaction |
| Color and adjustments | color panels, histogram, adjustment editors, levels, curves, hue/saturation, gradient map, selective color | Existing shared modules |
| Filters and transforms | filter dialogs, smart filters, liquify, perspective and transform modules | Existing shared modules; mobile performance validation required |
| File workflows | Android intake/services, export dialogs, codecs and PSD modules | Import/export code exists; format compatibility and large-file limits need test coverage |
| Manga-specific workflow | reusable brush, selection, masks, retouch, text, curves/levels, threshold-like processing | No dedicated manga production studio confirmed yet; bubble-aware whitening, batch page pipeline, screentone tools and dedicated lettering workflow remain planned work |
| On-device AI | `crates/ai` currently contains task/runtime/model lifecycle abstractions and tile planning | Not a working inference integration: no shipped weights, model downloader, Android runtime adapter or editor-connected AI result pipeline confirmed |

## Android packaging finding

The current Android Gradle configuration sets `abiFilters 'arm64-v8a'` only. This may exclude devices whose Android userspace is 32-bit even if their processor supports 64-bit instructions. Do not add another ABI blindly: first establish the actual device ABI and confirm Rust/NDK dependencies can build it. The current `minSdk` is 29.

## PIXO identity changes in this pass

- Android launcher label is now PIXO in the default and Persian resource sets.
- The Android editor window title is now PIXO.
- The user will provide the final logo; do not replace the existing artwork with an invented mark.

## Next engineering order

1. Resolve installation compatibility with actual device ABI evidence and a fresh APK test.
2. Build a per-tool phone QA matrix and fix the most disruptive touch/layout issues.
3. Complete manga workflows as first-class non-destructive operations (bubble whitening, scan cleanup, redraw layers, screentone preservation, lettering and page batch handling).
4. Implement one real AI path end-to-end only after selecting and validating its model/runtime: model package -> inference -> cancellable preview -> new layer/mask -> undo/history.
5. Run low-memory, thermal, large-document, save/reopen and Arabic RTL regression tests.

## Evidence boundary

A source file or UI tool entry proves code exists, not that the feature is production-ready on Android. Every row above marked as existing still requires device-level QA. The AI section is deliberately marked incomplete until actual inference is integrated.
