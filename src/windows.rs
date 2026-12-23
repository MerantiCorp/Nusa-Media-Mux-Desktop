/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! Secondary output configuration windows and tool-readiness prompts.
//!
//! Contains [`open_photo_window`], [`open_audio_window`], [`open_video_window`],
//! [`open_youtube_window`], L/R waveform inspection helpers, and FFmpeg/YT-DLP checks.

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::thread;

use slint::{ComponentHandle, ModelRc, VecModel};

use crate::output_youtube::YouTubeProbeResult;
use crate::queue::{add_or_update_queue_entry, compute_destination, ActiveOutputWindow, AppState};
use crate::{
    output, output_vcd, output_video, output_youtube, settings, AppWindow, ExifWindow,
    OutputAudioWindow, OutputEncodingConfig, OutputPhotoWindow, OutputVcdWindow,
    OutputVideoWindow, OutputYouTubeWindow, YouTubeMetadata,
};

/// Checks whether the configured FFmpeg binary is available; shows the FFmpeg prompt modal if not.
pub fn ensure_ffmpeg_ready(ui: &AppWindow) -> bool {
    let ffmpeg_bin = settings::resolve_ffmpeg_bin(&ui.get_settings_config());
    if output::is_ffmpeg_available(&ffmpeg_bin) {
        true
    } else {
        ui.set_show_ffmpeg_prompt(true);
        false
    }
}

/// Runs FFmpeg stereo L/R waveform analysis for [`AudioWavePanel`] inside Audio/Video output windows.
pub fn run_wave_analysis_for_window(
    ffmpeg_bin: &str,
    target_path: &str,
) -> (ModelRc<f32>, ModelRc<f32>, slint::SharedString) {
    match output::analyze_lr_waveform(ffmpeg_bin, target_path) {
        Ok(res) => (
            ModelRc::new(VecModel::from(res.left_peaks)),
            ModelRc::new(VecModel::from(res.right_peaks)),
            res.summary.into(),
        ),
        Err(e) => (
            ModelRc::new(VecModel::from(Vec::<f32>::new())),
            ModelRc::new(VecModel::from(Vec::<f32>::new())),
            e.into(),
        ),
    }
}

/// Opens the Photo output configuration window.
pub fn open_photo_window(
    ui: &AppWindow,
    state: &Rc<RefCell<AppState>>,
    mut cfg: OutputEncodingConfig,
    is_editing: bool,
) {
    if !is_editing {
        state.borrow_mut().editing_id = None;
    }
    if cfg.destination_path.trim().is_empty() {
        cfg.destination_path = compute_destination(ui, state, &cfg).into();
    }
    let Ok(win) = OutputPhotoWindow::new() else {
        return;
    };
    crate::i18n::apply_language_to_global(
        win.global::<crate::Lang>(),
        ui.get_settings_config().language.as_str(),
    );
    win.set_config(cfg);
    win.set_is_editing_queue_item(is_editing);

    {
        let win_weak = win.as_weak();
        win.on_browse_destination(move || {
            if let Some(win) = win_weak.upgrade() {
                let c = win.get_config();
                let ext = c.output_format.to_string();
                let filter = format!("{} File (*.{ext})|*.{ext}|All Files (*.*)|*.*", ext.to_uppercase());
                if let Some(chosen) = settings::pick_save_file(
                    "Select Destination File",
                    c.destination_path.as_str(),
                    &filter,
                ) {
                    let mut updated = win.get_config();
                    updated.destination_path = chosen.into();
                    win.set_config(updated);
                }
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_format_changed(move |_fmt| {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                let mut c = win.get_config();
                c.destination_path = compute_destination(&ui, &state_ref, &c).into();
                win.set_config(c);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_confirm_add_to_queue(move || {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                add_or_update_queue_entry(&ui, &state_ref, win.get_config(), "Photo", String::new(), None);
                let _ = win.hide();
                state_ref.borrow_mut().active_output_window = None;
            }
        });
    }

    {
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_cancel_output_panel(move || {
            if let Some(win) = win_weak.upgrade() {
                let _ = win.hide();
            }
            let mut st = state_ref.borrow_mut();
            st.editing_id = None;
            st.active_output_window = None;
        });
    }

    {
        let state_ref = Rc::clone(state);
        win.window().on_close_requested(move || {
            let mut st = state_ref.borrow_mut();
            st.editing_id = None;
            st.active_output_window = None;
            slint::CloseRequestResponse::HideWindow
        });
    }

    let _ = win.show();
    state.borrow_mut().active_output_window = Some(ActiveOutputWindow::Photo(win));
}

/// Opens the Audio output configuration window.
pub fn open_audio_window(
    ui: &AppWindow,
    state: &Rc<RefCell<AppState>>,
    mut cfg: OutputEncodingConfig,
    is_editing: bool,
) {
    if !is_editing {
        state.borrow_mut().editing_id = None;
    }
    let vr_enabled = ui.get_settings_config().enable_vocal_remover;
    if !vr_enabled {
        cfg.stem_vocal_instrument = false;
        cfg.karaoke_lr_channel = false;
    }
    if cfg.destination_path.trim().is_empty() {
        cfg.destination_path = compute_destination(ui, state, &cfg).into();
    }
    let Ok(win) = OutputAudioWindow::new() else {
        return;
    };
    crate::i18n::apply_language_to_global(
        win.global::<crate::Lang>(),
        ui.get_settings_config().language.as_str(),
    );
    win.set_vocal_remover_enabled(vr_enabled);
    win.set_config(cfg);
    win.set_is_editing_queue_item(is_editing);

    {
        let win_weak = win.as_weak();
        win.on_browse_destination(move || {
            if let Some(win) = win_weak.upgrade() {
                let c = win.get_config();
                let ext = c.output_format.to_string();
                let filter = format!("{} File (*.{ext})|*.{ext}|All Files (*.*)|*.*", ext.to_uppercase());
                if let Some(chosen) = settings::pick_save_file(
                    "Select Destination File",
                    c.destination_path.as_str(),
                    &filter,
                ) {
                    let mut updated = win.get_config();
                    updated.destination_path = chosen.into();
                    win.set_config(updated);
                }
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_format_changed(move |_fmt| {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                let mut c = win.get_config();
                c.destination_path = compute_destination(&ui, &state_ref, &c).into();
                win.set_config(c);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_karaoke_changed(move || {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                let mut c = win.get_config();
                c.destination_path = compute_destination(&ui, &state_ref, &c).into();
                win.set_config(c);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_confirm_add_to_queue(move || {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                add_or_update_queue_entry(&ui, &state_ref, win.get_config(), "Audio", String::new(), None);
                let _ = win.hide();
                state_ref.borrow_mut().active_output_window = None;
            }
        });
    }

    {
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_cancel_output_panel(move || {
            if let Some(win) = win_weak.upgrade() {
                let _ = win.hide();
            }
            let mut st = state_ref.borrow_mut();
            st.editing_id = None;
            st.active_output_window = None;
        });
    }

    {
        let state_ref = Rc::clone(state);
        win.window().on_close_requested(move || {
            let mut st = state_ref.borrow_mut();
            st.editing_id = None;
            st.active_output_window = None;
            slint::CloseRequestResponse::HideWindow
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        win.on_browse_wave_file_clicked(move || {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                if let Some(file) = settings::pick_file(
                    "Select Media File to Inspect L/R Wave",
                    "Media Files (*.mp3;*.wav;*.flac;*.aac;*.m4a;*.ogg;*.opus;*.mp4;*.mkv;*.mov)|*.mp3;*.wav;*.flac;*.aac;*.m4a;*.ogg;*.opus;*.mp4;*.mkv;*.mov|All Files (*.*)|*.*",
                ) {
                    win.set_wave_target_path(file.clone().into());
                    let ffmpeg_bin = settings::resolve_ffmpeg_bin(&ui.get_settings_config());
                    let (l, r, s) = run_wave_analysis_for_window(&ffmpeg_bin, &file);
                    win.set_left_wave(l);
                    win.set_right_wave(r);
                    win.set_wave_status(s);
                }
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        win.on_analyze_wave_clicked(move || {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                let mut target = win.get_wave_target_path().to_string();
                if target.trim().is_empty() {
                    let c = win.get_config();
                    target = if Path::new(c.destination_path.as_str()).exists() {
                        c.destination_path.to_string()
                    } else {
                        c.source_path.to_string()
                    };
                    win.set_wave_target_path(target.clone().into());
                }
                let ffmpeg_bin = settings::resolve_ffmpeg_bin(&ui.get_settings_config());
                let (l, r, s) = run_wave_analysis_for_window(&ffmpeg_bin, &target);
                win.set_left_wave(l);
                win.set_right_wave(r);
                win.set_wave_status(s);
            }
        });
    }

    let _ = win.show();
    state.borrow_mut().active_output_window = Some(ActiveOutputWindow::Audio(win));
}

/// Synchronizes compatible Video/Audio encoders and capability flags on [`OutputVideoWindow`].
pub fn sync_video_window_codec_lists(win: &OutputVideoWindow, cfg: &OutputEncodingConfig) {
    let v_list: Vec<slint::SharedString> =
        output_video::video_encoders_for_format(cfg.output_format.as_str())
            .into_iter()
            .map(Into::into)
            .collect();
    let a_list: Vec<slint::SharedString> =
        output_video::audio_encoders_for_format(cfg.output_format.as_str())
            .into_iter()
            .map(Into::into)
            .collect();
    win.set_available_video_encoders(ModelRc::new(VecModel::from(v_list)));
    win.set_available_audio_encoders(ModelRc::new(VecModel::from(a_list)));
    win.set_hw_accel_supported(output_video::supports_hw_accel(
        cfg.output_format.as_str(),
        cfg.video_encoder.as_str(),
    ));
    win.set_color_space_supported(output_video::supports_color_space(
        cfg.output_format.as_str(),
        cfg.video_encoder.as_str(),
    ));
    let is_mpeg_container = cfg.output_format == "mpg" || cfg.output_format == "vob";
    win.set_dvd_widescreen_supported(
        is_mpeg_container && output_video::is_dvd_encoder(cfg.video_encoder.as_str()),
    );
}

/// Opens the Video output configuration window.
pub fn open_video_window(
    ui: &AppWindow,
    state: &Rc<RefCell<AppState>>,
    mut cfg: OutputEncodingConfig,
    is_editing: bool,
) {
    if !is_editing {
        state.borrow_mut().editing_id = None;
    }
    let vr_enabled = ui.get_settings_config().enable_vocal_remover;
    if !vr_enabled {
        cfg.stem_vocal_instrument = false;
        cfg.karaoke_lr_channel = false;
    }
    let default_hw = state.borrow().default_hw_accel.clone();
    output_video::apply_format_compatibility(&mut cfg, &default_hw);
    if cfg.destination_path.trim().is_empty() {
        cfg.destination_path = compute_destination(ui, state, &cfg).into();
    }
    let Ok(win) = OutputVideoWindow::new() else {
        return;
    };
    crate::i18n::apply_language_to_global(
        win.global::<crate::Lang>(),
        ui.get_settings_config().language.as_str(),
    );
    win.set_vocal_remover_enabled(vr_enabled);
    sync_video_window_codec_lists(&win, &cfg);
    win.set_config(cfg);
    win.set_is_editing_queue_item(is_editing);

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_media_kind_changed(move |kind| {
            let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) else {
                return;
            };
            let mut c = win.get_config();
            if kind == "Audio" {
                c.output_format = "mp3".into();
                c.audio_encoder = "MP3".into();
                c.audio_passthrough = "None".into();
            } else {
                c.output_format = "mp4".into();
                c.audio_encoder = "Passthrough / Copy".into();
                c.audio_passthrough = "None".into();
                let hw = state_ref.borrow().default_hw_accel.clone();
                output_video::apply_format_compatibility(&mut c, &hw);
            }
            sync_video_window_codec_lists(&win, &c);
            c.destination_path = compute_destination(&ui, &state_ref, &c).into();
            win.set_config(c);
        });
    }

    {
        let win_weak = win.as_weak();
        win.on_browse_destination(move || {
            if let Some(win) = win_weak.upgrade() {
                let c = win.get_config();
                let ext = c.output_format.to_string();
                let filter = format!("{} File (*.{ext})|*.{ext}|All Files (*.*)|*.*", ext.to_uppercase());
                if let Some(chosen) = settings::pick_save_file(
                    "Select Destination File",
                    c.destination_path.as_str(),
                    &filter,
                ) {
                    let mut updated = win.get_config();
                    updated.destination_path = chosen.into();
                    win.set_config(updated);
                }
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_format_changed(move |_fmt| {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                let mut c = win.get_config();
                if c.media_kind == "Video" {
                    let hw = state_ref.borrow().default_hw_accel.clone();
                    output_video::apply_format_compatibility(&mut c, &hw);
                }
                sync_video_window_codec_lists(&win, &c);
                c.destination_path = compute_destination(&ui, &state_ref, &c).into();
                win.set_config(c);
            }
        });
    }

    {
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_video_encoder_changed(move |_enc| {
            if let Some(win) = win_weak.upgrade() {
                let mut c = win.get_config();
                let hw = state_ref.borrow().default_hw_accel.clone();
                output_video::apply_format_compatibility(&mut c, &hw);
                sync_video_window_codec_lists(&win, &c);
                win.set_config(c);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_karaoke_changed(move || {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                let mut c = win.get_config();
                c.destination_path = compute_destination(&ui, &state_ref, &c).into();
                win.set_config(c);
            }
        });
    }

    {
        let win_weak = win.as_weak();
        win.on_resolution_changed(move |res| {
            if let Some(win) = win_weak.upgrade() {
                let mut c = win.get_config();
                if let (Some(start), Some(end)) = (res.find('('), res.find(')')) {
                    if let Some((w, h)) = res[start + 1..end].split_once('x') {
                        if w.trim().chars().all(|ch| ch.is_ascii_digit())
                            && h.trim().chars().all(|ch| ch.is_ascii_digit())
                        {
                            c.custom_width = w.trim().into();
                            c.custom_height = h.trim().into();
                        }
                    }
                }
                win.set_config(c);
            }
        });
    }

    {
        let win_weak = win.as_weak();
        win.on_aspect_ratio_changed(move |ar| {
            if let Some(win) = win_weak.upgrade() {
                let mut c = win.get_config();
                c.resolution = output_video::remap_resolution_for_aspect_ratio(
                    c.resolution.as_str(),
                    ar.as_str(),
                )
                .into();
                win.set_config(c);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_confirm_add_to_queue(move || {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                add_or_update_queue_entry(&ui, &state_ref, win.get_config(), "Video", String::new(), None);
                let _ = win.hide();
                state_ref.borrow_mut().active_output_window = None;
            }
        });
    }

    {
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_cancel_output_panel(move || {
            if let Some(win) = win_weak.upgrade() {
                let _ = win.hide();
            }
            let mut st = state_ref.borrow_mut();
            st.editing_id = None;
            st.active_output_window = None;
        });
    }

    {
        let state_ref = Rc::clone(state);
        win.window().on_close_requested(move || {
            let mut st = state_ref.borrow_mut();
            st.editing_id = None;
            st.active_output_window = None;
            slint::CloseRequestResponse::HideWindow
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        win.on_browse_wave_file_clicked(move || {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                if let Some(file) = settings::pick_file(
                    "Select Media File to Inspect L/R Wave",
                    "Media Files (*.mp4;*.mkv;*.mov;*.mpg;*.mp3;*.wav;*.flac;*.aac;*.m4a)|*.mp4;*.mkv;*.mov;*.mpg;*.mp3;*.wav;*.flac;*.aac;*.m4a|All Files (*.*)|*.*",
                ) {
                    win.set_wave_target_path(file.clone().into());
                    let ffmpeg_bin = settings::resolve_ffmpeg_bin(&ui.get_settings_config());
                    let (l, r, s) = run_wave_analysis_for_window(&ffmpeg_bin, &file);
                    win.set_left_wave(l);
                    win.set_right_wave(r);
                    win.set_wave_status(s);
                }
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        win.on_analyze_wave_clicked(move || {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                let mut target = win.get_wave_target_path().to_string();
                if target.trim().is_empty() {
                    let c = win.get_config();
                    target = if Path::new(c.destination_path.as_str()).exists() {
                        c.destination_path.to_string()
                    } else {
                        c.source_path.to_string()
                    };
                    win.set_wave_target_path(target.clone().into());
                }
                let ffmpeg_bin = settings::resolve_ffmpeg_bin(&ui.get_settings_config());
                let (l, r, s) = run_wave_analysis_for_window(&ffmpeg_bin, &target);
                win.set_left_wave(l);
                win.set_right_wave(r);
                win.set_wave_status(s);
            }
        });
    }

    let _ = win.show();
    state.borrow_mut().active_output_window = Some(ActiveOutputWindow::Video(win));
}

/// Synchronizes compatible Video/Audio encoders and capability flags on [`OutputVcdWindow`].
pub fn sync_vcd_window_codec_lists(win: &OutputVcdWindow, cfg: &OutputEncodingConfig) {
    let v_list: Vec<slint::SharedString> =
        output_video::video_encoders_for_format(cfg.output_format.as_str())
            .into_iter()
            .map(Into::into)
            .collect();
    let a_list: Vec<slint::SharedString> =
        output_video::audio_encoders_for_format(cfg.output_format.as_str())
            .into_iter()
            .map(Into::into)
            .collect();
    win.set_available_video_encoders(ModelRc::new(VecModel::from(v_list)));
    win.set_available_audio_encoders(ModelRc::new(VecModel::from(a_list)));
    win.set_hw_accel_supported(output_video::supports_hw_accel(
        cfg.output_format.as_str(),
        cfg.video_encoder.as_str(),
    ));
    win.set_color_space_supported(output_video::supports_color_space(
        cfg.output_format.as_str(),
        cfg.video_encoder.as_str(),
    ));
    let is_mpeg_container = cfg.output_format == "mpg" || cfg.output_format == "vob";
    win.set_dvd_widescreen_supported(
        is_mpeg_container && output_video::is_dvd_encoder(cfg.video_encoder.as_str()),
    );
}

/// Opens the VCD (`.DAT`) M2F2 extraction & output configuration window.
pub fn open_vcd_window(
    ui: &AppWindow,
    state: &Rc<RefCell<AppState>>,
    mut cfg: OutputEncodingConfig,
    is_editing: bool,
) {
    if !is_editing {
        state.borrow_mut().editing_id = None;
    }
    cfg.stem_vocal_instrument = false;
    cfg.karaoke_lr_channel = false;
    let default_hw = state.borrow().default_hw_accel.clone();
    if cfg.output_format.trim().is_empty() {
        cfg.output_format = "mpg".into();
    }
    output_video::apply_format_compatibility(&mut cfg, &default_hw);
    if cfg.destination_path.trim().is_empty() {
        cfg.destination_path = compute_destination(ui, state, &cfg).into();
    }
    let Ok(win) = OutputVcdWindow::new() else {
        return;
    };
    crate::i18n::apply_language_to_global(
        win.global::<crate::Lang>(),
        ui.get_settings_config().language.as_str(),
    );
    sync_vcd_window_codec_lists(&win, &cfg);
    win.set_config(cfg);
    win.set_is_editing_queue_item(is_editing);

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_media_kind_changed(move |kind| {
            let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) else {
                return;
            };
            let mut c = win.get_config();
            if kind == "Audio" {
                c.output_format = "mp3".into();
                c.audio_encoder = "MP3".into();
                c.audio_passthrough = "None".into();
            } else {
                let mut defaults =
                    output_vcd::default_vcd_config(c.source_path.as_str(), "None (Software only)");
                defaults.destination_path = c.destination_path;
                defaults.repair_timestamps = c.repair_timestamps;
                c = defaults;
                let hw = state_ref.borrow().default_hw_accel.clone();
                output_video::apply_format_compatibility(&mut c, &hw);
            }
            sync_vcd_window_codec_lists(&win, &c);
            c.destination_path = compute_destination(&ui, &state_ref, &c).into();
            win.set_config(c);
        });
    }

    {
        let win_weak = win.as_weak();
        win.on_browse_destination(move || {
            if let Some(win) = win_weak.upgrade() {
                let c = win.get_config();
                let ext = c.output_format.to_string();
                let filter = format!("{} File (*.{ext})|*.{ext}|All Files (*.*)|*.*", ext.to_uppercase());
                if let Some(chosen) = settings::pick_save_file(
                    "Select Destination File",
                    c.destination_path.as_str(),
                    &filter,
                ) {
                    let mut updated = win.get_config();
                    updated.destination_path = chosen.into();
                    win.set_config(updated);
                }
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_format_changed(move |_fmt| {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                let mut c = win.get_config();
                if c.media_kind == "Video" {
                    let hw = state_ref.borrow().default_hw_accel.clone();
                    output_video::apply_format_compatibility(&mut c, &hw);
                }
                sync_vcd_window_codec_lists(&win, &c);
                c.destination_path = compute_destination(&ui, &state_ref, &c).into();
                win.set_config(c);
            }
        });
    }

    {
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_video_encoder_changed(move |_enc| {
            if let Some(win) = win_weak.upgrade() {
                let mut c = win.get_config();
                let hw = state_ref.borrow().default_hw_accel.clone();
                output_video::apply_format_compatibility(&mut c, &hw);
                sync_vcd_window_codec_lists(&win, &c);
                win.set_config(c);
            }
        });
    }

    {
        let win_weak = win.as_weak();
        win.on_resolution_changed(move |res| {
            if let Some(win) = win_weak.upgrade() {
                let mut c = win.get_config();
                if let (Some(start), Some(end)) = (res.find('('), res.find(')')) {
                    if let Some((w, h)) = res[start + 1..end].split_once('x') {
                        if w.trim().chars().all(|ch| ch.is_ascii_digit())
                            && h.trim().chars().all(|ch| ch.is_ascii_digit())
                        {
                            c.custom_width = w.trim().into();
                            c.custom_height = h.trim().into();
                        }
                    }
                }
                win.set_config(c);
            }
        });
    }

    {
        let win_weak = win.as_weak();
        win.on_aspect_ratio_changed(move |ar| {
            if let Some(win) = win_weak.upgrade() {
                let mut c = win.get_config();
                c.resolution = output_video::remap_resolution_for_aspect_ratio(
                    c.resolution.as_str(),
                    ar.as_str(),
                )
                .into();
                win.set_config(c);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_confirm_add_to_queue(move || {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                let mut cfg = win.get_config();
                cfg.stem_vocal_instrument = false;
                cfg.karaoke_lr_channel = false;
                add_or_update_queue_entry(&ui, &state_ref, cfg, "VCD", String::new(), None);
                let _ = win.hide();
                state_ref.borrow_mut().active_output_window = None;
            }
        });
    }

    {
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_cancel_output_panel(move || {
            if let Some(win) = win_weak.upgrade() {
                let _ = win.hide();
            }
            let mut st = state_ref.borrow_mut();
            st.editing_id = None;
            st.active_output_window = None;
        });
    }

    {
        let state_ref = Rc::clone(state);
        win.window().on_close_requested(move || {
            let mut st = state_ref.borrow_mut();
            st.editing_id = None;
            st.active_output_window = None;
            slint::CloseRequestResponse::HideWindow
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        win.on_browse_wave_file_clicked(move || {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                if let Some(file) = settings::pick_file(
                    "Select Media File to Inspect L/R Wave",
                    "Media Files (*.mp4;*.mkv;*.mov;*.mpg;*.dat;*.mp3;*.wav;*.flac;*.aac;*.m4a)|*.mp4;*.mkv;*.mov;*.mpg;*.dat;*.mp3;*.wav;*.flac;*.aac;*.m4a|All Files (*.*)|*.*",
                ) {
                    win.set_wave_target_path(file.clone().into());
                    let ffmpeg_bin = settings::resolve_ffmpeg_bin(&ui.get_settings_config());
                    let (l, r, s) = run_wave_analysis_for_window(&ffmpeg_bin, &file);
                    win.set_left_wave(l);
                    win.set_right_wave(r);
                    win.set_wave_status(s);
                }
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        win.on_analyze_wave_clicked(move || {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                let mut target = win.get_wave_target_path().to_string();
                if target.trim().is_empty() {
                    let c = win.get_config();
                    target = if Path::new(c.destination_path.as_str()).exists() {
                        c.destination_path.to_string()
                    } else {
                        c.source_path.to_string()
                    };
                    win.set_wave_target_path(target.clone().into());
                }
                let ffmpeg_bin = settings::resolve_ffmpeg_bin(&ui.get_settings_config());
                let (l, r, s) = run_wave_analysis_for_window(&ffmpeg_bin, &target);
                win.set_left_wave(l);
                win.set_right_wave(r);
                win.set_wave_status(s);
            }
        });
    }

    let _ = win.show();
    state.borrow_mut().active_output_window = Some(ActiveOutputWindow::Vcd(win));
}

/// Opens the YouTube output/download configuration window.
pub fn open_youtube_window(
    ui: &AppWindow,
    state: &Rc<RefCell<AppState>>,
    probe: YouTubeProbeResult,
    mut cfg: OutputEncodingConfig,
    quality: String,
    is_editing: bool,
) {
    if !is_editing {
        state.borrow_mut().editing_id = None;
    }
    let Ok(win) = OutputYouTubeWindow::new() else {
        return;
    };
    crate::i18n::apply_language_to_global(
        win.global::<crate::Lang>(),
        ui.get_settings_config().language.as_str(),
    );

    if cfg.destination_path.trim().is_empty() {
        let settings_cfg = ui.get_settings_config();
        let st = state.borrow();
        let existing = st.existing_destinations(st.editing_id);
        cfg.destination_path = output_youtube::resolve_youtube_destination_with_override(
            &probe.title,
            cfg.output_format.as_str(),
            &settings_cfg,
            &existing,
            st.last_youtube_output_dir.as_deref(),
        )
        .into();
    }

    let initial_qualities: Vec<slint::SharedString> = if cfg.media_kind == "Audio" {
        probe.audio_qualities.iter().map(Into::into).collect()
    } else {
        probe.video_qualities.iter().map(Into::into).collect()
    };

    win.set_available_qualities(ModelRc::new(VecModel::from(initial_qualities)));
    win.set_selected_quality(quality.into());
    win.set_yt_info(YouTubeMetadata {
        url: probe.url.clone().into(),
        title: probe.title.clone().into(),
        channel: probe.channel.clone().into(),
        duration: probe.duration.clone().into(),
        thumbnail_url: probe.thumbnail_url.clone().into(),
        thumbnail_image: Default::default(),
    });
    win.set_config(cfg);
    win.set_is_editing_queue_item(is_editing);

    if !probe.thumbnail_url.is_empty() {
        let thumb_url = probe.thumbnail_url.clone();
        let win_weak = win.as_weak();
        thread::spawn(move || {
            let raw_thumb = std::env::temp_dir().join("nusa_yt_thumb_raw.bin");
            if download_url_to_file(&thumb_url, &raw_thumb) {
                let typed_thumb = assign_image_extension_by_magic(&raw_thumb);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = win_weak.upgrade() {
                        if let Ok(img) = slint::Image::load_from_path(&typed_thumb) {
                            let mut info = win.get_yt_info();
                            info.thumbnail_image = img;
                            win.set_yt_info(info);
                        }
                    }
                });
            }
        });
    }

    {
        let win_weak = win.as_weak();
        let thumb_url = probe.thumbnail_url.clone();
        let title = probe.title.clone();
        win.on_save_thumbnail(move || {
            if thumb_url.is_empty() {
                return;
            }
            let default_name = format!("{}.jpg", output_youtube::sanitize_filename(&title));
            if let Some(chosen) = settings::pick_save_file(
                "Save YouTube Thumbnail",
                &default_name,
                "JPEG Image (*.jpg)|*.jpg|PNG Image (*.png)|*.png|All Files (*.*)|*.*",
            ) {
                let dest = Path::new(&chosen).to_path_buf();
                let url_c = thumb_url.clone();
                let _ = win_weak;
                thread::spawn(move || {
                    let _ = download_url_to_file(&url_c, &dest);
                });
            }
        });
    }

    {
        let win_weak = win.as_weak();
        win.on_browse_destination(move || {
            if let Some(win) = win_weak.upgrade() {
                let c = win.get_config();
                let ext = c.output_format.to_string();
                let filter = format!("{} File (*.{ext})|*.{ext}|All Files (*.*)|*.*", ext.to_uppercase());
                if let Some(chosen) = settings::pick_save_file(
                    "Select Destination File",
                    c.destination_path.as_str(),
                    &filter,
                ) {
                    let mut updated = win.get_config();
                    updated.destination_path = chosen.into();
                    win.set_config(updated);
                }
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        let probe_c = probe.clone();
        win.on_media_kind_changed(move |kind| {
            let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) else {
                return;
            };
            let list: Vec<slint::SharedString> = if kind == "Audio" {
                probe_c.audio_qualities.iter().map(Into::into).collect()
            } else {
                probe_c.video_qualities.iter().map(Into::into).collect()
            };
            win.set_available_qualities(ModelRc::new(VecModel::from(list)));
            win.set_selected_quality("Best Quality".into());

            let settings_cfg = ui.get_settings_config();
            let st = state_ref.borrow();
            let existing = st.existing_destinations(st.editing_id);
            let mut c = win.get_config();
            let current_dir_override = Path::new(c.destination_path.as_str())
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .map(|p| p.to_string_lossy().into_owned())
                .or_else(|| st.last_youtube_output_dir.clone());
            if kind == "Audio" && c.audio_encoder == "Passthrough / Copy" {
                c.audio_encoder = "AAC / HE-AAC".into();
            }
            c.destination_path = output_youtube::resolve_youtube_destination_with_override(
                &probe_c.title,
                c.output_format.as_str(),
                &settings_cfg,
                &existing,
                current_dir_override.as_deref(),
            )
            .into();
            win.set_config(c);
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        let probe_c = probe.clone();
        win.on_format_changed(move |_fmt| {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                let settings_cfg = ui.get_settings_config();
                let st = state_ref.borrow();
                let existing = st.existing_destinations(st.editing_id);
                let mut c = win.get_config();
                let current_dir_override = Path::new(c.destination_path.as_str())
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .map(|p| p.to_string_lossy().into_owned())
                    .or_else(|| st.last_youtube_output_dir.clone());
                c.destination_path = output_youtube::resolve_youtube_destination_with_override(
                    &probe_c.title,
                    c.output_format.as_str(),
                    &settings_cfg,
                    &existing,
                    current_dir_override.as_deref(),
                )
                .into();
                win.set_config(c);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        let probe_c = probe.clone();
        win.on_confirm_add_to_queue(move || {
            if let (Some(ui), Some(win)) = (ui_weak.upgrade(), win_weak.upgrade()) {
                let q = win.get_selected_quality().to_string();
                let cfg = win.get_config();
                if let Some(parent) = Path::new(cfg.destination_path.as_str())
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                {
                    let parent_str = parent.to_string_lossy().into_owned();
                    let default_dir = Path::new(&output_youtube::resolve_youtube_destination(
                        &probe_c.title,
                        cfg.output_format.as_str(),
                        &ui.get_settings_config(),
                        &[],
                    ))
                    .parent()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default();
                    let mut st = state_ref.borrow_mut();
                    if !parent_str.eq_ignore_ascii_case(&default_dir) || st.last_youtube_output_dir.is_some() {
                        st.last_youtube_output_dir = Some(parent_str);
                    }
                }
                add_or_update_queue_entry(&ui, &state_ref, cfg, "YouTube", q, Some(probe_c.clone()));
                let _ = win.hide();
                state_ref.borrow_mut().active_output_window = None;
            }
        });
    }

    {
        let win_weak = win.as_weak();
        let state_ref = Rc::clone(state);
        win.on_cancel_output_panel(move || {
            if let Some(win) = win_weak.upgrade() {
                let _ = win.hide();
            }
            let mut st = state_ref.borrow_mut();
            st.editing_id = None;
            st.active_output_window = None;
        });
    }

    {
        let state_ref = Rc::clone(state);
        win.window().on_close_requested(move || {
            let mut st = state_ref.borrow_mut();
            st.editing_id = None;
            st.active_output_window = None;
            slint::CloseRequestResponse::HideWindow
        });
    }

    let _ = win.show();
    state.borrow_mut().active_output_window = Some(ActiveOutputWindow::YouTube(win));
}

fn assign_image_extension_by_magic(raw_path: &Path) -> PathBuf {
    let Ok(bytes) = std::fs::read(raw_path) else {
        return raw_path.to_path_buf();
    };
    let ext = if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "webp"
    } else if bytes.len() >= 8 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n" {
        "png"
    } else {
        "jpg"
    };
    let typed = std::env::temp_dir().join(format!("nusa_yt_thumb.{ext}"));
    let _ = std::fs::copy(raw_path, &typed);
    typed
}

fn download_url_to_file(url: &str, dest: &Path) -> bool {
    #[cfg(target_os = "windows")]
    {
        let script = format!(
            "Invoke-WebRequest -Uri '{}' -OutFile '{}' -UseBasicParsing",
            url.replace('\'', "''"),
            dest.to_string_lossy().replace('\'', "''")
        );
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-Command", &script]);
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
        cmd.output().map(|o| o.status.success()).unwrap_or(false)
    }
    #[cfg(not(target_os = "windows"))]
    {
        Command::new("curl")
            .args(["-fsSL", url, "-o"])
            .arg(dest)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
}

/// Opens `ExifWindow` for the given image or video file, displaying MediaInfo container/stream details,
/// camera EXIF, GPS Google Maps link, C2PA/XMP provenance history, and AI-content detection.
pub fn open_exif_window(ui: &AppWindow, state: &Rc<RefCell<AppState>>, media_path: &str) {
    let Ok(win) = ExifWindow::new() else {
        return;
    };
    let cfg = ui.get_settings_config();
    let lang = cfg.language.to_string();
    crate::i18n::apply_language_to_global(win.global::<crate::Lang>(), &lang);

    let ffmpeg_bin = settings::resolve_ffmpeg_bin(&cfg);
    let report = crate::exif::extract_media_metadata(media_path, Some(&ffmpeg_bin));
    win.set_info(crate::ExifMetadataInfo {
        file_name: report.file_name.into(),
        file_path: report.file_path.into(),
        file_size: report.file_size.into(),
        container_format: report.container_format.into(),
        hdr_info: report.hdr_info.into(),
        recorded_date: report.recorded_date.into(),
        encoded_date: report.encoded_date.into(),
        mastered_date: report.mastered_date.into(),
        recorded_location: report.recorded_location.into(),
        writing_app: report.writing_app.into(),
        writing_hardware: report.writing_hardware.into(),
        camera_make: report.camera_make.into(),
        camera_model: report.camera_model.into(),
        lens: report.lens.into(),
        iso_speed: report.iso_speed.into(),
        aperture: report.aperture.into(),
        shutter_speed: report.shutter_speed.into(),
        exposure_mode: report.exposure_mode.into(),
        exposure_bias: report.exposure_bias.into(),
        focal_length: report.focal_length.into(),
        focal_length_35mm: report.focal_length_35mm.into(),
        flash: report.flash.into(),
        white_balance: report.white_balance.into(),
        date_taken: report.date_taken.into(),
        software_app: report.software_app.into(),
        artist_copyright: report.artist_copyright.into(),
        has_gps: report.has_gps,
        gps_coordinates: report.gps_coordinates.into(),
        gps_altitude: report.gps_altitude.into(),
        google_maps_url: report.google_maps_url.into(),
        ai_detected: report.ai_detected,
        ai_status: report.ai_status.into(),
        ai_app_name: report.ai_app_name.into(),
        ai_evidence: report.ai_evidence.into(),
        c2pa_present: report.c2pa_present,
        c2pa_status: report.c2pa_status.into(),
        provenance_chain: report.provenance_chain.into(),
        streams_report: report.streams_report.into(),
        raw_summary: report.raw_summary.into(),
    });

    win.on_open_google_maps(|url| {
        crate::render::open_path_in_os(url.as_str(), false);
    });

    let win_weak = win.as_weak();
    let state_ref = Rc::clone(state);
    win.on_close_window(move || {
        if let Some(w) = win_weak.upgrade() {
            let _ = w.hide();
        }
        state_ref.borrow_mut().active_output_window = None;
    });

    {
        let state_ref = Rc::clone(state);
        win.window().on_close_requested(move || {
            state_ref.borrow_mut().active_output_window = None;
            slint::CloseRequestResponse::HideWindow
        });
    }

    let _ = win.show();
    state.borrow_mut().active_output_window = Some(ActiveOutputWindow::Exif(win));
}
