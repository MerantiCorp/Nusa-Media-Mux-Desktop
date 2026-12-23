/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! Queue state management and Slint UI synchronization for Nusa Media Mux.
//!
//! This module owns [`QueueEntry`], [`AppState`], and helpers that add, edit,
//! resolve output paths, and synchronize Queue rows and progress bars with [`AppWindow`].

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8};
use std::sync::{Arc, Mutex};

use slint::{ModelRc, VecModel};

use crate::hardware_profile::SeparationProfile;
use crate::logviewer::LogStore;
use crate::output;
use crate::output_youtube::YouTubeProbeResult;
use crate::{
    AboutWindow, AppWindow, ExifWindow, LogViewerWindow, OutputAudioWindow, OutputEncodingConfig,
    OutputPhotoWindow, OutputVcdWindow, OutputVideoWindow, OutputYouTubeWindow, QueueItem,
    SelectedMediaInfo,
};

/// Active phase constants used to determine whether Pause/Resume can suspend the child process.
pub const PHASE_IDLE: u8 = 0;
pub const PHASE_FFMPEG: u8 = 1;
pub const PHASE_YTDLP: u8 = 2;
pub const PHASE_SEPARATION: u8 = 3;
pub const PHASE_VCD: u8 = 4;

/// Tracks whichever secondary output configuration window is currently open.
#[allow(dead_code)]
pub enum ActiveOutputWindow {
    Photo(OutputPhotoWindow),
    Audio(OutputAudioWindow),
    Video(OutputVideoWindow),
    Vcd(OutputVcdWindow),
    YouTube(OutputYouTubeWindow),
    Exif(ExifWindow),
}

/// Internal representation of a single media conversion or YouTube download job in the Queue.
#[derive(Clone)]
pub struct QueueEntry {
    pub id: i32,
    pub filename: String,
    pub source_path: String,
    pub output_path: String,
    pub preset: String,
    pub status: String,
    pub skipped: bool,
    pub is_youtube: bool,
    pub progress: f32,
    pub origin_kind: String, // "Photo", "Audio", "Video", "YouTube"
    pub yt_quality: String,
    pub yt_probe: Option<YouTubeProbeResult>,
    pub error_message: String,
    pub config: OutputEncodingConfig,
    pub source_summary: Option<crate::exif::SourceMediaSummary>,
}

/// Shared UI-thread application state holding the Queue, active windows, and worker control flags.
pub struct AppState {
    pub next_id: i32,
    pub editing_id: Option<i32>,
    pub selected_id: Option<i32>,
    pub entries: Vec<QueueEntry>,
    pub active_output_window: Option<ActiveOutputWindow>,
    pub active_log_window: Option<LogViewerWindow>,
    pub active_about_window: Option<AboutWindow>,
    pub log_store: LogStore,
    pub default_hw_accel: String,
    pub stop_flag: Arc<AtomicBool>,
    pub pause_flag: Arc<AtomicBool>,
    pub active_phase: Arc<AtomicU8>,
    pub active_pid: Arc<AtomicU32>,
    pub pending_yt_probe: Arc<Mutex<Option<YouTubeProbeResult>>>,
    pub last_youtube_output_dir: Option<String>,
    pub separation_profile: Option<SeparationProfile>,
    pub bypass_sep_warning_once: bool,
    pub vcd_ignore_all_bad_sectors: Arc<AtomicBool>,
    pub bad_sector_tx: Arc<Mutex<Option<std::sync::mpsc::Sender<crate::output_vcd::BadSectorAction>>>>,
}

impl AppState {
    /// Creates a new [`AppState`] initialized with the detected hardware acceleration and log store.
    pub fn new(default_hw_accel: String, log_store: LogStore) -> Self {
        Self {
            next_id: 1,
            editing_id: None,
            selected_id: None,
            entries: Vec::new(),
            active_output_window: None,
            active_log_window: None,
            active_about_window: None,
            log_store,
            default_hw_accel,
            stop_flag: Arc::new(AtomicBool::new(false)),
            pause_flag: Arc::new(AtomicBool::new(false)),
            active_phase: Arc::new(AtomicU8::new(PHASE_IDLE)),
            active_pid: Arc::new(AtomicU32::new(0)),
            pending_yt_probe: Arc::new(Mutex::new(None)),
            last_youtube_output_dir: None,
            separation_profile: None,
            bypass_sep_warning_once: false,
            vcd_ignore_all_bad_sectors: Arc::new(AtomicBool::new(false)),
            bad_sector_tx: Arc::new(Mutex::new(None)),
        }
    }

    /// Returns all destination paths currently in the Queue, optionally excluding `exclude_id` (used during edits).
    pub fn existing_destinations(&self, exclude_id: Option<i32>) -> Vec<String> {
        self.entries
            .iter()
            .filter(|e| Some(e.id) != exclude_id)
            .map(|e| e.output_path.clone())
            .collect()
    }

    /// Pushes the Rust `entries` vector to the Slint `queue_items` model and refreshes `selected_info`.
    pub fn sync_queue_to_ui(&self, ui: &AppWindow) {
        let model_items: Vec<QueueItem> = self
            .entries
            .iter()
            .map(|e| QueueItem {
                id: e.id,
                filename: e.filename.clone().into(),
                source_path: e.source_path.clone().into(),
                output_path: e.output_path.clone().into(),
                preset: e.preset.clone().into(),
                status: e.status.clone().into(),
                skipped: e.skipped,
                is_youtube: e.is_youtube,
                progress: e.progress,
                error_message: e.error_message.clone().into(),
            })
            .collect();
        ui.set_queue_items(ModelRc::new(VecModel::from(model_items)));
        self.sync_selected_info_to_ui(ui);
    }

    /// Updates the right-hand Summary/Media Info panel for the currently selected Queue item.
    pub fn sync_selected_info_to_ui(&self, ui: &AppWindow) {
        if let Some(sel_id) = self.selected_id {
            if let Some(entry) = self.entries.iter().find(|e| e.id == sel_id) {
                ui.set_selected_queue_id(sel_id);
                ui.set_selected_info(output::build_selected_media_info(
                    &entry.source_path,
                    &entry.output_path,
                    &entry.status,
                    entry.is_youtube,
                    &entry.config,
                    entry.source_summary.as_ref(),
                ));
                return;
            }
        }

        ui.set_selected_queue_id(-1);
        ui.set_selected_info(SelectedMediaInfo {
            has_selection: false,
            is_youtube: false,
            media_category: "-".into(),
            status: "-".into(),
            source_path: "-".into(),
            destination_path: "-".into(),
            format: "-".into(),
            video_encoder: "-".into(),
            video_bitrate: "-".into(),
            resolution: "-".into(),
            aspect_ratio: "-".into(),
            fps: "-".into(),
            color_space: "-".into(),
            audio_encoder: "-".into(),
            audio_bitrate: "-".into(),
            sampling_rate: "-".into(),
            karaoke_stemming: "Disabled".into(),
            dpi: "-".into(),
            bit_depth: "-".into(),
            hdr: "No".into(),
            source_format: "-".into(),
            source_video_encoder: "-".into(),
            source_video_bitrate: "-".into(),
            source_resolution: "-".into(),
            source_aspect_ratio: "-".into(),
            source_fps: "-".into(),
            source_color_space: "-".into(),
            source_audio_encoder: "-".into(),
            source_audio_bitrate: "-".into(),
            source_sampling_rate: "-".into(),
            source_dpi: "-".into(),
            source_bit_depth: "-".into(),
            source_hdr: "No".into(),
        });
    }
}

/// Extracts a displayable file name (or returns the URL untouched for YouTube links).
pub fn extract_filename(source: &str) -> String {
    let trimmed = source.trim();
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return trimmed.to_string();
    }
    Path::new(trimmed)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(trimmed)
        .to_string()
}

/// Computes the collision-free output path for `cfg` based on current Settings and Queue items.
pub fn compute_destination(
    ui: &AppWindow,
    state: &Rc<RefCell<AppState>>,
    cfg: &OutputEncodingConfig,
) -> String {
    let settings_cfg = ui.get_settings_config();
    let st = state.borrow();
    let existing = st.existing_destinations(st.editing_id);
    output::resolve_output_path(cfg, &settings_cfg, &existing)
}

/// Inserts a new [`QueueEntry`] or updates an existing item when `AppState::editing_id` is set.
pub fn add_or_update_queue_entry(
    ui: &AppWindow,
    state: &Rc<RefCell<AppState>>,
    mut cfg: OutputEncodingConfig,
    origin_kind: &str,
    yt_quality: String,
    yt_probe: Option<YouTubeProbeResult>,
) {
    let source = cfg.source_path.trim().to_string();
    if source.is_empty() {
        ui.set_status_text("Source path cannot be empty.".into());
        return;
    }

    let is_youtube = origin_kind == "YouTube";
    let output_path = if !cfg.destination_path.trim().is_empty() {
        cfg.destination_path.trim().to_string()
    } else {
        compute_destination(ui, state, &cfg)
    };
    cfg.destination_path = output_path.clone().into();

    let preset = if is_youtube {
        format!("YT {} ({})", cfg.output_format.to_uppercase(), yt_quality)
    } else {
        output::build_preset_summary(&cfg)
    };
    let filename = if let Some(ref probe) = yt_probe {
        probe.title.clone()
    } else {
        extract_filename(&source)
    };

    let source_summary = if !is_youtube {
        let ff_bin = crate::settings::resolve_ffmpeg_bin(&ui.get_settings_config());
        let probe_kind = if origin_kind == "Photo" || origin_kind == "Audio" {
            origin_kind
        } else {
            "Video"
        };
        Some(crate::exif::probe_source_media_summary(
            &source,
            probe_kind,
            Some(&ff_bin),
        ))
    } else {
        None
    };

    let mut st = state.borrow_mut();
    if let Some(edit_id) = st.editing_id.take() {
        if let Some(entry) = st.entries.iter_mut().find(|e| e.id == edit_id) {
            entry.filename = filename;
            entry.source_path = source;
            entry.output_path = output_path.clone();
            entry.preset = preset;
            entry.yt_quality = yt_quality;
            entry.yt_probe = yt_probe;
            entry.config = cfg;
            if source_summary.is_some() {
                entry.source_summary = source_summary;
            }
            if entry.status == "Done"
                || entry.status == "Partial Success"
                || entry.status == "Fail"
                || entry.status == "Failed"
                || entry.status == "Stopped"
                || entry.status == "Cancelled"
            {
                entry.status = "Pending".to_string();
                entry.progress = 0.0;
                entry.error_message.clear();
            }
        }
        st.selected_id = Some(edit_id);
        ui.set_status_text(format!("Updated queue item -> {output_path}").into());
    } else {
        let id = st.next_id;
        st.next_id += 1;
        st.entries.push(QueueEntry {
            id,
            filename,
            source_path: source,
            output_path: output_path.clone(),
            preset,
            status: "Pending".to_string(),
            skipped: false,
            is_youtube,
            progress: 0.0,
            origin_kind: origin_kind.to_string(),
            yt_quality,
            yt_probe,
            error_message: String::new(),
            config: cfg,
            source_summary,
        });
        st.selected_id = Some(id);
        ui.set_status_text(format!("Added to queue -> {output_path}").into());
    }
    st.sync_queue_to_ui(ui);
}

/// Safely posts a row status/progress update and global progress bar update to the Slint event loop.
pub fn update_row_and_global_progress(
    ui_weak: &slint::Weak<AppWindow>,
    item_id: i32,
    new_status: Option<&str>,
    item_progress: f32,
    item_idx: usize,
    total_items: usize,
    new_output_path: Option<&str>,
) {
    let ui_c = ui_weak.clone();
    let status_owned = new_status.map(ToString::to_string);
    let out_owned = new_output_path.map(ToString::to_string);
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(ui) = ui_c.upgrade() {
            let model = ui.get_queue_items();
            let mut synced_status = String::new();
            let mut synced_out = String::new();
            for i in 0..slint::Model::row_count(&model) {
                if let Some(mut row) = slint::Model::row_data(&model, i) {
                    if row.id == item_id {
                        if let Some(ref st) = status_owned {
                            row.status = st.clone().into();
                        }
                        if let Some(ref op) = out_owned {
                            row.output_path = op.clone().into();
                        }
                        row.progress = item_progress;
                        synced_status = row.status.to_string();
                        synced_out = row.output_path.to_string();
                        slint::Model::set_row_data(&model, i, row);
                        break;
                    }
                }
            }
            if !synced_status.is_empty() && (status_owned.is_some() || out_owned.is_some()) {
                ui.invoke_queue_item_sync(
                    item_id,
                    synced_status.into(),
                    synced_out.into(),
                    item_progress,
                    "".into(),
                );
            }
            let global_prog = ((item_idx as f32) + item_progress) / (total_items.max(1) as f32);
            ui.set_conversion_progress(global_prog.clamp(0.0, 1.0));
        }
    });
}
