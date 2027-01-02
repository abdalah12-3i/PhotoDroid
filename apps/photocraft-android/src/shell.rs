//! The eframe app on Android: starts the shared UI on the activity, and each frame gives it what
//! the platform knows (picked files, system bars, the keyboard) and lays it out around them.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use photocraft_doc::diag;
use photocraft_engine::Session;
use photocraft_ui_egui::theme::ThemeKind;
use photocraft_ui_egui::{ExportSettings, PhotocraftApp, notices};
use winit::platform::android::activity::AndroidApp;

use crate::perf_log::FrameLog;
use crate::platform;
use crate::protocol;
use crate::services::{self, Dirs, Link};
use crate::{crash_report, intake, ui_state};

/// How often frames come while something is still arriving (picked files, the keyboard's size).
const POLL_INTERVAL: Duration = Duration::from_millis(100);
/// After launch, keep polling this long: the system reports its bars a moment after the window.
const SETTLE_TIME: Duration = Duration::from_secs(3);

/// Start PhotoCraft on the activity and run until it closes.
pub fn run(app: AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("PIXO"));
    crate::crash_guard::install_hook(record_panic);
    let Some(root) = app.internal_data_path() else {
        log::error!("PhotoCraft has no app-private storage, so it can't start");
        return;
    };
    platform::set_activity(app.activity_as_ptr());
    let dirs = Dirs::new(root);
    // The activity creates Download/PhotoDroid/Fonts and Download/PhotoDroid/log through
    // MediaStore. A persisted, user-granted SAF tree lets its font worker read files that a file
    // manager placed there; no broad all-files permission is requested.
    log::info!("PhotoCraft user folder: Download/PhotoDroid");
    // The system font scan can take seconds: run it off the UI thread. The user folder is loaded
    // on a second worker once the shared engine exists (see `warm_user_fonts`).
    photocraft_ui_egui::type_tool::warm_fonts();
    crash_report::set_root(dirs.root());
    let shell_root = dirs.root().to_path_buf();
    // eframe restores the saved window and panel layout before our code runs; drop a layout that
    // would abort startup (see `ui_state`).
    let layout = dirs.root().join("ui.ron");
    ui_state::sanitize(Some(layout.as_path()));
    let mut options = eframe::NativeOptions { android_app: Some(app), persistence_path: Some(layout), ..Default::default() };
    // The adapter's real texture limits, so large documents stay on the GPU.
    photocraft_ui_egui::gpu_canvas::use_adapter_limits(&mut options.wgpu_options.wgpu_setup);
    let result = eframe::run_native(
        "PIXO",
        options,
        Box::new(move |cc| {
            let link = Link::new(cc.egui_ctx.clone());
            let font_dir = dirs.fonts();
            warm_user_fonts(font_dir.clone(), cc.egui_ctx.clone());
            let font_ctx = cc.egui_ctx.clone();
            let svc = services::services(&dirs, &link);
            PhotocraftApp::setup_context(&cc.egui_ctx, ThemeKind::Pro);
            let mut photo = PhotocraftApp::new(Session::new(), svc);
            // No window decorations on Android: the app's own top bar is the only bar.
            photo.custom_titlebar = false;
            photo.integrated_titlebar = false;
            photo.background_jobs = true;
            // Phones get the phone layout (`photocraft_ui_egui::mobile`) when the window is narrow.
            photo.phone_layout = true;
            photo.set_theme(&cc.egui_ctx, ThemeKind::Pro);
            // Brush presets load in the background and attach when they arrive.
            photo.services.preset_store = Some(photocraft_engine::preset_store::open_dir_async(dirs.presets()));
            if let Some(render_state) = cc.wgpu_render_state.clone() {
                photo.set_wgpu(render_state);
            }
            if let Some(saved_cores) = crash_report::load_cpu_cores(dirs.root()) {
                photocraft_doc::cpu::set_active_cores(saved_cores);
            }
            let debug_on = crash_report::debug_enabled(dirs.root());
            diag::set_enabled(debug_on);
            if debug_on {
                diag::note(|| {
                    format!(
                        "PhotoCraft {} started ({})",
                        env!("CARGO_PKG_VERSION"),
                        photocraft_doc::cpu::diag_summary()
                    )
                });
                // A run that did not end normally left its log (see `crash_report`): save it in log/ now.
                if let Some((name, bytes)) = crash_report::begin(dirs.root()) {
                    let saved = photo.services.write.as_mut().map(|write| write(name.as_str(), bytes.as_slice()));
                    match saved {
                        Some(Ok(())) => diag::note(|| format!("the last run did not end normally: its log is saved as {name}")),
                        Some(Err(e)) => log::warn!("PhotoCraft: the last run's log could not be saved: {e}"),
                        None => {}
                    }
                }
            } else {
                diag::clear();
                crash_report::set_debug_enabled(dirs.root(), false);
                if let Some(cb) = photo.services.set_debug_log.as_mut() {
                    let _ = cb(false);
                }
            }
            Ok(Box::new(AndroidShell {
                app: photo,
                link,
                started: Instant::now(),
                frames: FrameLog::default(),
                frame_started: None,
                frame_work: Duration::ZERO,
                root: shell_root,
                font_dir,
                font_ctx,
                last_insets_px: [0; 4],
                last_insets_diag: String::new(),
                ai_panel_open: false,
                ai_status_text: "Model status not checked".into(),
                ai_job_counter: 0,
                ai_source_doc_id: None,
                ai_ocr_source_doc_id: None,
                ai_ocr_size: None,
                ai_ocr_regions: Vec::new(),
                ai_upscale_source_doc_id: None,
                ai_busy: false,
            }))
        }),
    );
    if let Err(e) = result {
        log::error!("PhotoCraft stopped: {e}");
    }
}

/// Registers the user's Fonts directory without stalling startup. `warm_fonts` may still be
/// scanning the operating system's fonts; taking the shared engine waits for that worker, then
/// adds this directory and wakes the UI so its generation-keyed family list is rebuilt.
fn warm_user_fonts(dir: PathBuf, ctx: egui::Context) {
    let worker_dir = dir.clone();
    let worker = std::thread::Builder::new().name("photocraft-user-fonts".into()).spawn(move || {
        let staged = worker_dir.to_string_lossy().into_owned();
        let synced = platform::call("sync_fonts", &staged).and_then(|reply| protocol::parse_reply(&reply));
        if let Err(e) = synced {
            log::warn!("PhotoCraft could not read Download/PhotoDroid/Fonts: {e}");
            return;
        }
        let engine = photocraft_text::shared();
        let mut engine = engine.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let count = engine.fonts.load_font_dir(&worker_dir);
        drop(engine);
        log::info!("PhotoCraft loaded {count} font candidate(s) from Download/PhotoDroid/Fonts");
        ctx.request_repaint();
    });
    if let Err(e) = worker {
        log::warn!("PhotoCraft could not start the user font scan for Download/PhotoDroid/Fonts: {e}");
    }
}

/// The panic hook's record (see `crash_guard`): the panic goes into the diagnostic log, and the log's copy in
/// app-private storage is kept, so the panic is in the file even if the app does not get to save it.
fn record_panic(message: &str) {
    if !diag::enabled() {
        return;
    }
    if let Some(text) = diag::record_panic(message) {
        crash_report::keep_panic_copy(text.as_bytes());
    }
}

#[derive(Clone, Debug)]
struct OcrRegion {
    text: String,
    /// [left, top, right, bottom] in source-image pixels.
    bounds: [f32; 4],
    selected: bool,
}

/// The UI, plus the platform state it can't ask for itself.
struct AndroidShell {
    app: PhotocraftApp,
    link: Link,
    started: Instant,
    /// Frame timing for the diagnostic log (see `perf_log`).
    frames: FrameLog,
    /// When the current frame's logic started, and the time its logic and UI have taken so far.
    frame_started: Option<Instant>,
    frame_work: Duration,
    /// App-private storage, where the run's mark is (see `crash_report`).
    root: PathBuf,
    /// Private staging copy refreshed from Download/PhotoDroid/Fonts by the activity.
    font_dir: PathBuf,
    /// Wakes the UI after the background font scan, including a scan triggered by a new SAF grant.
    font_ctx: egui::Context,
    /// Last known system bar & IME insets in device pixels `[top, bottom, left, right]`.
    last_insets_px: [i32; 4],
    /// Last logged diagnostic breakdown from `PhotoCraftActivity` (`insets_diag`).
    last_insets_diag: String,
    ai_panel_open: bool,
    ai_status_text: String,
    ai_job_counter: u64,
    /// Document identity captured when the current AI job was started.
    ai_source_doc_id: Option<(photocraft_doc::DocId, u64)>,
    /// Document identity and revision captured when Japanese OCR started.
    ai_ocr_source_doc_id: Option<(photocraft_doc::DocId, u64)>,
    ai_ocr_size: Option<[u32; 2]>,
    ai_ocr_regions: Vec<OcrRegion>,
    /// Source identity captured before starting Real-ESRGAN; stale results are discarded.
    ai_upscale_source_doc_id: Option<(photocraft_doc::DocId, u64)>,
    /// A native AI worker is running; keep polling its event queue without user input.
    ai_busy: bool,
}

impl Drop for AndroidShell {
    /// Finish any queued recovery write before marking the run clean. An abrupt process kill may
    /// not run Drop, which is why revisions are also queued continuously while editing.
    fn drop(&mut self) {
        self.flush_recovery();
        self.link.stop_diagnostic_worker();
        crash_report::finish(&self.root);
    }
}

impl AndroidShell {
    fn flush_recovery(&mut self) {
        let Some(flush) = self.app.services.flush_autosaves.as_mut() else { return };
        for (id, revision, result) in flush() {
            if let Err(e) = result {
                log::warn!("PhotoCraft could not finish recovery save for document {id}, revision {revision}: {e}");
            }
        }
    }

    /// Load and validate a private Japanese OCR result. Coordinates are kept in source-image
    /// pixels and are scaled to the current document only when the user confirms removal.
    fn accept_ai_ocr_result(&mut self, path: String) {
        self.ai_busy = false;
        if !protocol::is_ai_ocr_result_path(&self.root, &path) {
            self.ai_ocr_source_doc_id = None;
            self.link.notify(true, "Japanese OCR returned an unexpected result reference.");
            return;
        }
        let parsed = std::fs::read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|contents| serde_json::from_str::<serde_json::Value>(&contents).map_err(|error| error.to_string()));
        let _ = std::fs::remove_file(&path);
        let parsed = match parsed {
            Ok(value) => value,
            Err(error) => {
                self.ai_ocr_source_doc_id = None;
                self.link.notify(true, format!("Could not read Japanese OCR results: {error}"));
                return;
            }
        };
        let width = parsed.get("width").and_then(serde_json::Value::as_u64).unwrap_or(0);
        let height = parsed.get("height").and_then(serde_json::Value::as_u64).unwrap_or(0);
        if width == 0 || height == 0 || width.saturating_mul(height) > 20_000_000 {
            self.ai_ocr_source_doc_id = None;
            self.link.notify(true, "Japanese OCR returned invalid image dimensions.");
            return;
        }
        let Some(blocks) = parsed.get("blocks").and_then(serde_json::Value::as_array) else {
            self.ai_ocr_source_doc_id = None;
            self.link.notify(true, "Japanese OCR result has no text regions.");
            return;
        };
        if blocks.len() > 2_000 {
            self.ai_ocr_source_doc_id = None;
            self.link.notify(true, "Japanese OCR returned too many text regions.");
            return;
        }
        let mut regions = Vec::with_capacity(blocks.len());
        for block in blocks {
            let text = block.get("text").and_then(serde_json::Value::as_str).unwrap_or_default().trim();
            let number = |key: &str| block.get(key).and_then(serde_json::Value::as_f64).filter(|n| n.is_finite()).map(|n| n as f32);
            let (Some(x0), Some(y0), Some(x1), Some(y1)) = (number("x"), number("y"), number("right"), number("bottom")) else { continue };
            if text.is_empty() || x1 <= x0 || y1 <= y0 {
                continue;
            }
            regions.push(OcrRegion { text: text.to_string(), bounds: [x0.max(0.0), y0.max(0.0), x1.min(width as f32), y1.min(height as f32)], selected: true });
        }
        let source_is_active = self.ai_ocr_source_doc_id.is_some_and(|(id, revision)| {
            self.app.session.active().is_some_and(|state| state.doc.id == id && state.revision == revision)
        });
        if !source_is_active {
            self.ai_ocr_source_doc_id = None;
            self.link.notify(true, "The document changed while Japanese OCR was running; the results were discarded.");
            return;
        }
        self.ai_ocr_size = Some([width as u32, height as u32]);
        self.ai_ocr_regions = regions;
        let count = self.ai_ocr_regions.len();
        self.ai_status_text = format!("Japanese OCR found {count} text region(s). Review the regions before removing text.");
        self.link.notify(false, self.ai_status_text.clone());
    }

    /// Take in what the activity reported since the last frame: picked files go to the UI's inbox,
    /// failures and notes become notices, and committed keyboard text joins this frame's egui input.
    fn pump(&mut self, raw_input: &mut egui::RawInput) {
        loop {
            let line = match platform::call("poll", "") {
                Ok(line) => line,
                Err(e) => {
                    self.link.notify(true, e);
                    break;
                }
            };
            if line.is_empty() {
                break;
            }
            match protocol::parse_event(&line) {
                Some(protocol::Event::Descriptor { name, fd }) => {
                    self.read_picked(name, Source::Descriptor(platform::take_descriptor(fd)));
                }
                Some(protocol::Event::File { name, path }) => self.read_picked(name, Source::Copy(path)),
                Some(protocol::Event::Error { name, message }) => {
                    if name == "Japanese OCR" {
                        self.ai_busy = false;
                        self.ai_ocr_source_doc_id = None;
                        self.ai_ocr_regions.clear();
                    } else if name == "AI upscaler" {
                        self.ai_busy = false;
                        self.ai_upscale_source_doc_id = None;
                    } else if name == "Folder picker" {
                        self.link.fail_open_folder(message);
                        continue;
                    }
                    let text = if name.is_empty() { message } else { format!("{name}: {message}") };
                    self.link.notify(true, text);
                }
                Some(protocol::Event::Done) => self.link.set_picking(false),
                Some(protocol::Event::SaveAs { name, uri }) => self.link.resolve_save_as(name, uri),
                Some(protocol::Event::SingleFile { name, path }) => self.link.resolve_open_single(name, path),
                Some(protocol::Event::SingleDone) => self.link.cancel_open_single(),
                Some(protocol::Event::Folder { path }) => self.link.resolve_open_folder(path),
                Some(protocol::Event::FolderDone) => self.link.cancel_open_folder(),
                Some(protocol::Event::SingleError { name, message }) => {
                    let message = if name.is_empty() { message } else { format!("{name}: {message}") };
                    self.link.fail_open_single(message);
                }
                Some(protocol::Event::FontsChanged) => {
                    warm_user_fonts(self.font_dir.clone(), self.font_ctx.clone());
                }
                Some(protocol::Event::AiModel { id, status }) => {
                    let message = match status.as_str() {
                        "installed" => format!("AI model {id} is installed and checksum-verified."),
                        "removed" => format!("AI model {id} was removed."),
                        _ => format!("AI model {id}: {status}"),
                    };
                    let error = status.starts_with("error:");
                    self.ai_busy = false;
                    self.ai_status_text = message.clone();
                    self.link.notify(error, message);
                }
                Some(protocol::Event::AiResult { id, result }) => {
                    self.ai_busy = false;
                    if id == "error" {
                        self.ai_source_doc_id = None;
                        self.ai_status_text = format!("AI segmentation failed: {result}");
                        self.link.notify(true, self.ai_status_text.clone());
                    } else if id == "foreground-cutout" && protocol::is_ai_result_path(&self.root, &result) {
                        let source_is_active = self.ai_source_doc_id.take().is_some_and(|(doc_id, revision)| {
                            self.app.session.active().is_some_and(|state| state.doc.id == doc_id && state.revision == revision)
                        });
                        if !source_is_active {
                            let _ = std::fs::remove_file(&result);
                            self.ai_status_text = "The source document changed while AI was running; the cutout was discarded.".into();
                            self.link.notify(true, self.ai_status_text.clone());
                        } else {
                            let placement = std::fs::read(&result)
                                .map_err(|error| error.to_string())
                                .and_then(|bytes| photocraft_engine::file_cmds::place_bytes(
                                    &mut self.app.session,
                                    "AI foreground.png",
                                    bytes,
                                    None,
                                    &serde_json::json!({"fit": false, "smartObject": false, "frame": false}),
                                ).map_err(|error| error.to_string()));
                            let _ = std::fs::remove_file(&result);
                            match placement {
                                Ok(_) => {
                                    self.app.sync_views();
                                    self.ai_status_text = "Transparent foreground added as an editable pixel layer.".into();
                                    self.link.notify(false, self.ai_status_text.clone());
                                }
                                Err(error) => {
                                    self.ai_status_text = format!("Could not add the AI foreground layer: {error}");
                                    self.link.notify(true, self.ai_status_text.clone());
                                }
                            }
                        }
                    } else {
                        self.ai_source_doc_id = None;
                        self.ai_status_text = "AI returned an unexpected result reference.".into();
                        self.link.notify(true, self.ai_status_text.clone());
                    }
                }

                Some(protocol::Event::AiOcrResult { path }) => self.accept_ai_ocr_result(path),
                Some(protocol::Event::AiUpscaleResult { path }) => self.accept_ai_upscale_result(path),
                Some(protocol::Event::Text(text)) => raw_input.events.push(egui::Event::Text(text)),
                Some(protocol::Event::Key { name, pressed, repeat }) => {
                    if let Some(key) = android_key(&name) {
                        raw_input.events.push(egui::Event::Key {
                            key,
                            physical_key: None,
                            pressed,
                            repeat,
                            modifiers: egui::Modifiers::default(),
                        });
                    } else {
                        log::warn!("PhotoCraft: unknown Android editing key {name:?}");
                    }
                }
                Some(protocol::Event::KeyboardStatus(message)) => {
                    diag::note(move || format!("Android keyboard: {message}"));
                }
                None => log::warn!("PhotoCraft: unexpected event from the activity: {line:?}"),
            }
        }
        for message in self.link.take_messages() {
            let _ = notices::post(&mut self.app, "PhotoDroid", vec![message.text], message.error, None);
        }
    }

    /// Read a picked file on a worker thread, then hand its bytes to the UI's inbox. The UI thread
    /// never opens or reads a file itself, however large the document is.
    fn read_picked(&self, name: String, source: Source) {
        let copy = match &source {
            Source::Copy(path) => Some(path.clone()),
            Source::Descriptor(_) => None,
        };
        let link = self.link.clone();
        let label = name.clone();
        let worker = std::thread::Builder::new().name("photocraft-read".into()).spawn(move || match read_source(source) {
            Ok(bytes) => link.deliver(name, bytes),
            Err(e) => link.notify(true, format!("{name} could not be read: {e}")),
        });
        if let Err(e) = worker {
            // The thread never ran, so nothing else will remove the app-cache copy.
            if let Some(path) = copy {
                let _ = std::fs::remove_file(path);
            }
            self.link.notify(true, format!("{label} could not be read: {e}"));
        }
    }
}

/// Translate the protocol's stable editing-key names without exposing Android keycodes to egui.
fn android_key(name: &str) -> Option<egui::Key> {
    match name {
        "Backspace" => Some(egui::Key::Backspace),
        "Delete" => Some(egui::Key::Delete),
        "Enter" => Some(egui::Key::Enter),
        "ArrowLeft" => Some(egui::Key::ArrowLeft),
        "ArrowRight" => Some(egui::Key::ArrowRight),
        "ArrowUp" => Some(egui::Key::ArrowUp),
        "ArrowDown" => Some(egui::Key::ArrowDown),
        "Tab" => Some(egui::Key::Tab),
        "Escape" => Some(egui::Key::Escape),
        "Home" => Some(egui::Key::Home),
        "End" => Some(egui::Key::End),
        "PageUp" => Some(egui::Key::PageUp),
        "PageDown" => Some(egui::Key::PageDown),
        _ => None,
    }
}

/// Where a picked file's bytes come from: a descriptor the picker opened, or the copy the activity
/// made in app cache for a provider that gave none.
enum Source {
    Descriptor(std::fs::File),
    Copy(String),
}

/// Reads a picked file's bytes. An app-cache copy is removed once it has been read, whatever the
/// outcome.
fn read_source(source: Source) -> std::io::Result<Vec<u8>> {
    match source {
        Source::Descriptor(mut file) => read_open(&mut file),
        Source::Copy(path) => {
            let bytes = std::fs::File::open(&path).and_then(|mut file| read_open(&mut file));
            let _ = std::fs::remove_file(&path);
            bytes
        }
    }
}

fn read_open(file: &mut std::fs::File) -> std::io::Result<Vec<u8>> {
    let size = file.metadata().map(|m| m.len()).unwrap_or(0);
    intake::read_to_bytes(file, size)
}

impl AndroidShell {
    /// The system bars and the soft keyboard, in egui points: the parts the UI keeps clear of.
    /// Keeps the last known value in effect if a JNI poll ever fails, and records full diagnostic
    /// details when `.txt` logging is enabled.
    fn system_insets(&mut self, ctx: &egui::Context, raw_input: &egui::RawInput) -> egui::SafeAreaInsets {
        let native_ppp = raw_input
            .viewports
            .get(&raw_input.viewport_id)
            .and_then(|v| v.native_pixels_per_point)
            .or_else(|| ctx.native_pixels_per_point());
        let per_point = native_ppp
            .map_or_else(|| ctx.pixels_per_point(), |n| n * ctx.zoom_factor())
            .max(f32::EPSILON);

        if let Ok(reply) = platform::call("insets", "")
            && let Ok(payload) = protocol::parse_reply(&reply)
            && let Some(px) = protocol::parse_insets(&payload)
        {
            let changed = px != self.last_insets_px;
            self.last_insets_px = px;
            if diag::enabled() && (changed || self.last_insets_diag.is_empty()) {
                let detail = platform::call("insets_diag", "")
                    .ok()
                    .and_then(|r| protocol::parse_reply(&r).ok())
                    .unwrap_or_default();
                if changed || detail != self.last_insets_diag {
                    self.last_insets_diag = detail.clone();
                    let [top, bottom, left, right] = px;
                    diag::note(move || {
                        format!(
                            "Android insets updated: px=(top={top}, bottom={bottom}, left={left}, right={right}) ppp={per_point:.2} pt=(top={:.1}, bottom={:.1}, left={:.1}, right={:.1}) [{detail}]",
                            top.max(0) as f32 / per_point,
                            bottom.max(0) as f32 / per_point,
                            left.max(0) as f32 / per_point,
                            right.max(0) as f32 / per_point,
                        )
                    });
                }
            }
        }

        let [top, bottom, left, right] = self.last_insets_px;
        let points = |pixels: i32| pixels.max(0) as f32 / per_point;
        egui::SafeAreaInsets(egui::epaint::MarginF32 {
            left: points(left),
            right: points(right),
            top: points(top),
            bottom: points(bottom),
        })
    }
}


impl AndroidShell {
    /// Export the active canvas and start the bundled, on-device Japanese recognizer.
    fn start_japanese_ocr(&mut self) {
        let Some(state) = self.app.session.active() else {
            self.ai_status_text = "Open an image before running Japanese OCR.".into();
            return;
        };
        let Some(export) = self.app.services.export.as_ref() else {
            self.ai_status_text = "PNG export is unavailable.".into();
            return;
        };
        let (doc_id, revision, bytes) = match export(&state.doc, "japanese-ocr-source.png", &ExportSettings::default()) {
            Ok((bytes, _)) => (state.doc.id, state.revision, bytes),
            Err(error) => {
                self.ai_status_text = format!("Could not prepare the OCR image: {error}");
                return;
            }
        };
        self.ai_job_counter = self.ai_job_counter.wrapping_add(1);
        let name = format!("ai-ocr-{}.png", self.ai_job_counter);
        let dir = self.root.join("ai-inputs");
        if let Err(error) = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(dir.join(&name), bytes)) {
            self.ai_status_text = format!("Could not stage the OCR image: {error}");
            return;
        }
        self.ai_ocr_regions.clear();
        self.ai_ocr_size = None;
        self.ai_ocr_source_doc_id = Some((doc_id, revision));
        match platform::call("ai_ocr", &name).and_then(|reply| protocol::parse_reply(&reply)) {
            Ok(reply) if reply == "queued" => {
                self.ai_busy = true;
                self.ai_status_text = "Japanese OCR is running locally…".into();
            }
            Ok(_) => {
                self.ai_ocr_source_doc_id = None;
                self.ai_status_text = "Japanese OCR did not start.".into();
            }
            Err(error) => {
                self.ai_ocr_source_doc_id = None;
                let _ = std::fs::remove_file(dir.join(&name));
                self.ai_status_text = format!("Japanese OCR error: {error}");
            }
        }
    }

    /// Apply only the OCR regions the user kept. White fill is the manga-friendly default;
    /// Content-Aware Fill is available for textured backgrounds and remains non-generative.
    fn remove_japanese_text(&mut self, content_aware: bool) {
        let Some((source_id, source_revision)) = self.ai_ocr_source_doc_id else {
            self.ai_status_text = "Run Japanese OCR first.".into();
            return;
        };
        let Some(state) = self.app.session.active() else {
            self.ai_status_text = "The source document is no longer open.".into();
            return;
        };
        if state.doc.id != source_id || state.revision != source_revision {
            self.ai_ocr_source_doc_id = None;
            self.ai_ocr_regions.clear();
            self.ai_status_text = "The source document changed; scan it again before removing text.".into();
            return;
        }
        let Some([source_width, source_height]) = self.ai_ocr_size else {
            self.ai_status_text = "OCR image dimensions are unavailable.".into();
            return;
        };
        let Some(layer_id) = state.active_layer else {
            self.ai_status_text = "Select a pixel layer before removing text.".into();
            return;
        };
        if !state.doc.layer(layer_id).is_some_and(|layer| matches!(layer.content, photocraft_doc::LayerContent::Raster(_))) {
            self.ai_status_text = "Select an unlocked pixel layer before removing text.".into();
            return;
        }
        if state.doc.effective_locks(layer_id).pixels || state.doc.effective_locks(layer_id).all {
            self.ai_status_text = "Unlock the active pixel layer before removing text.".into();
            return;
        }
        let canvas = state.doc.bounds();
        let regions: Vec<[f32; 4]> = self.ai_ocr_regions.iter().filter(|region| region.selected).map(|region| region.bounds).collect();
        if regions.is_empty() {
            self.ai_status_text = "Select at least one OCR text region.".into();
            return;
        }
        let sx = canvas.width() as f32 / source_width as f32;
        let sy = canvas.height() as f32 / source_height as f32;
        let mut first_region = true;
        for (index, region) in regions.iter().enumerate() {
            let pad = ((region[3] - region[1]) * 0.06).max(1.5);
            let x0 = (canvas.x0 as f32 + region[0] * sx - pad * sx).clamp(canvas.x0 as f32, canvas.x1 as f32);
            let y0 = (canvas.y0 as f32 + region[1] * sy - pad * sy).clamp(canvas.y0 as f32, canvas.y1 as f32);
            let x1 = (canvas.x0 as f32 + region[2] * sx + pad * sx).clamp(canvas.x0 as f32, canvas.x1 as f32);
            let y1 = (canvas.y0 as f32 + region[3] * sy + pad * sy).clamp(canvas.y0 as f32, canvas.y1 as f32);
            if x1 <= x0 || y1 <= y0 {
                continue;
            }
            let params = serde_json::json!({
                "points": [[x0, y0], [x1, y0], [x1, y1], [x0, y1]],
                "mode": if first_region { "replace" } else { "add" },
                "antiAlias": false,
                "feather": 0
            });
            if let Err(error) = self.app.run("select.lasso", params) {
                self.ai_status_text = format!("Could not select OCR region {}: {error}", index + 1);
                return;
            }
            first_region = false;
        }
        if first_region {
            self.ai_status_text = "No valid OCR regions remain inside the canvas.".into();
            return;
        }
        // Keep the source artwork untouched: all whiteout or patch pixels live on a new,
        // separately editable layer above the source. Content-Aware Fill samples the composite.
        if let Err(error) = self.app.run("layer.new.layer", serde_json::json!({"name":"OCR Text Removal"})) {
            self.ai_status_text = format!("Could not create the non-destructive removal layer: {error}");
            return;
        }
        let command = if content_aware { "edit.contentAwareFill" } else { "edit.fill" };
        let params = if content_aware {
            serde_json::json!({"sampling":"auto","sampleAllLayers":true,"colorAdaptation":"default","rotationAdaptation":"none","scale":false,"mirror":false,"output":"current"})
        } else {
            serde_json::json!({"contents":"white"})
        };
        match self.app.run(command, params) {
            Ok(_) => {
                self.ai_ocr_regions.clear();
                self.ai_ocr_source_doc_id = None;
                self.ai_ocr_size = None;
                self.ai_status_text = if content_aware {
                    "Selected Japanese text regions were removed with Content-Aware Fill.".into()
                } else {
                    "Selected Japanese text regions were filled with white on the active layer.".into()
                };
            }
            Err(error) => self.ai_status_text = format!("Text removal failed: {error}"),
        }
    }

    /// Export the active canvas and start a bounded, tiled Real-ESRGAN x2 job.
    fn start_ai_upscale(&mut self) {
        let Some(state) = self.app.session.active() else {
            self.ai_status_text = "Open an image before AI upscaling.".into();
            return;
        };
        let Some(export) = self.app.services.export.as_ref() else {
            self.ai_status_text = "PNG export is unavailable.".into();
            return;
        };
        let (doc_id, revision, bytes) = match export(&state.doc, "realesrgan-source.png", &ExportSettings::default()) {
            Ok((bytes, _)) => (state.doc.id, state.revision, bytes),
            Err(error) => {
                self.ai_status_text = format!("Could not prepare the upscale image: {error}");
                return;
            }
        };
        self.ai_job_counter = self.ai_job_counter.wrapping_add(1);
        let name = format!("ai-upscale-{}.png", self.ai_job_counter);
        let dir = self.root.join("ai-inputs");
        if let Err(error) = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(dir.join(&name), bytes)) {
            self.ai_status_text = format!("Could not stage the upscale image: {error}");
            return;
        }
        self.ai_upscale_source_doc_id = Some((doc_id, revision));
        match platform::call("ai_upscale", &name).and_then(|reply| protocol::parse_reply(&reply)) {
            Ok(reply) if reply == "queued" => {
                self.ai_busy = true;
                self.ai_status_text = "Real-ESRGAN x2 is running on-device. The result will open as a new document.".into();
            }
            Ok(_) => {
                self.ai_upscale_source_doc_id = None;
                self.ai_status_text = "AI upscaling did not start.".into();
            }
            Err(error) => {
                self.ai_upscale_source_doc_id = None;
                let _ = std::fs::remove_file(dir.join(&name));
                self.ai_status_text = format!("AI upscale error: {error}");
            }
        }
    }

    fn accept_ai_upscale_result(&mut self, path: String) {
        self.ai_busy = false;
        if !protocol::is_ai_upscale_result_path(&self.root, &path) {
            self.ai_upscale_source_doc_id = None;
            self.link.notify(true, "AI upscaler returned an unexpected result reference.");
            return;
        }
        let source_is_active = self.ai_upscale_source_doc_id.take().is_some_and(|(doc_id, revision)| {
            self.app.session.active().is_some_and(|state| state.doc.id == doc_id && state.revision == revision)
        });
        if !source_is_active {
            let _ = std::fs::remove_file(&path);
            self.ai_status_text = "The source document changed while upscaling; the result was discarded.".into();
            self.link.notify(true, self.ai_status_text.clone());
            return;
        }
        self.ai_status_text = "Real-ESRGAN x2 finished; opening the upscaled copy in a new document.".into();
        self.read_picked("AI upscaled 2×.png".to_string(), Source::Copy(path));
    }

    /// Use the engine's memory-guarded Preserve Details resampler for a non-neural 2×
    /// enlargement. The UI labels it honestly: it is high-quality interpolation, not AI SR.
    fn upscale_active_document(&mut self) {
        let Some(state) = self.app.session.active() else {
            self.ai_status_text = "Open an image before upscaling.".into();
            return;
        };
        let bounds = state.doc.bounds();
        let Some(width) = bounds.width().checked_mul(2) else {
            self.ai_status_text = "The 2× width would overflow.".into();
            return;
        };
        let Some(height) = bounds.height().checked_mul(2) else {
            self.ai_status_text = "The 2× height would overflow.".into();
            return;
        };
        match self.app.run("image.imageSize", serde_json::json!({
            "width": width,
            "height": height,
            "units": "px",
            "resample": "preserveDetails"
        })) {
            Ok(_) => self.ai_status_text = format!("Upscaled to {width} × {height} px with Preserve Details resampling (non-neural)."),
            Err(error) => self.ai_status_text = format!("Upscale refused: {error}"),
        }
    }

    /// Android-only entry point for the on-device AI tools.
    fn ai_panel(&mut self, ctx: &egui::Context) {
        if !self.ai_panel_open {
            egui::Area::new(egui::Id::new("ai-tools-launcher"))
                .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-12.0, 12.0))
                .show(ctx, |ui| {
                    if ui.button("AI Tools").clicked() {
                        self.ai_panel_open = true;
                    }
                });
            return;
        }
        let mut open = self.ai_panel_open;
        egui::Window::new("AI Tools")
            .open(&mut open)
            .default_width(260.0)
            .show(ctx, |ui| {
                ui.label("On-device foreground extraction");
                ui.weak("U²-Netp · Apache-2.0 · Xuebin Qin et al.");
                ui.weak("Saliency-based cutout; not OCR or manga text removal.");
                ui.label(self.ai_status_text.as_str());
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(!self.ai_busy, egui::Button::new("Check model")).clicked() {
                        match platform::call("ai_model_status", "").and_then(|r| protocol::parse_reply(&r)) {
                            Ok(status) => self.ai_status_text = format!("Model: {status}"),
                            Err(error) => self.ai_status_text = format!("Status error: {error}"),
                        }
                    }
                    if ui.add_enabled(!self.ai_busy, egui::Button::new("Install model")).clicked() {
                        match platform::call("ai_model_install", "").and_then(|r| protocol::parse_reply(&r)) {
                            Ok(reply) if reply == "queued" => {
                                self.ai_busy = true;
                                self.ai_status_text = "Model download queued…".into();
                            }
                            Ok(_) => self.ai_status_text = "Model is already installed.".into(),
                            Err(error) => {
                                self.ai_busy = false;
                                self.ai_status_text = format!("Install error: {error}");
                            }
                        }
                    }
                    if ui.add_enabled(!self.ai_busy, egui::Button::new("Remove model")).clicked() {
                        match platform::call("ai_model_remove", "").and_then(|r| protocol::parse_reply(&r)) {
                            Ok(_) => {
                                self.ai_busy = true;
                                self.ai_status_text = "Model removal queued…".into();
                            }
                            Err(error) => {
                                self.ai_busy = false;
                                self.ai_status_text = format!("Removal error: {error}");
                            }
                        }
                    }
                });
                ui.separator();
                if ui.add_enabled(!self.ai_busy, egui::Button::new("Scan Japanese text (offline OCR)")).clicked() {
                    self.start_japanese_ocr();
                }
                if !self.ai_ocr_regions.is_empty() {
                    ui.separator();
                    ui.label(format!("Japanese OCR · {} detected regions", self.ai_ocr_regions.len()));
                    egui::ScrollArea::vertical().max_height(190.0).show(ui, |ui| {
                        for region in &mut self.ai_ocr_regions {
                            ui.checkbox(&mut region.selected, region.text.as_str());
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("White out selected text").clicked() {
                            self.remove_japanese_text(false);
                        }
                        if ui.button("Content-aware remove").clicked() {
                            self.remove_japanese_text(true);
                        }
                    });
                    ui.weak("Review the regions first. Sound effects and artwork may also be detected; uncheck anything to keep.");
                }
                ui.separator();
                ui.label("Real-ESRGAN x2plus · BSD-3-Clause");
                ui.weak("Optional 67 MB model; CPU tiles, up to 2 MP input. Download once, then run offline.");
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(!self.ai_busy, egui::Button::new("Check AI upscaler")).clicked() {
                        match platform::call("ai_upscaler_status", "").and_then(|reply| protocol::parse_reply(&reply)) {
                            Ok(status) => self.ai_status_text = format!("Real-ESRGAN model: {status}"),
                            Err(error) => self.ai_status_text = format!("Upscaler status error: {error}"),
                        }
                    }
                    if ui.add_enabled(!self.ai_busy, egui::Button::new("Install AI upscaler")).clicked() {
                        match platform::call("ai_upscaler_install", "").and_then(|reply| protocol::parse_reply(&reply)) {
                            Ok(reply) if reply == "queued" => {
                                self.ai_busy = true;
                                self.ai_status_text = "Downloading and verifying Real-ESRGAN x2 model…".into();
                            }
                            Ok(_) => self.ai_status_text = "Real-ESRGAN x2 model is already installed.".into(),
                            Err(error) => self.ai_status_text = format!("Upscaler install error: {error}"),
                        }
                    }
                    if ui.add_enabled(!self.ai_busy, egui::Button::new("Remove AI upscaler")).clicked() {
                        match platform::call("ai_upscaler_remove", "").and_then(|reply| protocol::parse_reply(&reply)) {
                            Ok(_) => {
                                self.ai_busy = true;
                                self.ai_status_text = "Removing Real-ESRGAN model…".into();
                            }
                            Err(error) => self.ai_status_text = format!("Upscaler removal error: {error}"),
                        }
                    }
                });
                if ui.add_enabled(!self.ai_busy, egui::Button::new("Upscale with Real-ESRGAN x2")).clicked() {
                    self.start_ai_upscale();
                }
                ui.separator();
                if ui.add_enabled(!self.ai_busy, egui::Button::new("Upscale 2× · Preserve Details")).clicked() {
                    self.upscale_active_document();
                }
                ui.weak("2× uses the editor's Preserve Details resampler; it is not a neural super-resolution model.");
                ui.separator();
                if ui.add_enabled(!self.ai_busy, egui::Button::new("Extract foreground from active document")).clicked() {
                    let Some(state) = self.app.session.active() else {
                        self.ai_status_text = "Open an image first.".into();
                        return;
                    };
                    let Some(export) = self.app.services.export.as_ref() else {
                        self.ai_status_text = "PNG export is unavailable.".into();
                        return;
                    };
                    let (bytes, warnings) = match export(&state.doc, "ai-source.png", &ExportSettings::default()) {
                        Ok(result) => result,
                        Err(error) => {
                            self.ai_status_text = format!("Could not prepare the image: {error}");
                            return;
                        }
                    };
                    self.ai_job_counter = self.ai_job_counter.wrapping_add(1);
                    let name = format!("ai-job-{}.png", self.ai_job_counter);
                    let input_dir = self.root.join("ai-inputs");
                    if let Err(error) = std::fs::create_dir_all(&input_dir)
                        .and_then(|_| std::fs::write(input_dir.join(&name), bytes))
                    {
                        self.ai_status_text = format!("Could not stage image: {error}");
                        return;
                    }
                    self.ai_source_doc_id = Some((state.doc.id, state.revision));
                    match platform::call("ai_segment", &name).and_then(|r| protocol::parse_reply(&r)) {
                        Ok(_) => {
                            self.ai_busy = true;
                            self.ai_status_text = if warnings.is_empty() {
                                "Segmentation running… the foreground will be placed as a layer.".into()
                            } else {
                                "Segmentation running… export used approximations; the foreground will be placed as a layer.".into()
                            };
                        }
                        Err(error) => {
                            self.ai_busy = false;
                            self.ai_source_doc_id = None;
                            let _ = std::fs::remove_file(input_dir.join(&name));
                            self.ai_status_text = format!("AI task failed to start: {error}");
                        }
                    }
                }
                ui.weak("The source document is preserved. The extracted foreground is placed as an editable layer.");
            });
        self.ai_panel_open = open;
    }
}

impl eframe::App for AndroidShell {
    fn on_exit(&mut self) {
        // AndroidShell wraps the shared app, so forward its final preference/tool-state save.
        eframe::App::on_exit(&mut self.app);
        self.flush_recovery();
    }

    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let began = Instant::now();
        self.frame_started = Some(began);
        self.app.logic(ctx, frame);
        self.frame_work = began.elapsed();
        // Keep frames coming while something is still to arrive: a picker's files, the keyboard's
        // height while text is being typed, a held finger (so long-press gestures and tool flyouts
        // fire while a finger rests still), and the first seconds after launch.
        if self.link.is_picking()
            || self.link.is_keyboard_active()
            || ctx.text_edit_focused()
            || ctx.input(|i| i.pointer.any_down() || i.any_touches())
            || self.ai_busy
            || self.started.elapsed() < SETTLE_TIME
        {
            ctx.request_repaint_after(POLL_INTERVAL);
        }
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        let insets = self.system_insets(ctx, raw_input);
        raw_input.safe_area_insets = Some(insets);
        // Drain before the shared app's hook so system text takes the same route as its internal
        // Persian keyboard and reaches both ordinary TextEdits and the custom Type editor.
        self.pump(raw_input);
        self.app.raw_input_hook(ctx, raw_input);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let began = Instant::now();
        // The surface covers the whole window, system bars included. Paint all of it in the panel
        // colour, and lay the UI out in the safe area that the bars and the keyboard leave free.
        let panel = ui.style().visuals.panel_fill;
        ui.painter().rect_filled(ui.max_rect(), 0.0, panel);
        let safe = ui.ctx().content_rect();
        let _ = ui.scope_builder(egui::UiBuilder::new().max_rect(safe), |inner| self.app.ui(inner, frame));
        self.ai_panel(ui.ctx());
        // Android's transparent Java editor owns the native IME. Do not also ask winit
        // to show/hide it: competing requests can steal focus during inset animations.
        // The egui text widget retains its logical focus and receives bridged text events.
        ui.ctx().output_mut(|output| output.ime = None);
        self.frame_work += began.elapsed();
        // The frame's work goes to the diagnostic log: a long frame on its own, a window of slow ones as a summary.
        if let Some(start) = self.frame_started.take() {
            for line in self.frames.record(start, self.frame_work) {
                diag::note_quiet(move || line);
            }
        }
    }
}
