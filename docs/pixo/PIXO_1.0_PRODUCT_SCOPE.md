# PIXO 1.0 — Product Scope and Release Roadmap

> Product direction: a mobile-first, professional raster/vector image editor — a practical Photoshop-class workspace redesigned for touch. Manga cleaning, whitening, redraw and lettering are first-class workflows, not the app's only purpose.



## 0. Interface language and multilingual typography (release requirement)

- Android application chrome, menus, tool names, dialogs, onboarding and settings are English-only. Android must not auto-switch the editor UI based on the device locale.
- Text objects must preserve Unicode logical text and support paragraph direction per text object (LTR/RTL), not by mirroring the entire application chrome.
- Arabic typography must use a shaping-capable text path with correct joining, ligatures where appropriate, diacritics, line breaking and glyph fallback. Bidirectional text must correctly mix Arabic, Latin, numerals, punctuation and Japanese in one paragraph.
- RTL text alignment and writing direction are independent controls. Changing a text object's direction must not move toolbars, panels, menus or canvas controls.
- Required regression strings include Arabic-only, Arabic + Latin + digits, Arabic punctuation/brackets, Arabic with Japanese, diacritics, and multi-line paragraphs. Verify both editing caret movement and exported raster output.

## 0.1 Mobile tool discoverability

- Every engine tool exposed in the Android build must be reachable from an explicit, discoverable All Tools browser; no feature may depend solely on a hidden long-press gesture.
- The browser must group tools by category, provide search, show the current tool, and expose each tool's options. Keep the compact strip as a quick-access/favorites row, not the only tool navigator.
- Brush Settings and Brushes must be reachable from the mobile workspace without requiring a desktop-only menu or keyboard shortcut.

## 0.2 AI implementation gate

- AI tasks in scope: background removal, subject selection/masking, object removal/inpainting, upscaling and denoise/deblur assistance.
- Each task requires a real, redistributable model, recorded license/source/checksum, model download and storage management, a real Android inference backend, cancellation/progress, memory limits, tiled inference where appropriate, and non-destructive output to a new layer/mask with preview and undo.
- Do not label the existing orchestration primitives as working AI. A task stays marked Planned/Unavailable until its model and Android inference path are integrated and tested on both 32-bit Medium and 64-bit Strong builds.
- No paid API, cloud account, tracking or bundled large model weights. Model downloads are opt-in and occur only when the user selects an AI task.

## 1. Product principles

- **Editor first:** the canvas, layers, selections, masks, typography and export must be useful without AI, sign-in, cloud services or network access.
- **Touch-first, not desktop-shrunk:** reachable controls, gesture-safe canvas, contextual tool options, collapsible panels, large hit targets, stylus and finger support, optional keyboard shortcuts on tablets.
- **Non-destructive by default:** adjustment layers, masks, editable text/vector objects, reversible operations, previews before commit and reliable undo/redo.
- **Low-memory aware:** proxy previews, tiled processing, bounded decode, lazy resources, explicit memory budgets and graceful fallback on modest Android devices.
- **Open formats and portability:** preserve layered projects; provide common flattened exports; never trap user work in a proprietary cloud.
- **Honest AI:** no decorative AI buttons. A tool is enabled only when a real model/runtime path is installed, licensed, tested and connected to the document pipeline.

## 2. Core workspace and document management

- Home/recent projects, create-new presets, import, open, save, save-as, autosave and crash recovery.
- Canvas navigation: pinch zoom, two-finger pan, rotate view, fit/fill, navigator, rulers, guides, grids, snapping and pixel preview.
- Multi-document tabs and safe switching; duplicate document; artboards/canvases where supported.
- Project format retaining layers, masks, text, vector objects, metadata, color profile and edit history where feasible.
- Import: PNG, JPEG, WebP, GIF (frame handling), SVG, PSD/PSB where supported, TIFF and common camera formats subject to codec/device limits.
- Export: PNG, JPEG, WebP, TIFF and flattened preview; layered PSD interchange where supported; export scale, quality, transparency, color profile and metadata controls.
- Background save/export jobs with progress, cancel and clear error recovery.

## 3. Painting, drawing and retouching

- Brush, pencil, airbrush, ink pen, marker, pixel brush, eraser, soft/hard eraser, smudge, blur, sharpen, clone stamp, healing/repair and pattern stamp.
- Brush library: size, hardness, opacity, flow, spacing, angle, roundness, scatter, texture, dynamics, pressure, tilt, smoothing/stabilization, presets, import/export and per-tool defaults.
- Color: foreground/background, eyedropper, swatches, palettes, recent colors, RGB/HSV/HEX, alpha, gradients and color history.
- Symmetry: vertical, horizontal, radial and custom guides; rulers and perspective guides.
- Shape tools: line, rectangle, rounded rectangle, ellipse, polygon, star, custom path, fill and stroke.
- Vector pen: Bézier paths, add/delete/convert anchors, node editing, path operations, stroke/fill, alignment and transform.
- Retouch: dodge, burn, sponge, red-eye correction, blemish/heal, clone, content-aware patch where supported.
- Transform: move, scale, rotate, flip, skew, perspective, warp, liquify and transform handles with numeric controls.

## 4. Selection, masks and compositing

- Rectangular/elliptical marquee, freehand/polygon/magnetic lasso, quick selection, object/subject selection, magic wand and color-range selection.
- Add/subtract/intersect/invert, feather, expand/contract, smooth, border, refine edge and save/reload selections.
- Layer masks, vector masks where supported, clipping masks, alpha lock, transparency lock and mask painting.
- Blend modes, opacity, fill, grouping, clipping, layer effects and adjustment layers.
- Non-destructive adjustment families: levels, curves, exposure, brightness/contrast, hue/saturation, color balance, vibrance, black-and-white, gradient map, threshold, posterize, selective color and LUTs.
- Filters/effects: blur families, sharpen, noise, denoise, distortion, stylize, pixelate, halftone, vignette, chromatic effects and live preview. Exact availability depends on the existing engine and Android performance validation.

## 5. Layers, objects and layout

- Raster, text, vector, shape, adjustment and group layers; reorder, rename, duplicate, merge, link, lock, hide and color-label.
- Layer opacity/fill, blend mode, clipping, masks, thumbnails, multi-select and batch actions.
- Smart/non-destructive objects where the document engine supports them; linked/embedded asset handling.
- Align/distribute, guides, snapping, transform reference point, spacing and layer bounds.
- Timeline/frame support is a later optional capability, not a release blocker unless stable on Android.

## 6. Typography and lettering

- Editable text layers; font family, size, weight, style, tracking, leading, baseline, alignment, color, stroke, shadow and paragraph controls.
- Arabic RTL and bidirectional text correctness, mixed Arabic/Latin/Japanese text, shaping, punctuation and line wrapping.
- Font import and local font management with license notices; glyph fallback and missing-font warnings.
- Text on path/warp where supported; editable speech-bubble text and presets.
- Exported text must render consistently and remain editable in the project file.

## 7. Manga and comic production studio

- Scan/page import, page crop/straighten, deskew, dewarp/perspective correction, split/double-page handling and batch page processing.
- White/black point, levels/curves, threshold, grayscale, descreen, dust/noise cleanup and line-art preservation.
- Bubble whitening: manual brush/fill, contiguous region selection, boundary-aware fill, edge cleanup and mask-based edits.
- Gutter/panel and speech-bubble selection; manual polygon/Bézier redraw; shape tools for bubble borders and tails.
- Redraw workflow: clone/heal, patch, content-aware/inpainting assist, reference sampling and separate redraw layers.
- Screentone/halftone preservation, tone generation, tone density/angle/frequency controls and moiré-aware previews.
- Text removal and reconstruction must remain separate from the original art, with before/after preview and manual correction.
- Lettering: bubble-aware text layout, Arabic RTL, vertical Japanese text support where practical, font presets, stroke/outline and balloon fit.
- Page templates, batch actions, page ordering, project metadata and export presets for web/manga releases.
- No automated workflow may silently flatten or overwrite source pages.

## 8. AI tools — optional, task-specific and on-device by default

- Background removal with edge refinement and hair/line-art preservation.
- Subject/object selection and mask refinement.
- Object removal/inpainting restricted to a user-selected mask, with new-layer output and comparison preview.
- Upscaling/super-resolution with manga and photo model profiles, tiled processing and seam checks.
- Denoise/deblur and scan cleanup only after model quality and resource use are validated.
- Optional OCR/text-region detection as an assistive selection tool; no automatic translation or text replacement without user action.
- Model catalogue with exact size, checksum, license, supported ABI/runtime, expected RAM/storage, download pause/resume/cancel/delete and offline status.
- Lazy load/unload, CPU fallback, thermal/memory guardrails and cancellation. Never upload images by default or silently download weights over mobile data.
- Model packages are separate from the base APK. Every shipped model must pass provenance/license review and a representative photo + manga QA set.

## 9. Color, precision and output

- Color-managed canvas, ICC profiles, sRGB and other supported spaces; explicit conversion warnings.
- 8/16-bit workflows where supported by the engine and affordable on device.
- Histogram, RGB channels, sampling, color proof and before/after comparison.
- Export presets for social media, print, web images and manga pages; resize/resample, DPI metadata and transparent background.
- Batch export and predictable filenames; preserve originals and avoid accidental overwrite.

## 10. Mobile interaction and accessibility

- Adaptive compact workspace: bottom tool rail, contextual options, collapsible layer/properties panels and one-hand reachable actions.
- Customizable tool shortcuts/favorites and searchable tool drawer.
- Multi-touch gesture map with conflict prevention; stylus pressure/tilt where device supports it.
- Palm rejection strategy, pointer precision/magnifier, long-press context actions and undo gesture.
- Dark/light themes, scalable UI, localization, accessible labels and clear progress/error states.
- Tablet/landscape layout and optional keyboard/mouse support without compromising phone layout.

## 11. Reliability, privacy and extensibility

- Autosave/recovery, operation history, safe cancellation, corruption-resistant project writes and storage-space checks.
- Crash diagnostics opt-in, privacy-respecting local logs and user-controlled export of diagnostic reports.
- No account requirement, tracking, ads or cloud dependency for core editing.
- Plugin/extension architecture only after sandboxing, permissions and compatibility rules are designed.
- Documented shortcuts, file formats, model manifests, attribution and third-party licenses.

## 12. Delivery phases and release gates

### Phase A — Android foundation
- Verify supported Android versions, ABIs and actual device compatibility; resolve the current installability issue with evidence, not assumptions.
- Verify startup, file picker, save/export, permissions, keyboard, gestures, GPU fallback, memory pressure and crash recovery on real devices.
- Establish minimum-device performance budgets and CI coverage.

### Phase B — Editing parity audit
- Map every existing engine/UI feature to the scope above.
- Classify each as: working on Android, needs touch adaptation, needs Android implementation, unsupported, or deferred.
- Fix high-impact editing defects before adding parallel implementations.

### Phase C — Touch-first production workflows
- Prioritize layers, brush/eraser, selection/masks, transform, typography, color adjustments, export and manga cleaning.
- Add focused UI tests and document-level regression tests for every workflow.

### Phase D — AI integration
- Prototype one model per task; benchmark size, cold start, peak RSS, latency, battery and output quality.
- Integrate runtime behind an adapter; add real model package management and document-safe result layers/masks.
- Do not enable a task in release UI until it passes the model release gates.

### Phase E — Release polish
- User-provided PIXO logo and brand assets; app name/package identity review.
- Arabic localization and RTL QA; onboarding/help; sample documents; privacy and license screens.
- Test on low-memory phone, mid-range phone and tablet; verify install/upgrade/uninstall and project migration.
- Publish release notes, checksums, supported-device matrix and known limitations.

## 13. Definition of done for PIXO 1.0

- The core editor works offline with no AI models installed.
- No primary tool is a placeholder; disabled capabilities explain why they are unavailable.
- User edits are reversible and original content is protected by layers/masks or explicit confirmation.
- Projects reopen without losing supported editable content.
- Import/export, crash recovery, Arabic typography, touch gestures and memory handling pass release tests.
- Every AI tool shipped has a real compatible model, verified license, measured resource profile and quality review.
- APK installation is verified on the declared minimum Android configuration and at least one real device.
- The release is not declared complete based only on a successful CI build.

## 14. Explicit non-goals for the first release

- Bundling large model weights into the APK.
- Requiring a paid API, account, cloud upload or subscription for editing.
- Claiming every desktop feature is mobile-ready without device testing.
- Enabling experimental tools as if they were production-ready.
