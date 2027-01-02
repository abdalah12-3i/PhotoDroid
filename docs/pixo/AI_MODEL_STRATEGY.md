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


## First candidate shortlist (experimental, not shipped)

These are evaluation starting points, not a claim that they are already integrated or fast
on every Android phone:

| Task | Candidate | Why it is worth testing | Caveat |
|---|---|---|---|
| Background removal / coarse subject mask | U²-Net small (U2NetP), ONNX | Small published ONNX package (~4.6 MB); Apache-2.0 model lineage. | Salient-object segmentation is not perfect hair/transparent-edge matting. Add mask refinement and compare against manga scans. |
| Object removal / inpainting | MI-GAN | Designed specifically as a mobile inpainting baseline; official implementation and weights provide MIT licensing information. | The official repository is a research implementation, not a ready-to-drop Android ONNX package. Export, operator support, package size and quality must be verified before adoption. |
| Anime / manga upscaling | Real-ESRGAN x4plus anime 6B | Official project identifies this as its smaller anime-image model and supports tiled inference in its tooling. | Convert and validate an Android-compatible model; verify the exact weight license and attribution separately from the source-code license. Tile seams and invented screentone details are release blockers. |
| Anime subject segmentation | ISNet-anime (evaluation candidate) | Available as a task-specific model in the rembg model catalogue. | Do not ship until the exact weights, redistribution terms, size and ONNX operator support are verified. |

Reference projects:
- U²-Net: https://github.com/xuebinqin/U-2-Net
- U2NetP ONNX distribution and model checksum: https://huggingface.co/nfa04/u2netp-onnx
- MI-GAN official mobile inpainting research: https://github.com/Picsart-AI-Research/MI-GAN
- MI-GAN weights license: https://github.com/Picsart-AI-Research/MI-GAN/blob/main/LICENSE-WEIGHTS
- Real-ESRGAN official model zoo and tiled inference notes: https://github.com/xinntao/Real-ESRGAN

## Runtime baseline decision

Prototype ONNX Runtime Mobile first because the current editor is a Rust NativeActivity and
ONNX Runtime offers Android CPU, XNNPACK and NNAPI execution providers. Start quantized
models on CPU/XNNPACK; test NNAPI only as a device-specific optimization. LiteRT remains
a benchmark alternative, not a second runtime to bundle by default. Shipping both runtimes
before measurements would unnecessarily increase APK size and maintenance cost.

The official ONNX Runtime mobile guidance notes that accelerator performance is model-
and-device-specific, and that graph partitioning can make NNAPI slower. This is why PIXO
must measure on the minimum supported device rather than assume GPU/NPU always wins.


## Implementation checkpoint — 2026-12-28

The repository currently contains AI planning and image-preparation primitives, not an end-to-end inference feature. In particular, the Android application has no connected ONNX Runtime/LiteRT session, no verified model installer, and no UI command that can invoke neural inference. The U²-Netp model is catalogued and its preprocessing/mask code is covered by crate tests, but no model bytes are shipped and no prediction can yet be executed by the editor.

The next implementation milestone is a small, isolated Android inference adapter plus a secure opt-in model installer. It must:
- verify the downloaded U²-Netp file's exact length and SHA-256 before atomic installation;
- keep downloads user initiated, cancellable and removable;
- expose a runtime capability check and a truthful unavailable state;
- allocate sessions only on tool entry and release native sessions/buffers on tool exit or low-memory;
- return a preview mask without modifying the source image;
- run on both supported Android ABIs and be measured on a low-memory ARM32-class device before enabling the UI.

Do not expose a working AI button until these conditions and the actual inference tests pass.

## Android integration checkpoint — 2027-01-02

The Android branch now contains:
- ONNX Runtime CPU inference for U²-Netp with checksum-verified opt-in installation and editable foreground-layer insertion.
- Japanese ML Kit OCR with reviewed text-region proposals and non-destructive white-out / Content-Aware Fill layers.
- Optional Real-ESRGAN x2plus ONNX package with SHA-256 verification, 64px tiled CPU inference, overlap-aware writes and a 2 MP input limit. Upscaled output opens as a separate document.
- SAF folder staging with depth, entry-count and total-byte limits.
- Android Place Linked staging in app-private cache; exporting a layered PSD/PSB embeds linked bytes by default.

These are source integrations, not release certification. The following remain mandatory and must not be inferred from code review:
- Successful ARM64 and ARM32 Android builds and all Rust/UI tests.
- Real device inference for U²-Netp, Japanese OCR and Real-ESRGAN x2plus.
- Peak memory, thermal and latency measurements on the minimum supported device.
- OCR quality checks on vertical manga text, SFX and screentones.
- Real-ESRGAN seam/line-art review and cancellation/low-storage tests.

The Real-ESRGAN package is large and CPU-intensive. It is optional, user-installed and capped at 2 MP input. The Preserve Details resize button remains a separate non-neural fallback. Neither method should be described as lossless.
