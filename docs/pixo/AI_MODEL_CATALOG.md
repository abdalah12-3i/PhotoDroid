# PIXO AI model catalogue

A model is considered integrated only when its Android adapter, model integrity checks, UI workflow and result handling are present. Build and device inference still require the release gates at the end of this file.

## U²-Netp background removal

| Field | Value |
| --- | --- |
| Task | Salient foreground segmentation / background removal |
| Model ID | `u2netp-background-removal` |
| Artifact | `u2netp.onnx` |
| Download size | 4,574,861 bytes |
| SHA-256 | `309c8469258dda742793dce0ebea8e6dd393174f89934733ecc8b14c76f4ddd8` |
| License | Apache-2.0 |
| Attribution | U²-Net by Xuebin Qin et al.; ONNX mirror distributed by rembg |
| Source | https://huggingface.co/edgetools/u2netp/resolve/main/u2netp.onnx |

### Tensor contract

- Input: float32 `[1, 3, 320, 320]`, NCHW, RGB.
- Resize: bilinear to 320×320.
- Normalize with ImageNet means `[0.485, 0.456, 0.406]` and standard deviations `[0.229, 0.224, 0.225]`.
- Output: fused saliency mask of 320×320, resampled to source dimensions.
- The alpha cutout is added as an editable pixel layer to the unchanged source document after a document identity/revision check.

### Limitations

U²-Netp is a salient-object model, not a universal object detector or manga text-removal model. It can miss multiple equally important subjects, thin details, transparent objects and low-contrast boundaries. Review the result before continuing.

## Real-ESRGAN x2plus super-resolution

| Field | Value |
| --- | --- |
| Task | Neural 2× super-resolution |
| Model ID | `realesrgan-x2plus` |
| Artifact | `realesrgan-x2plus.onnx` |
| Approximate download size | 67.2 MB |
| SHA-256 | `4f17d96ebe9ece84257464c574d93a3cc3e7604da2097815e02952a1c84c1cb9` |
| License | BSD-3-Clause (upstream Real-ESRGAN) |
| Attribution | Xintao Wang et al., Real-ESRGAN |
| Source | https://huggingface.co/swyrocks/unfade-realesrgan-x2plus-onnx |
| License notice | [REAL_ESRGAN_BSD_3_CLAUSE.txt](../../third_party/licenses/REAL_ESRGAN_BSD_3_CLAUSE.txt) |

### Tensor contract and memory policy

- Input: float32 NCHW RGB in `[0, 1]`, input name `input`.
- Output: float32 NCHW RGB at twice the input dimensions, output name `output`.
- ONNX graph uses dynamic even dimensions; Android adapter uses fixed 64×64 tiles with overlap and central-region writes to avoid seams.
- Maximum source size in the Android adapter is 2 megapixels. The result is opened as a separate document; the source remains unchanged.
- The model is optional and downloaded only after the user explicitly selects Install. The exact SHA-256 is checked before promotion to the private model store.

### Limitations

Real-ESRGAN is computationally expensive on CPU-only phones and may invent or alter fine details, screentones and line art. The 2 MP cap is deliberate. Do not treat it as a lossless reconstruction or run it automatically on every page.

## Japanese manga text OCR

| Field | Value |
| --- | --- |
| Task | Japanese text recognition and text-region proposals |
| Runtime | Google ML Kit Japanese Text Recognition |
| Android artifact | `com.google.mlkit:text-recognition-japanese:16.0.1` |
| Inference | On-device; no image upload |
| Model delivery | Bundled with the APK by the Google ML Kit artifact (about 4 MB per script/architecture) |
| Terms | Google ML Kit Terms of Service: https://developers.google.com/ml-kit/terms |
| Output | Recognized text blocks and pixel bounding boxes |

The Android adapter exports the active document, runs Japanese OCR locally, and returns bounded text regions. The UI lets the user review and uncheck false positives such as sound effects. Removal creates a separate editable layer:
- White-out for speech bubbles and plain backgrounds.
- Content-Aware Fill with composite sampling for textured backgrounds.

OCR boxes are proposals, not ground truth. Sound effects, handwriting, vertical layout and decorative typography can be missed or incorrectly detected. The source layer is not overwritten.

## Non-neural fallback

The AI panel also exposes the engine's `PreserveDetails` resampler for 2× resizing. This is a conventional interpolation method, not neural super-resolution, and is labelled accordingly.

## Release gates

The adapters and workflows are present in source, but this does not prove a successful Android build or device inference. Before release:

1. Run all Rust, UI and Android tests on ARM64 and ARM32.
2. Build both APK variants and inspect the resulting artifacts.
3. Validate each model's actual tensor names, shapes and outputs on real devices.
4. Measure peak RSS, thermal behavior and latency on a low-memory ARM32 device and a stronger ARM64 device.
5. Check OCR accuracy on Japanese manga pages, including vertical text, bubbles, SFX and screentones.
6. Verify tiled upscale seams and line-art quality on representative scans.
7. Test cancellation, process death, low storage, corrupt downloads and model removal.
8. Keep the manual editor fully usable when models are absent or inference is refused.
