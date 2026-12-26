# PIXO AI model catalogue

This file records model provenance and the exact preprocessing contract. A model is not shown as an available feature until a platform inference adapter is integrated and validated on the supported Android ABIs.

## First candidate: U²-Netp background removal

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
| Provenance card | https://huggingface.co/edgetools/u2netp |

The selected ONNX file is documented as a byte-for-byte mirror of the rembg U²-Netp release asset. The model is small enough for opt-in download and is not bundled in the APK.

### Tensor contract

- Input: float32 `[1, 3, 320, 320]`, NCHW, RGB.
- Resize: bilinear to 320×320.
- Normalize channels with ImageNet means `[0.485, 0.456, 0.406]` and standard deviations `[0.229, 0.224, 0.225]`.
- Output: saliency mask `[1, 1, 320, 320]`; resize bilinearly to the original image dimensions and clamp to [0, 1].
- Apply the mask to alpha on a new output layer; never overwrite source pixels.

### Known limitations

U²-Netp is a salient-object model, not a universal object detector or a manga text-removal model. It may miss multiple equally important subjects, thin details, transparent objects, or foreground/background boundaries with low contrast. The feature must expose a preview and allow the user to reject the result.

### Runtime decision

The Android inference adapter is not yet implemented. ONNX Runtime's official Android package supports both `armeabi-v7a` and `arm64-v8a`, but the standard Android AAR is large; a model-specific reduced runtime or another validated CPU backend must be evaluated before adding it to PIXO. The model metadata and Rust-side input/mask pipeline are implemented in `crates/ai/src/lib.rs`; this does not mean inference is available yet.

## Release gate

Before enabling the task in the UI:

1. Download only after explicit user action.
2. Write to a temporary file, verify exact byte length and SHA-256, then atomically promote it.
3. Keep the original image untouched and place the result on a separate layer or mask.
4. Support cancellation, progress, retry and removal of the downloaded model.
5. Release runtime sessions on low-memory warnings.
6. Validate output quality, memory use and responsiveness on a 3 GB-class ARM32 device and a stronger ARM64 device.
7. Keep the feature marked unavailable if the runtime or model validation fails.
