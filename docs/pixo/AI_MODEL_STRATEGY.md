# PIXO on-device AI model strategy

## Product rule

PIXO remains a complete manual editor when no model is installed, when the device has no
accelerator, or when the user is offline. AI is an optional tool family, not a startup
dependency. Model weights are not bundled into the base APK.

## Task-first model catalogue

Keep separate model packages for:
- background removal and alpha matting;
- subject/object segmentation;
- masked object removal (inpainting);
- super-resolution.

Do not assume one model is best at all four tasks. Evaluate candidates using the same
licensed test set, including manga line art, screentones, hair, transparent edges, text,
gradients and photographic textures. Reject models that erase thin strokes, invent text,
create halos, or damage unmasked pixels.

## Runtime decision

The Android app is a Rust NativeActivity today. Keep inference behind a small platform
adapter and benchmark LiteRT and ONNX Runtime Mobile before choosing a default. A
Java/Kotlin runtime bridge may be preferable to embedding a large native runtime in the
Rust binary; measure APK size, cold start, peak RSS, sustained latency, battery use and
accelerator stability on low-, mid- and high-tier devices.

Backend selection order is capability-based:
1. supported accelerator for the installed model;
2. another supported mobile runtime if available;
3. CPU fallback;
4. manual tool remains available if no backend is suitable.

FP16, INT8 and INT4 are model-specific choices, not universal quality guarantees. Keep
quantized packages separate and compare their visual quality against a reference model.

## Memory and image-size policy

- Register model metadata at startup; do not load weights or create inference sessions.
- Load a model only when its tool is first opened.
- Keep its session only while the user remains in that tool.
- Release sessions on tool exit, app backgrounding where appropriate, and OS low-memory
  callbacks. The platform adapter must release actual native buffers, not just update UI state.
- Avoid holding the full-resolution source, multiple full-size intermediates and model tensors
  simultaneously when a bounded working copy is sufficient.
- Process large images as overlapping tiles. Blend overlap regions to avoid seams. Tile
  geometry is implemented in photocraft-ai; pixel extraction, padding, blending and mask
  projection remain engine integration work.
- Preserve the original layer. AI output is a new layer or mask, previewed before commit.
  A mask limits the edit; unchanged source pixels must remain unchanged outside that mask.

## Model delivery

The base app contains only the catalogue and manual editing tools. Optional model packages
are downloaded individually after showing exact file size, checksum, license, supported
tasks, supported runtime and expected storage requirements. Verify checksums before install,
write to a temporary file, then atomically move into the model store. Provide pause/resume,
retry, cancel and delete. Never silently download model weights on mobile data.

## Privacy and safety

Inference should be on-device by default. Do not upload user images to a remote provider.
Any future remote provider must be a separately disclosed opt-in with clear data handling,
cost and API-key protections. Never embed provider secrets in the APK.

## Release gates

Before enabling a model:
- license and redistribution terms reviewed;
- model checksum and provenance recorded;
- benchmarked on the minimum supported Android device;
- peak memory and thermal behavior measured;
- output quality reviewed on manga and photo test sets;
- cancellation, low-memory and process-death behavior tested;
- model package can be removed without affecting the base editor.
