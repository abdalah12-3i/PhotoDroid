//! Lightweight, runtime-agnostic AI orchestration primitives.
//!
//! This crate does not bundle model weights or select a native inference runtime.
//! Android currently provides an optional ONNX Runtime adapter for U²-Netp foreground extraction;
//! additional AI tasks remain capability-gated until their models and device costs are validated.
//! The editor remains usable offline when no optional model is installed.

use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum AiTask {
    BackgroundRemoval,
    SubjectSelection,
    ObjectRemoval,
    Upscaling,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeBackend {
    LiteRt,
    OnnxRuntime,
    Cpu,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Quantization {
    Fp32,
    Fp16,
    Int8,
    Int4,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModelSpec {
    pub id: String,
    pub task: AiTask,
    pub file_name: String,
    pub download_bytes: u64,
    pub input_edge: u32,
    pub quantization: Quantization,
    pub supported_backends: Vec<RuntimeBackend>,
}

/// Immutable provenance for a redistributable model. The model file is downloaded
/// only after the user explicitly chooses the corresponding AI task.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ModelManifest {
    pub id: &'static str,
    pub file_name: &'static str,
    pub source_url: &'static str,
    pub sha256: &'static str,
    pub download_bytes: u64,
    pub license: &'static str,
    pub attribution: &'static str,
}

/// U²-Net small: a compact salient-subject model used for the first offline background-removal path.
/// The ONNX artifact is a byte-for-byte mirror of the upstream rembg release asset.
pub const U2NETP_MANIFEST: ModelManifest = ModelManifest {
    id: "u2netp-background-removal",
    file_name: "u2netp.onnx",
    source_url: "https://huggingface.co/edgetools/u2netp/resolve/main/u2netp.onnx",
    sha256: "309c8469258dda742793dce0ebea8e6dd393174f89934733ecc8b14c76f4ddd8",
    download_bytes: 4_574_861,
    license: "Apache-2.0",
    attribution: "U²-Net by Xuebin Qin et al.; ONNX mirror from rembg",
};

/// Runtime-independent model metadata for U²-Netp. No model bytes are bundled in the APK.
pub fn u2netp_model_spec() -> ModelSpec {
    ModelSpec {
        id: U2NETP_MANIFEST.id.to_owned(),
        task: AiTask::BackgroundRemoval,
        file_name: U2NETP_MANIFEST.file_name.to_owned(),
        download_bytes: U2NETP_MANIFEST.download_bytes,
        input_edge: 320,
        quantization: Quantization::Fp32,
        supported_backends: vec![RuntimeBackend::OnnxRuntime],
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModelState {
    NotInstalled,
    Installed,
    Loading,
    Ready(RuntimeBackend),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModelError {
    UnknownModel,
    NotInstalled,
    InvalidTransition,
    NoSupportedBackend,
}

/// Metadata catalogue and lifecycle state. Model weights and native sessions belong to
/// the platform adapter, so merely opening PIXO never allocates model memory.
#[derive(Default)]
pub struct ModelManager {
    models: BTreeMap<String, ModelSpec>,
    states: BTreeMap<String, ModelState>,
}

impl ModelManager {
    pub fn register(&mut self, spec: ModelSpec, installed: bool) {
        let id = spec.id.clone();
        self.states.insert(
            id.clone(),
            if installed { ModelState::Installed } else { ModelState::NotInstalled },
        );
        self.models.insert(id, spec);
    }

    pub fn state(&self, id: &str) -> Option<ModelState> {
        self.states.get(id).copied()
    }

    pub fn spec(&self, id: &str) -> Option<&ModelSpec> {
        self.models.get(id)
    }

    pub fn choose_backend(
        &self,
        id: &str,
        available: &[RuntimeBackend],
    ) -> Result<RuntimeBackend, ModelError> {
        let spec = self.models.get(id).ok_or(ModelError::UnknownModel)?;
        for preferred in [RuntimeBackend::LiteRt, RuntimeBackend::OnnxRuntime] {
            if available.contains(&preferred) && spec.supported_backends.contains(&preferred) {
                return Ok(preferred);
            }
        }
        if available.contains(&RuntimeBackend::Cpu)
            && spec.supported_backends.contains(&RuntimeBackend::Cpu)
        {
            return Ok(RuntimeBackend::Cpu);
        }
        Err(ModelError::NoSupportedBackend)
    }

    pub fn begin_load(&mut self, id: &str) -> Result<(), ModelError> {
        let state = self.states.get_mut(id).ok_or(ModelError::UnknownModel)?;
        match state {
            ModelState::Installed => {
                *state = ModelState::Loading;
                Ok(())
            }
            ModelState::NotInstalled => Err(ModelError::NotInstalled),
            ModelState::Loading | ModelState::Ready(_) => Err(ModelError::InvalidTransition),
        }
    }

    pub fn finish_load(&mut self, id: &str, backend: RuntimeBackend) -> Result<(), ModelError> {
        let spec = self.models.get(id).ok_or(ModelError::UnknownModel)?;
        if !spec.supported_backends.contains(&backend) {
            return Err(ModelError::NoSupportedBackend);
        }
        let state = self.states.get_mut(id).ok_or(ModelError::UnknownModel)?;
        if *state != ModelState::Loading {
            return Err(ModelError::InvalidTransition);
        }
        *state = ModelState::Ready(backend);
        Ok(())
    }

    /// Release a runtime session but keep the downloaded package installed.
    pub fn unload(&mut self, id: &str) -> Result<(), ModelError> {
        let state = self.states.get_mut(id).ok_or(ModelError::UnknownModel)?;
        match state {
            ModelState::Ready(_) | ModelState::Loading => {
                *state = ModelState::Installed;
                Ok(())
            }
            ModelState::Installed | ModelState::NotInstalled => Err(ModelError::InvalidTransition),
        }
    }

    /// Called by the platform adapter after an OS low-memory notification.
    pub fn on_low_memory(&mut self) {
        for state in self.states.values_mut() {
            if matches!(*state, ModelState::Ready(_) | ModelState::Loading) {
                *state = ModelState::Installed;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TileRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Errors while preparing or applying the first background-removal model.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SegmentationError {
    EmptyImage,
    InvalidImageBuffer,
    InvalidMaskBuffer,
    DimensionOverflow,
}

/// Resize an RGB image to U²-Netp's 320×320 NCHW input and apply ImageNet normalization.
/// Input is tightly packed RGB8; the model card specifies RGB, float32, NCHW.
pub fn u2netp_preprocess_rgb(rgb: &[u8], width: u32, height: u32) -> Result<Vec<f32>, SegmentationError> {
    if width == 0 || height == 0 {
        return Err(SegmentationError::EmptyImage);
    }
    let source_pixels = (width as usize).checked_mul(height as usize).ok_or(SegmentationError::DimensionOverflow)?;
    let source_bytes = source_pixels.checked_mul(3).ok_or(SegmentationError::DimensionOverflow)?;
    if rgb.len() != source_bytes {
        return Err(SegmentationError::InvalidImageBuffer);
    }

    const EDGE: usize = 320;
    const PIXELS: usize = EDGE * EDGE;
    const MEAN: [f32; 3] = [0.485, 0.456, 0.406];
    const STD: [f32; 3] = [0.229, 0.224, 0.225];
    let mut output = vec![0.0; PIXELS * 3];
    for y in 0..EDGE {
        let sy = (((y as f32 + 0.5) * height as f32 / EDGE as f32) - 0.5).clamp(0.0, height.saturating_sub(1) as f32);
        let y0 = sy.floor() as usize;
        let y1 = (y0 + 1).min(height as usize - 1);
        let fy = sy - y0 as f32;
        for x in 0..EDGE {
            let sx = (((x as f32 + 0.5) * width as f32 / EDGE as f32) - 0.5).clamp(0.0, width.saturating_sub(1) as f32);
            let x0 = sx.floor() as usize;
            let x1 = (x0 + 1).min(width as usize - 1);
            let fx = sx - x0 as f32;
            let dst = y * EDGE + x;
            for channel in 0..3 {
                let sample = |px: usize, py: usize| -> f32 {
                    rgb[(py * width as usize + px) * 3 + channel] as f32 / 255.0
                };
                let top = sample(x0, y0) * (1.0 - fx) + sample(x1, y0) * fx;
                let bottom = sample(x0, y1) * (1.0 - fx) + sample(x1, y1) * fx;
                let value = top * (1.0 - fy) + bottom * fy;
                output[channel * PIXELS + dst] = (value - MEAN[channel]) / STD[channel];
            }
        }
    }
    Ok(output)
}

/// Upscale a U²-Netp 320×320 saliency output to the original image's alpha-mask dimensions.
pub fn u2netp_mask_to_alpha(mask: &[f32], width: u32, height: u32) -> Result<Vec<u8>, SegmentationError> {
    if width == 0 || height == 0 {
        return Err(SegmentationError::EmptyImage);
    }
    const EDGE: usize = 320;
    if mask.len() != EDGE * EDGE {
        return Err(SegmentationError::InvalidMaskBuffer);
    }
    let pixels = (width as usize).checked_mul(height as usize).ok_or(SegmentationError::DimensionOverflow)?;
    let mut alpha = vec![0u8; pixels];
    for y in 0..height as usize {
        let sy = (((y as f32 + 0.5) * EDGE as f32 / height as f32) - 0.5).clamp(0.0, (EDGE - 1) as f32);
        let y0 = sy.floor() as usize;
        let y1 = (y0 + 1).min(EDGE - 1);
        let fy = sy - y0 as f32;
        for x in 0..width as usize {
            let sx = (((x as f32 + 0.5) * EDGE as f32 / width as f32) - 0.5).clamp(0.0, (EDGE - 1) as f32);
            let x0 = sx.floor() as usize;
            let x1 = (x0 + 1).min(EDGE - 1);
            let fx = sx - x0 as f32;
            let top = mask[y0 * EDGE + x0] * (1.0 - fx) + mask[y0 * EDGE + x1] * fx;
            let bottom = mask[y1 * EDGE + x0] * (1.0 - fx) + mask[y1 * EDGE + x1] * fx;
            let value = (top * (1.0 - fy) + bottom * fy).clamp(0.0, 1.0);
            alpha[y * width as usize + x] = (value * 255.0).round() as u8;
        }
    }
    Ok(alpha)
}

/// Apply a grayscale alpha mask to tightly packed RGBA8 pixels without changing RGB values.
pub fn apply_alpha_mask_rgba(rgba: &mut [u8], alpha: &[u8]) -> Result<(), SegmentationError> {
    let expected = alpha.len().checked_mul(4).ok_or(SegmentationError::DimensionOverflow)?;
    if rgba.len() != expected {
        return Err(SegmentationError::InvalidImageBuffer);
    }
    for (pixel, mask) in rgba.chunks_exact_mut(4).zip(alpha.iter().copied()) {
        pixel[3] = ((pixel[3] as u16 * mask as u16 + 127) / 255) as u8;
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TileError {
    EmptyImage,
    InvalidTileSize,
    InvalidOverlap,
}

/// Plan overlapping tiles without allocating image buffers. Edge tiles are anchored to
/// the far edge so the full image is covered without out-of-bounds padding.
pub fn plan_tiles(
    width: u32,
    height: u32,
    tile_edge: u32,
    overlap: u32,
) -> Result<Vec<TileRect>, TileError> {
    if width == 0 || height == 0 {
        return Err(TileError::EmptyImage);
    }
    if tile_edge == 0 {
        return Err(TileError::InvalidTileSize);
    }
    if overlap >= tile_edge {
        return Err(TileError::InvalidOverlap);
    }

    let mut tiles = Vec::new();
    let step = tile_edge - overlap;
    let mut y: u32 = 0;
    loop {
        let tile_y = if y.saturating_add(tile_edge) >= height {
            height.saturating_sub(tile_edge)
        } else {
            y
        };
        let tile_height = tile_edge.min(height - tile_y);
        let mut x: u32 = 0;
        loop {
            let tile_x = if x.saturating_add(tile_edge) >= width {
                width.saturating_sub(tile_edge)
            } else {
                x
            };
            let tile_width = tile_edge.min(width - tile_x);
            let rect = TileRect { x: tile_x, y: tile_y, width: tile_width, height: tile_height };
            if !tiles.contains(&rect) {
                tiles.push(rect);
            }
            if tile_x + tile_width >= width {
                break;
            }
            x = tile_x + step;
        }
        if tile_y + tile_height >= height {
            break;
        }
        y = tile_y + step;
    }
    Ok(tiles)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_model() -> ModelSpec {
        ModelSpec {
            id: "remove-bg-int8".into(),
            task: AiTask::BackgroundRemoval,
            file_name: "remove-bg.onnx".into(),
            download_bytes: 12_000_000,
            input_edge: 512,
            quantization: Quantization::Int8,
            supported_backends: vec![RuntimeBackend::OnnxRuntime, RuntimeBackend::Cpu],
        }
    }

    #[test]
    fn model_load_and_unload_is_lazy() {
        let mut manager = ModelManager::default();
        manager.register(sample_model(), true);
        assert_eq!(manager.state("remove-bg-int8"), Some(ModelState::Installed));
        manager.begin_load("remove-bg-int8").expect("installed model loads");
        manager.finish_load("remove-bg-int8", RuntimeBackend::OnnxRuntime).expect("backend supported");
        assert_eq!(manager.state("remove-bg-int8"), Some(ModelState::Ready(RuntimeBackend::OnnxRuntime)));
        manager.unload("remove-bg-int8").expect("session released");
        assert_eq!(manager.state("remove-bg-int8"), Some(ModelState::Installed));
    }

    #[test]
    fn low_memory_releases_live_sessions() {
        let mut manager = ModelManager::default();
        manager.register(sample_model(), true);
        manager.begin_load("remove-bg-int8").expect("installed model loads");
        manager.finish_load("remove-bg-int8", RuntimeBackend::OnnxRuntime).expect("backend supported");
        manager.on_low_memory();
        assert_eq!(manager.state("remove-bg-int8"), Some(ModelState::Installed));
    }

    #[test]
    fn backend_falls_back_to_cpu() {
        let mut manager = ModelManager::default();
        manager.register(sample_model(), true);
        assert_eq!(
            manager.choose_backend("remove-bg-int8", &[RuntimeBackend::LiteRt, RuntimeBackend::Cpu]),
            Ok(RuntimeBackend::Cpu)
        );
    }

    #[test]
    fn tiling_covers_small_and_large_images() {
        let one = plan_tiles(300, 200, 512, 32).expect("valid image");
        assert_eq!(one, vec![TileRect { x: 0, y: 0, width: 300, height: 200 }]);

        let many = plan_tiles(1800, 1200, 512, 64).expect("valid image");
        assert!(many.iter().any(|tile| tile.x == 0 && tile.y == 0));
        assert!(many.iter().any(|tile| tile.x + tile.width == 1800));
        assert!(many.iter().any(|tile| tile.y + tile.height == 1200));
    }

    #[test]
    fn u2netp_manifest_is_pinned_and_small() {
        assert_eq!(U2NETP_MANIFEST.license, "Apache-2.0");
        assert_eq!(U2NETP_MANIFEST.download_bytes, 4_574_861);
        assert_eq!(U2NETP_MANIFEST.sha256.len(), 64);
        let spec = u2netp_model_spec();
        assert_eq!(spec.input_edge, 320);
        assert_eq!(spec.quantization, Quantization::Fp32);
        assert_eq!(spec.task, AiTask::BackgroundRemoval);
    }

    #[test]
    fn u2netp_preprocessing_is_nchw_and_normalized() {
        let rgb = vec![128u8; 8 * 4 * 3];
        let input = u2netp_preprocess_rgb(&rgb, 8, 4).expect("valid RGB input");
        assert_eq!(input.len(), 3 * 320 * 320);
        assert!(input.iter().all(|value| value.is_finite()));
        assert!(input.iter().all(|value| *value > -3.0 && *value < 3.0));
    }

    #[test]
    fn u2netp_mask_resizes_and_applies_non_destructively_to_alpha() {
        let mask = vec![0.75f32; 320 * 320];
        let alpha = u2netp_mask_to_alpha(&mask, 2, 1).expect("valid model output");
        assert_eq!(alpha.len(), 2);
        assert!(alpha.iter().all(|value| *value >= 190 && *value <= 192));
        let mut rgba = vec![20, 40, 60, 255, 10, 30, 50, 128];
        apply_alpha_mask_rgba(&mut rgba, &alpha).expect("matching alpha mask");
        assert_eq!(&rgba[..3], &[20, 40, 60]);
        assert_eq!(&rgba[4..7], &[10, 30, 50]);
        assert!(rgba[3] >= 190 && rgba[3] <= 192);
        assert!(rgba[7] >= 95 && rgba[7] <= 97);
    }

    #[test]
    fn u2netp_pipeline_rejects_mismatched_buffers() {
        assert_eq!(u2netp_preprocess_rgb(&[0, 0, 0], 2, 2), Err(SegmentationError::InvalidImageBuffer));
        assert_eq!(u2netp_mask_to_alpha(&[0.0; 4], 2, 2), Err(SegmentationError::InvalidMaskBuffer));
        let mut rgba = vec![0; 8];
        assert_eq!(apply_alpha_mask_rgba(&mut rgba, &[255]), Err(SegmentationError::InvalidImageBuffer));
    }

    #[test]
    fn rejects_invalid_tile_parameters() {
        assert_eq!(plan_tiles(0, 100, 512, 32), Err(TileError::EmptyImage));
        assert_eq!(plan_tiles(100, 100, 0, 0), Err(TileError::InvalidTileSize));
        assert_eq!(plan_tiles(100, 100, 64, 64), Err(TileError::InvalidOverlap));
    }
}
