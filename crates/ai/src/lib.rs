//! Lightweight, runtime-agnostic AI orchestration primitives.
//!
//! This crate does not bundle model weights or select a native inference runtime.
//! Android runtime integration must be measured on representative devices before enablement.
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
    fn rejects_invalid_tile_parameters() {
        assert_eq!(plan_tiles(0, 100, 512, 32), Err(TileError::EmptyImage));
        assert_eq!(plan_tiles(100, 100, 0, 0), Err(TileError::InvalidTileSize));
        assert_eq!(plan_tiles(100, 100, 64, 64), Err(TileError::InvalidOverlap));
    }
}
