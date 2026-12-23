/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! # Architecture Overview
//! - [`config`]: Application name, version, build date, developer, and license constants.
//! - [`settings`]: Persistent `settings.ini` + `cookies.txt` storage, tool binary resolution, and native pickers.
//! - [`i18n`]: JSON-based multi-language loader (`lang/en.json`, `lang/id.json`) bound to Slint's `Lang` global.
//! - [`queue`]: Queue state (`QueueEntry`, `AppState`), destination collision checks, and Slint model sync.
//! - [`render`]: Sequential background worker (`start_queue_worker`), process logging, and OS file/folder openers.
//! - [`audio_separation`]: Demuxing, MDX-Net/Demucs vocal & instrumental separation, and Karaoke L/R muxing.
//! - [`hardware_profile`]: GPU/VRAM/CPU detection and recommended separation model/segment-size profiles.
//! - [`output`], [`output_photo`], [`output_audio`], [`output_video`], [`output_youtube`]: Format/codec compatibility & CLI builders.
//! - [`exif`]: JPEG/PNG/WebP/TIFF EXIF, GPS Google Maps link, app/editor identification, and AI-content detection.
//! - [`windows`]: Secondary Slint output/EXIF window launchers and FFmpeg readiness prompts.
//! - [`logviewer`]: Thread-safe activity log store and Windows debug console management.
//! - [`mcp`]: Model Context Protocol (MCP) JSON-RPC 2.0 stdio server (`--mcp`) + local GUI IPC client.
//! - [`systray`]: Windows system tray icon and context menu integration.

// Remove the command prompt console on Windows when the GUI application is launched
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio_separation;
mod config;
mod exif;
mod hardware_profile;
mod i18n;
mod logviewer;
mod mcp;
mod output;
mod output_audio;
mod output_photo;
mod output_vcd;
mod output_video;
mod output_youtube;
mod queue;
mod render;
mod settings;
mod systray;
mod windows;

use std::cell::RefCell;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use logviewer::{LogSource, LogStore};
use output_youtube::YouTubeProbeResult;
use queue::{
    add_or_update_queue_entry, ActiveOutputWindow, AppState, QueueEntry, PHASE_FFMPEG, PHASE_IDLE,
};
use render::{open_folder_in_os, open_path_in_os, suspend_or_resume_pid};
use slint::ComponentHandle;
use windows::{
    ensure_ffmpeg_ready, open_audio_window, open_photo_window, open_vcd_window,
    open_video_window, open_youtube_window,
};

slint::include_modules!();

/// Writes a fatal error or panic report to `<config_dir>/crash.log`, prints it to
/// the attached console / redirected stderr, and shows a native error dialog on Windows.
fn report_fatal_error(title: &str, details: &str) {
    let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
    let crash_path = settings::config_app_dir().join("crash.log");
    if let Some(parent) = crash_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let entry = format!("[{ts}] {title}: {details}\n");
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&crash_path)
    {
        use std::io::Write as _;
        let _ = f.write_all(entry.as_bytes());
    }

    logviewer::attach_parent_console_for_error();
    eprintln!("{entry}");
    let _ = std::io::Write::flush(&mut std::io::stderr());

    #[cfg(target_os = "windows")]
    {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn MessageBoxW(
                h_wnd: *mut core::ffi::c_void,
                lp_text: *const u16,
                lp_caption: *const u16,
                u_type: u32,
            ) -> i32;
        }
        const MB_OK_ICONERROR: u32 = 0x0000_0000 | 0x0000_0010;
        let full_msg = format!(
            "{details}\n\nCrash log saved to:\n{}",
            crash_path.display()
        );
        let text_w: Vec<u16> = full_msg.encode_utf16().chain(std::iter::once(0)).collect();
        let title_w: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            MessageBoxW(std::ptr::null_mut(), text_w.as_ptr(), title_w.as_ptr(), MB_OK_ICONERROR);
        }
    }
}

/// Installs a global panic hook so unexpected panics (which abort in release builds)
/// are recorded in `crash.log` and surfaced to the user instead of vanishing silently.
fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let thread = std::thread::current();
        let thread_name = thread.name().unwrap_or("unnamed");
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown location".to_string());
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "unknown panic payload".to_string()
        };
        let details = format!("Panic on thread '{thread_name}' at {location}: {payload}");
        report_fatal_error("Nusa Media Mux — Fatal Error", &details);
    }));
}

/// Application entry point.
///
/// - When invoked with `--mcp`, runs the headless MCP JSON-RPC 2.0 server over stdio and exits.
/// - Otherwise initializes [`AppWindow`], loads `settings.ini` and `lang/<code>.json`, starts
///   the local GUI IPC listener (`127.0.0.1:47892`) and system tray icon, registers all UI
///   callbacks (Queue, YouTube, EXIF, Settings, Log Viewer, Worker), and enters the Slint event loop.
fn main() {
    install_panic_hook();

    if std::env::args().any(|a| a == "--mcp") {
        if let Err(e) = mcp::run_mcp_server() {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }

    if let Err(e) = run_gui() {
        report_fatal_error("Nusa Media Mux — Startup / UI Error", &e);
        std::process::exit(1);
    }
}

fn run_gui() -> Result<(), String> {
    let ui = match AppWindow::new() {
        Ok(ui) => ui,
        Err(first_err) => {
            if std::env::var_os("SLINT_BACKEND").is_none() {
                // Fall back to Slint's software renderer on CPU-only / unsupported GPU devices.
                unsafe {
                    std::env::set_var("SLINT_BACKEND", "winit-software");
                }
                let _ = slint::BackendSelector::new()
                    .renderer_name("software".to_string())
                    .select();
                AppWindow::new().map_err(|sw_err| {
                    format!(
                        "Failed to create AppWindow (default: {first_err}; software fallback: {sw_err})"
                    )
                })?
            } else {
                return Err(format!("Failed to create AppWindow: {first_err}"));
            }
        }
    };
    let app_info = ui.global::<AppInfo>();
    app_info.set_app_name(config::APP_NAME.into());
    app_info.set_app_version(config::APP_VERSION.into());
    app_info.set_build_date(config::BUILD_DATE.into());
    app_info.set_developer(config::DEVELOPER.into());
    app_info.set_license_name(config::LICENSE_NAME.into());
    app_info.set_app_icon(config::load_app_icon());
    settings::register_settings_callbacks(&ui);
    i18n::apply_language_to_ui(&ui, &ui.get_settings_config().language);

    let ffmpeg_bin = settings::resolve_ffmpeg_bin(&ui.get_settings_config());
    let detected_hw = output::detect_default_hw_accel(&ffmpeg_bin);
    {
        let mut s = ui.get_settings_config();
        s.separation_mode = if detected_hw != "None (Software only)" {
            "GPU".into()
        } else {
            "CPU".into()
        };
        ui.set_settings_config(s);
    }
    let log_store = LogStore::new();
    log_store.set_console_echo(ui.get_settings_config().enable_debugging);
    log_store.append(
        LogSource::System,
        format!("Initialized Nusa Media Mux. Detected HW Accel: {detected_hw}"),
    );
    ui.set_status_text(format!("Ready. Detected HW Accel: {detected_hw}").into());

    let state = Rc::new(RefCell::new(AppState::new(
        detected_hw.to_string(),
        log_store,
    )));

    let evaluate_and_sync_profile = |ui: &AppWindow, state_ref: &Rc<RefCell<AppState>>, apply_recommended_defaults: bool| {
        let mut s = ui.get_settings_config();
        if !s.enable_vocal_remover {
            s.current_vram_mb = 0;
            s.separation_machine = "Local".into();
            ui.set_settings_config(s);
            state_ref.borrow_mut().separation_profile = None;
            return;
        }
        let log_store = state_ref.borrow().log_store.clone();
        let user_gpu = !s.separation_mode.eq_ignore_ascii_case("CPU");
        if let Some(prof) = hardware_profile::detect_separation_profile(true, user_gpu, Some(&log_store)) {
            s.current_vram_mb = prof.current_vram_mb as i32;
            s.separation_mode = if prof.backend.is_gpu() {
                "GPU".into()
            } else {
                "CPU".into()
            };
            let rec_label = hardware_profile::model_id_to_label(&prof.recommended_model);
            ui.set_recommended_model_label(rec_label.into());
            ui.set_recommended_segment_size(prof.segment_size as i32);
            if apply_recommended_defaults {
                s.vocal_remover_engine =
                    hardware_profile::engine_label_for_model(&prof.recommended_model).into();
                s.separation_model = rec_label.into();
                s.separation_segment_size = prof.segment_size as i32;
            }
            ui.set_settings_config(s);
            state_ref.borrow_mut().separation_profile = Some(prof);
        }
    };

    // Evaluate SeparationProfile at startup ONLY if Enable Vocal Remover is checked in settings.ini
    if ui.get_settings_config().enable_vocal_remover {
        let ini_has_model = std::fs::read_to_string(settings::settings_file_path())
            .map(|r| r.contains("separation_model="))
            .unwrap_or(false);
        evaluate_and_sync_profile(&ui, &state, !ini_has_model);
    }

    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_vocal_remover_toggled(move |enabled| {
            let Some(ui) = ui_handle.upgrade() else { return };
            let ini_has_model = std::fs::read_to_string(settings::settings_file_path())
                .map(|r| r.contains("separation_model="))
                .unwrap_or(false);
            evaluate_and_sync_profile(&ui, &state_ref, enabled && !ini_has_model);
        });
    }

    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_separation_mode_changed(move |_mode| {
            let Some(ui) = ui_handle.upgrade() else { return };
            let mut s = ui.get_settings_config();
            if !s.enable_vocal_remover {
                return;
            }
            let log_store = state_ref.borrow().log_store.clone();
            let want_gpu = !s.separation_mode.eq_ignore_ascii_case("CPU");
            if let Some(prof) = hardware_profile::detect_separation_profile(true, want_gpu, Some(&log_store)) {
                s.current_vram_mb = prof.current_vram_mb as i32;
                let rec_label = hardware_profile::model_id_to_label(&prof.recommended_model);
                let rec_seg_for_cur = hardware_profile::recommended_segment_size_for_model(
                    s.separation_model.as_str(),
                    prof.backend.is_gpu(),
                    prof.current_vram_mb,
                );
                s.separation_segment_size = rec_seg_for_cur as i32;
                ui.set_recommended_model_label(rec_label.into());
                ui.set_recommended_segment_size(rec_seg_for_cur as i32);
                ui.set_settings_config(s);
                state_ref.borrow_mut().separation_profile = Some(prof);
            }
        });
    }

    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_separation_warning_use_suggestion(move || {
            let Some(ui) = ui_handle.upgrade() else { return };
            let rec_opt = state_ref
                .borrow()
                .separation_profile
                .as_ref()
                .map(|p| (p.recommended_model.clone(), p.segment_size));
            if let Some((rec_model, rec_seg)) = rec_opt {
                let mut s = ui.get_settings_config();
                s.vocal_remover_engine =
                    hardware_profile::engine_label_for_model(&rec_model).into();
                s.separation_model = hardware_profile::model_id_to_label(&rec_model).into();
                s.separation_segment_size = rec_seg as i32;
                ui.set_settings_config(s);
            }
            ui.set_active_page("settings".into());
            ui.set_status_text("Applied suggested Model and Segment Size. Click 'Save Settings' to save.".into());
        });
    }

    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_separation_warning_continue(move || {
            let Some(ui) = ui_handle.upgrade() else { return };
            state_ref.borrow_mut().bypass_sep_warning_once = true;
            ui.invoke_start_encode_clicked();
        });
    }

    // Local IPC Bridge for MCP (--mcp) -> Live GUI Queue Control
    enum IpcGuiAction {
        AddYouTube {
            probe: YouTubeProbeResult,
            media_kind: String,
            output_format: String,
            quality: String,
            destination_path: String,
        },
        StartQueue,
        QueueStatus,
    }
    struct IpcGuiReq {
        action: IpcGuiAction,
        reply: std::sync::mpsc::Sender<serde_json::Value>,
    }
    let (ipc_tx, ipc_rx) = std::sync::mpsc::channel::<IpcGuiReq>();
    thread::spawn(move || {
        use std::io::Write as _;
        let Ok(listener) = std::net::TcpListener::bind(mcp::GUI_IPC_ADDR) else {
            return;
        };
        for stream in listener.incoming().flatten() {
            let tx_c = ipc_tx.clone();
            thread::spawn(move || {
                let mut reader = BufReader::new(&stream);
                let mut line = String::new();
                if reader.read_line(&mut line).is_err() {
                    return;
                }
                let req_val: serde_json::Value = match serde_json::from_str(line.trim()) {
                    Ok(v) => v,
                    Err(e) => {
                        let mut s = stream;
                        let _ = writeln!(s, "{}", serde_json::json!({"ok":false,"error":format!("Invalid JSON: {e}")}));
                        return;
                    }
                };
                let cmd = req_val["cmd"].as_str().unwrap_or("");
                let resp = match cmd {
                    "gui_ping" => serde_json::json!({"ok": true, "running": true}),
                    "gui_add_youtube" => {
                        let url = req_val["url"].as_str().unwrap_or("").to_string();
                        let media_kind = req_val["media_kind"].as_str().unwrap_or("Video").to_string();
                        let output_format = req_val["output_format"].as_str().unwrap_or("mp4").to_string();
                        let quality = req_val["quality"].as_str().unwrap_or("Best Quality").to_string();
                        let destination_path = req_val["destination_path"].as_str().unwrap_or("").to_string();
                        let app_settings = settings::load_settings();
                        match output_youtube::probe_youtube(&url, &app_settings) {
                            Ok(probe) => {
                                let (r_tx, r_rx) = std::sync::mpsc::channel();
                                if tx_c
                                    .send(IpcGuiReq {
                                        action: IpcGuiAction::AddYouTube {
                                            probe,
                                            media_kind,
                                            output_format,
                                            quality,
                                            destination_path,
                                        },
                                        reply: r_tx,
                                    })
                                    .is_ok()
                                {
                                    r_rx.recv_timeout(Duration::from_secs(10)).unwrap_or_else(|_| {
                                        serde_json::json!({"ok": false, "error": "GUI timeout"})
                                    })
                                } else {
                                    serde_json::json!({"ok": false, "error": "GUI channel closed"})
                                }
                            }
                            Err(e) => serde_json::json!({"ok": false, "error": e}),
                        }
                    }
                    "gui_start_queue" => {
                        let (r_tx, r_rx) = std::sync::mpsc::channel();
                        if tx_c
                            .send(IpcGuiReq {
                                action: IpcGuiAction::StartQueue,
                                reply: r_tx,
                            })
                            .is_ok()
                        {
                            r_rx.recv_timeout(Duration::from_secs(10)).unwrap_or_else(|_| {
                                serde_json::json!({"ok": false, "error": "GUI timeout"})
                            })
                        } else {
                            serde_json::json!({"ok": false, "error": "GUI channel closed"})
                        }
                    }
                    "gui_queue_status" => {
                        let (r_tx, r_rx) = std::sync::mpsc::channel();
                        if tx_c
                            .send(IpcGuiReq {
                                action: IpcGuiAction::QueueStatus,
                                reply: r_tx,
                            })
                            .is_ok()
                        {
                            r_rx.recv_timeout(Duration::from_secs(10)).unwrap_or_else(|_| {
                                serde_json::json!({"ok": false, "error": "GUI timeout"})
                            })
                        } else {
                            serde_json::json!({"ok": false, "error": "GUI channel closed"})
                        }
                    }
                    _ => serde_json::json!({"ok": false, "error": format!("Unknown IPC cmd: {cmd}")}),
                };
                let mut s = stream;
                let _ = writeln!(s, "{resp}");
                let _ = s.flush();
            });
        }
    });

    let _ipc_timer = slint::Timer::default();
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        _ipc_timer.start(slint::TimerMode::Repeated, Duration::from_millis(100), move || {
            while let Ok(req) = ipc_rx.try_recv() {
                let Some(ui) = ui_handle.upgrade() else {
                    let _ = req.reply.send(serde_json::json!({"ok": false, "error": "UI closed"}));
                    continue;
                };
                let resp = match req.action {
                    IpcGuiAction::AddYouTube {
                        probe,
                        media_kind,
                        output_format,
                        quality,
                        destination_path,
                    } => {
                        let settings_cfg = ui.get_settings_config();
                        let mut cfg = output_youtube::default_youtube_config(
                            &probe.url,
                            &probe.title,
                            &settings_cfg,
                        );
                        cfg.media_kind = media_kind.into();
                        cfg.output_format = output_format.clone().into();
                        if cfg.media_kind == "Audio" && cfg.audio_encoder == "Passthrough / Copy" {
                            cfg.audio_encoder = "AAC / HE-AAC".into();
                        }
                        if !destination_path.trim().is_empty() {
                            cfg.destination_path = destination_path.into();
                        } else {
                            let st = state_ref.borrow();
                            let existing = st.existing_destinations(None);
                            cfg.destination_path =
                                output_youtube::resolve_youtube_destination_with_override(
                                    &probe.title,
                                    &output_format,
                                    &settings_cfg,
                                    &existing,
                                    st.last_youtube_output_dir.as_deref(),
                                )
                                .into();
                        }
                        let dest_out = cfg.destination_path.to_string();
                        let title_out = probe.title.clone();
                        add_or_update_queue_entry(
                            &ui,
                            &state_ref,
                            cfg,
                            "YouTube",
                            quality,
                            Some(probe),
                        );
                        let id = state_ref.borrow().selected_id.unwrap_or(-1);
                        serde_json::json!({
                            "ok": true,
                            "id": id,
                            "title": title_out,
                            "destination_path": dest_out
                        })
                    }
                    IpcGuiAction::StartQueue => {
                        ui.invoke_start_encode_clicked();
                        serde_json::json!({"ok": true})
                    }
                    IpcGuiAction::QueueStatus => {
                        let st = state_ref.borrow();
                        let items: Vec<serde_json::Value> = st
                            .entries
                            .iter()
                            .map(|e| {
                                serde_json::json!({
                                    "id": e.id,
                                    "filename": e.filename,
                                    "status": e.status,
                                    "progress": e.progress,
                                    "output_path": e.output_path,
                                    "error_message": e.error_message
                                })
                            })
                            .collect();
                        serde_json::json!({
                            "ok": true,
                            "is_encoding": ui.get_is_encoding(),
                            "items": items
                        })
                    }
                };
                let _ = req.reply.send(resp);
            }
        });
    }

    // Open Log Viewer
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_open_log_viewer_clicked(move || {
            let mut st = state_ref.borrow_mut();
            if let Some(win) = st.log_store.open_window() {
                if let Some(ui) = ui_handle.upgrade() {
                    i18n::apply_language_to_global(
                        win.global::<Lang>(),
                        ui.get_settings_config().language.as_str(),
                    );
                }
                st.active_log_window = Some(win);
            }
        });
    }

    // Help -> About Nusa Media Mux
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_open_about_clicked(move || {
            if let Ok(win) = AboutWindow::new() {
                if let Some(ui) = ui_handle.upgrade() {
                    i18n::apply_language_to_global(
                        win.global::<Lang>(),
                        ui.get_settings_config().language.as_str(),
                    );
                }
                win.set_app_name(config::APP_NAME.into());
                win.set_app_version(config::APP_VERSION.into());
                win.set_build_date(config::BUILD_DATE.into());
                win.set_developer(config::DEVELOPER.into());
                win.set_license_name(config::LICENSE_NAME.into());
                win.set_app_icon(config::load_app_icon());
                let win_weak = win.as_weak();
                win.on_close_window(move || {
                    if let Some(w) = win_weak.upgrade() {
                        let _ = w.hide();
                    }
                });
                let _ = win.show();
                state_ref.borrow_mut().active_about_window = Some(win);
            }
        });
    }

    // File -> Show Configuration Folder
    ui.on_open_config_folder_clicked(|| {
        open_folder_in_os(&settings::config_app_dir());
    });

    // Clickable URL in Summary
    ui.on_open_url_clicked(|url| {
        open_path_in_os(url.as_str(), false);
    });

    // Prompt Browse FFmpeg (when FFmpeg is missing before Add Sources)
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_prompt_browse_ffmpeg(move || {
            let Some(ui) = ui_handle.upgrade() else { return };
            #[cfg(target_os = "windows")]
            let filter = "FFmpeg Executable (ffmpeg.exe)|ffmpeg.exe|Executables (*.exe)|*.exe|All Files (*.*)|*.*";
            #[cfg(not(target_os = "windows"))]
            let filter = "All Files (*)|*";
            if let Some(file) = settings::pick_file("Select FFmpeg Executable", filter) {
                let mut s = ui.get_settings_config();
                s.ffmpeg_mode = "External (Custom Path)".into();
                s.ffmpeg_path = file.clone().into();
                ui.set_settings_config(s.clone());
                let _ = settings::save_settings_to_disk(&s);

                if output::is_ffmpeg_available(&file) {
                    let hw = output::detect_default_hw_accel(&file);
                    state_ref.borrow_mut().default_hw_accel = hw.to_string();
                    ui.set_show_ffmpeg_prompt(false);
                    ui.set_status_text(format!("FFmpeg configured ({file}). Detected HW Accel: {hw}").into());
                } else {
                    ui.set_status_text("Selected file is not a valid FFmpeg executable.".into());
                }
            }
        });
    }

    // Prompt Browse YT-DLP (when YT-DLP is missing before Add from YouTube)
    {
        let ui_handle = ui.as_weak();
        ui.on_prompt_browse_ytdlp(move || {
            let Some(ui) = ui_handle.upgrade() else { return };
            #[cfg(target_os = "windows")]
            let filter = "YT-DLP Executable (yt-dlp.exe)|yt-dlp.exe|Executables (*.exe)|*.exe|All Files (*.*)|*.*";
            #[cfg(not(target_os = "windows"))]
            let filter = "All Files (*)|*";
            if let Some(file) = settings::pick_file("Select YT-DLP Executable", filter) {
                let mut s = ui.get_settings_config();
                s.ytdlp_mode = "External (Custom Path)".into();
                s.ytdlp_path = file.clone().into();
                ui.set_settings_config(s.clone());
                let _ = settings::save_settings_to_disk(&s);

                if output::is_ytdlp_available(&file) {
                    ui.set_show_ytdlp_prompt(false);
                    ui.set_status_text(format!("YT-DLP configured ({file}).").into());
                } else {
                    ui.set_status_text("Selected file is not a valid YT-DLP executable.".into());
                }
            }
        });
    }

    // Open Add from YouTube Dialog (no blocking yt-dlp probe here; Next button checks yt-dlp)
    {
        let ui_handle = ui.as_weak();
        ui.on_open_youtube_dialog_clicked(move || {
            let Some(ui) = ui_handle.upgrade() else { return };
            if !ensure_ffmpeg_ready(&ui) {
                return;
            }
            ui.set_youtube_url("".into());
            ui.set_youtube_error("".into());
            ui.set_youtube_loading(false);
            ui.set_show_youtube_dialog(true);
        });
    }

    // Paste clipboard text into YouTube URL input
    {
        let ui_handle = ui.as_weak();
        ui.on_paste_youtube_url_clicked(move || {
            if let Some(ui) = ui_handle.upgrade() {
                if let Some(text) = settings::read_clipboard_text() {
                    ui.set_youtube_url(text.trim().into());
                    ui.set_youtube_error("".into());
                }
            }
        });
    }

    // File -> Add Sources -> Photo
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_add_photo_clicked(move || {
            let Some(ui) = ui_handle.upgrade() else { return };
            if !ensure_ffmpeg_ready(&ui) {
                return;
            }
            if let Some(file) = settings::pick_file(
                "Add Photo Source",
                "Image Files (*.jpg;*.jpeg;*.png;*.ico;*.webp;*.bmp;*.gif;*.heif;*.heic;*.avif;*.jxl;*.tiff;*.tga;*.dds;*.ktx;*.ktx2)|*.jpg;*.jpeg;*.png;*.ico;*.webp;*.bmp;*.gif;*.heif;*.heic;*.avif;*.jxl;*.tiff;*.tga;*.dds;*.ktx;*.ktx2|RAW Files (*.3fr;*.ari;*.arw;*.srf;*.sr2;*.bay;*.braw;*.cri;*.crw;*.cr2;*.cr3;*.cap;*.iiq;*.eip;*.dcs;*.dcr;*.drf;*.k25;*.kdc;*.dng;*.erf;*.fff;*.gpr;*.jxs;*.mef;*.mdc;*.mos;*.mrw;*.nef;*.nrw;*.orf;*.pef;*.ptx;*.pxn;*.R3D;*.raf;*.raw;*.rw2;*.rwl;*.rwz;*.srw;*.tco;*.x3f)|*.3fr;*.ari;*.arw;*.srf;*.sr2;*.bay;*.braw;*.cri;*.crw;*.cr2;*.cr3;*.cap;*.iiq;*.eip;*.dcs;*.dcr;*.drf;*.k25;*.kdc;*.dng;*.erf;*.fff;*.gpr;*.jxs;*.mef;*.mdc;*.mos;*.mrw;*.nef;*.nrw;*.orf;*.pef;*.ptx;*.pxn;*.R3D;*.raf;*.raw;*.rw2;*.rwl;*.rwz;*.srw;*.tco;*.x3f|All Files (*.*)|*.*",
            ) {
                let hw = state_ref.borrow().default_hw_accel.clone();
                let cfg = output_photo::default_photo_config(&file, &hw);
                open_photo_window(&ui, &state_ref, cfg, false);
            }
        });
    }

    // File -> Add Sources -> Audio
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_add_audio_clicked(move || {
            let Some(ui) = ui_handle.upgrade() else { return };
            if !ensure_ffmpeg_ready(&ui) {
                return;
            }
            if let Some(file) = settings::pick_file(
                "Add Audio Source",
                "Audio Files (*.mp3;*.m4a;*.aac;*.wav;*.flac;*.ogg;*.opus;*.ac3;*.amr)|*.mp3;*.m4a;*.aac;*.wav;*.flac;*.ogg;*.opus;*.ac3;*.amr|RAW Files (*.raw;*.pcm;*.sam)|*.raw;*.pcm;*.sam|All Files (*.*)|*.*",
            ) {
                let hw = state_ref.borrow().default_hw_accel.clone();
                let cfg = output_audio::default_audio_config(&file, &hw);
                open_audio_window(&ui, &state_ref, cfg, false);
            }
        });
    }

    // File -> Add Sources -> Video
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_add_video_clicked(move || {
            let Some(ui) = ui_handle.upgrade() else { return };
            if !ensure_ffmpeg_ready(&ui) {
                return;
            }
            if let Some(file) = settings::pick_file(
                "Add Video Source",
                "Video Files (*.mp4;*.mov;*.mpg;*.mpeg;*.3gp;*.avi;*.wmv;*.mkv;*.mxf;*.webm;*.flv;*.ts;*.mts;*.rmvb;*.m4v;*.vob)|*.mp4;*.mov;*.mpg;*.mpeg;*.3gp;*.avi;*.wmv;*.mkv;*.mxf;*.webm;*.flv;*.ts;*.mts;*.rmvb;*.m4v;*.vob|All Files (*.*)|*.*",
            ) {
                let hw = state_ref.borrow().default_hw_accel.clone();
                let cfg = output_video::default_video_config(&file, &hw);
                open_video_window(&ui, &state_ref, cfg, false);
            }
        });
    }

    // File -> Add Sources -> VCD files (.DAT)
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_add_vcd_clicked(move || {
            let Some(ui) = ui_handle.upgrade() else { return };
            #[cfg(target_os = "windows")]
            let filter = "VCD Files (*.dat;*.DAT)|*.dat;*.DAT|All Files (*.*)|*.*";
            #[cfg(not(target_os = "windows"))]
            let filter = "VCD Files (*.dat;*.DAT)|*.dat;*.DAT|All Files (*)|*";
            if let Some(file) = settings::pick_file("Add VCD Source (.DAT)", filter) {
                let hw = state_ref.borrow().default_hw_accel.clone();
                let cfg = output_vcd::default_vcd_config(&file, &hw);
                open_vcd_window(&ui, &state_ref, cfg, false);
            }
        });
    }

    // VCD Bad Sector Detected modal response
    {
        let state_ref = Rc::clone(&state);
        ui.on_bad_sector_action(move |action| {
            let decision = match action.as_str() {
                "retry" => output_vcd::BadSectorAction::Retry,
                "ignore" => output_vcd::BadSectorAction::Ignore,
                "ignore_all" => {
                    state_ref
                        .borrow()
                        .vcd_ignore_all_bad_sectors
                        .store(true, Ordering::SeqCst);
                    output_vcd::BadSectorAction::IgnoreAll
                }
                _ => output_vcd::BadSectorAction::Cancel,
            };
            if let Ok(mut slot) = state_ref.borrow().bad_sector_tx.lock() {
                if let Some(tx) = slot.take() {
                    let _ = tx.send(decision);
                }
            }
        });
    }

    // File -> Add from YouTube (Next -> validate via yt-dlp -F -j)
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_youtube_probe_ready(move || {
            let Some(ui) = ui_handle.upgrade() else { return };
            let probe_opt = state_ref.borrow().pending_yt_probe.lock().unwrap().take();
            if let Some(probe) = probe_opt {
                let cfg = output_youtube::default_youtube_config(
                    &probe.url,
                    &probe.title,
                    &ui.get_settings_config(),
                );
                open_youtube_window(
                    &ui,
                    &state_ref,
                    probe,
                    cfg,
                    "Best Quality".to_string(),
                    false,
                );
            }
        });
    }
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_add_youtube_submitted(move |url| {
            let Some(ui) = ui_handle.upgrade() else { return };
            let trimmed = url.trim().to_string();
            if trimmed.is_empty() {
                ui.set_youtube_error("Invalid URL or video not found".into());
                return;
            }

            let settings_cfg = ui.get_settings_config();
            ui.set_youtube_loading(true);
            ui.set_youtube_error("".into());

            let ui_weak = ui.as_weak();
            let pending_probe = Arc::clone(&state_ref.borrow().pending_yt_probe);
            let log_store = state_ref.borrow().log_store.clone();
            log_store.append(LogSource::YtDlp, format!("Probing YouTube URL: {trimmed}"));

            thread::spawn(move || {
                let ytdlp_bin = settings::resolve_ytdlp_bin(&settings_cfg);
                if !output::is_ytdlp_available(&ytdlp_bin) {
                    log_store.append(
                        LogSource::YtDlp,
                        format!("YT-DLP executable not found or unavailable: {ytdlp_bin}"),
                    );
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(ui) = ui_weak.upgrade() {
                            ui.set_youtube_loading(false);
                            ui.set_show_youtube_dialog(false);
                            ui.set_show_ytdlp_prompt(true);
                        }
                    });
                    return;
                }
                let res = output_youtube::probe_youtube(&trimmed, &settings_cfg);
                match res {
                    Ok(probe) => {
                        *pending_probe.lock().unwrap() = Some(probe);
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(ui) = ui_weak.upgrade() {
                                ui.set_youtube_loading(false);
                                ui.set_show_youtube_dialog(false);
                                ui.set_youtube_error("".into());
                                ui.invoke_youtube_probe_ready();
                            }
                        });
                    }
                    Err(err) => {
                        log_store.append(LogSource::YtDlp, format!("Probe failed: {err}"));
                        let low = err.to_lowercase();
                        let missing_bin = low.contains("failed to launch")
                            || low.contains("cannot find the file")
                            || low.contains("not found");
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(ui) = ui_weak.upgrade() {
                                ui.set_youtube_loading(false);
                                if missing_bin {
                                    ui.set_show_youtube_dialog(false);
                                    ui.set_show_ytdlp_prompt(true);
                                } else {
                                    ui.set_youtube_error(ui.global::<Lang>().get_dlg_youtube_invalid());
                                }
                            }
                        });
                    }
                }
            });
        });
    }

    // Sync queue item status/destination back to Rust AppState AND Summary tab on UI thread
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_queue_item_sync(move |item_id, status, dest, prog, err_msg| {
            let mut st = state_ref.borrow_mut();
            if let Some(e) = st.entries.iter_mut().find(|e| e.id == item_id) {
                e.status = status.to_string();
                e.output_path = dest.to_string();
                e.progress = prog;
                e.error_message = err_msg.to_string();
            }
            if let Some(ui) = ui_handle.upgrade() {
                if !err_msg.is_empty() {
                    let model = ui.get_queue_items();
                    for i in 0..slint::Model::row_count(&model) {
                        if let Some(mut row) = slint::Model::row_data(&model, i) {
                            if row.id == item_id {
                                row.error_message = err_msg.clone();
                                slint::Model::set_row_data(&model, i, row);
                                break;
                            }
                        }
                    }
                }
                if st.selected_id == Some(item_id) {
                    st.sync_selected_info_to_ui(&ui);
                }
            }
        });
    }

    // Queue Selection & Actions: Select, Edit, Skip/Reset, Delete, Open File/Locations
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_select_queue_item(move |id| {
            let Some(ui) = ui_handle.upgrade() else { return };
            let mut st = state_ref.borrow_mut();
            st.selected_id = Some(id);
            st.sync_selected_info_to_ui(&ui);
        });
    }
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_edit_queue_item(move |id| {
            let Some(ui) = ui_handle.upgrade() else { return };
            let found = {
                let mut st = state_ref.borrow_mut();
                if let Some(entry) = st.entries.iter().find(|e| e.id == id).cloned() {
                    st.editing_id = Some(id);
                    Some((entry.origin_kind, entry.config, entry.yt_quality, entry.yt_probe))
                } else {
                    None
                }
            };
            if let Some((origin_kind, cfg, yt_quality, yt_probe)) = found {
                match origin_kind.as_str() {
                    "Photo" => open_photo_window(&ui, &state_ref, cfg, true),
                    "Audio" => open_audio_window(&ui, &state_ref, cfg, true),
                    "VCD" => open_vcd_window(&ui, &state_ref, cfg, true),
                    "YouTube" => {
                        if let Some(probe) = yt_probe {
                            open_youtube_window(&ui, &state_ref, probe, cfg, yt_quality, true);
                        }
                    }
                    _ => open_video_window(&ui, &state_ref, cfg, true),
                }
            }
        });
    }
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_skip_or_reset_queue_item(move |id| {
            let Some(ui) = ui_handle.upgrade() else { return };
            let mut st = state_ref.borrow_mut();
            if let Some(entry) = st.entries.iter_mut().find(|e| e.id == id) {
                let is_finished = entry.status == "Done"
                    || entry.status == "Fail"
                    || entry.status == "Failed"
                    || entry.status == "Stopped"
                    || entry.status == "Cancelled";
                if entry.skipped || is_finished {
                    entry.skipped = false;
                    entry.status = "Pending".to_string();
                    entry.progress = 0.0;
                } else {
                    entry.skipped = true;
                    entry.status = "Skipped".to_string();
                }
            }
            st.sync_queue_to_ui(&ui);
        });
    }
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_delete_queue_item(move |id| {
            let Some(ui) = ui_handle.upgrade() else { return };
            let mut st = state_ref.borrow_mut();
            st.entries.retain(|e| e.id != id);
            if st.selected_id == Some(id) {
                st.selected_id = st.entries.first().map(|e| e.id);
            }
            st.sync_queue_to_ui(&ui);
        });
    }
    {
        let state_ref = Rc::clone(&state);
        ui.on_open_queue_file(move |id| {
            if let Some(entry) = state_ref.borrow().entries.iter().find(|e| e.id == id) {
                let target = if Path::new(&entry.output_path).exists() {
                    &entry.output_path
                } else {
                    &entry.source_path
                };
                open_path_in_os(target, false);
            }
        });
    }
    {
        let state_ref = Rc::clone(&state);
        ui.on_open_queue_source_location(move |id| {
            if let Some(entry) = state_ref.borrow().entries.iter().find(|e| e.id == id) {
                if entry.is_youtube {
                    open_path_in_os(&entry.source_path, false);
                } else {
                    open_path_in_os(&entry.source_path, true);
                }
            }
        });
    }
    {
        let state_ref = Rc::clone(&state);
        ui.on_open_queue_dest_location(move |id| {
            if let Some(entry) = state_ref.borrow().entries.iter().find(|e| e.id == id) {
                open_path_in_os(&entry.output_path, true);
            }
        });
    }
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_clear_completed_queue(move || {
            let Some(ui) = ui_handle.upgrade() else { return };
            let mut st = state_ref.borrow_mut();
            st.entries.retain(|e| e.status != "Done");
            st.sync_queue_to_ui(&ui);
        });
    }
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_clear_all_queue(move || {
            let Some(ui) = ui_handle.upgrade() else { return };
            let mut st = state_ref.borrow_mut();
            st.entries.clear();
            st.selected_id = None;
            st.sync_queue_to_ui(&ui);
        });
    }

    // EXIF Info viewer window
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_exif_info_clicked(move || {
            if let Some(ui) = ui_handle.upgrade() {
                let sel = ui.get_selected_info();
                if sel.has_selection
                    && !sel.is_youtube
                    && (sel.media_category == "Photo"
                        || sel.media_category == "Video"
                        || sel.media_category == "Audio")
                {
                    windows::open_exif_window(&ui, &state_ref, sel.source_path.as_str());
                }
            }
        });
    }

    // Sequential 1-by-1 Encode Worker (Start -> Pause / Resume / Stop)
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_start_encode_clicked(move || {
            let Some(ui) = ui_handle.upgrade() else { return };
            if ui.get_is_encoding() {
                return;
            }

            let pending: Vec<QueueEntry> = {
                let st = state_ref.borrow();
                st.entries
                    .iter()
                    .filter(|e| !e.skipped && e.status == "Pending")
                    .cloned()
                    .collect()
            };

            if pending.is_empty() {
                ui.set_status_text("No pending items in queue to encode.".into());
                return;
            }

            let settings_cfg = ui.get_settings_config();
            let has_separation_items = pending
                .iter()
                .any(|e| e.config.media_kind != "Photo" && e.config.stem_vocal_instrument);

            if has_separation_items && !settings_cfg.enable_vocal_remover {
                ui.set_status_text(
                    "Audio separation cannot start: 'Enable Vocal Remover' is unchecked in Settings.".into(),
                );
                return;
            }

            let bypass_warning = {
                let mut st = state_ref.borrow_mut();
                let b = st.bypass_sep_warning_once;
                st.bypass_sep_warning_once = false;
                b
            };

            let mut active_sep_env: Vec<(String, String)> = Vec::new();
            if has_separation_items && settings_cfg.enable_vocal_remover && settings_cfg.separation_machine == "Local" {
                let log_store_c = state_ref.borrow().log_store.clone();
                let want_gpu = !settings_cfg.separation_mode.eq_ignore_ascii_case("CPU");
                if let Some(prof) =
                    hardware_profile::detect_separation_profile(true, want_gpu, Some(&log_store_c))
                {
                    let cfg_model_id =
                        hardware_profile::model_label_to_id(settings_cfg.separation_model.as_str());
                    let cfg_seg = settings_cfg.separation_segment_size.max(1) as u32;
                    let rec_label = hardware_profile::model_id_to_label(&prof.recommended_model);
                    ui.set_recommended_model_label(rec_label.into());
                    ui.set_recommended_segment_size(prof.segment_size as i32);
                    active_sep_env = prof.env_overrides.clone();
                    let dev_summary = prof.backend.device_summary();
                    let rec_model_id = prof.recommended_model.clone();
                    let is_gpu_prof = prof.backend.is_gpu();
                    let prof_vram = prof.current_vram_mb;
                    let model_mismatch = cfg_model_id == hardware_profile::MODEL_ULTRA_ID
                        && prof_vram < 4096;
                    let seg_mismatch = !hardware_profile::is_segment_size_valid_for_model(
                        cfg_model_id,
                        cfg_seg,
                        is_gpu_prof,
                        prof_vram,
                    );
                    let suggested_model = if model_mismatch {
                        rec_model_id.clone()
                    } else {
                        cfg_model_id.to_string()
                    };
                    let suggested_seg = hardware_profile::recommended_segment_size_for_model(
                        &suggested_model,
                        is_gpu_prof,
                        prof_vram,
                    );
                    state_ref.borrow_mut().separation_profile = Some(prof);

                    if !bypass_warning && (model_mismatch || seg_mismatch) {
                        if let Some(ref mut sp) = state_ref.borrow_mut().separation_profile {
                            sp.recommended_model = suggested_model.clone();
                            sp.segment_size = suggested_seg;
                        }
                        let tmpl = ui.global::<Lang>().get_dlg_sep_warning_body().to_string();
                        let warn_msg = tmpl
                            .replace("{device}", &dev_summary)
                            .replace("{cfg_model}", cfg_model_id)
                            .replace("{cfg_seg}", &cfg_seg.to_string())
                            .replace("{rec_model}", &suggested_model)
                            .replace("{rec_seg}", &suggested_seg.to_string());
                        ui.set_separation_warning_text(warn_msg.into());
                        ui.set_show_separation_warning_dialog(true);
                        return;
                    }
                }
            }

            let ffmpeg_bin = settings::resolve_ffmpeg_bin(&settings_cfg);
            let ytdlp_bin = settings::resolve_ytdlp_bin(&settings_cfg);
            let vocal_engine = settings_cfg.vocal_remover_engine.to_string();
            let separation_machine = settings_cfg.separation_machine.to_string();
            let separation_mode = settings_cfg.separation_mode.to_string();
            let separation_model_id =
                hardware_profile::model_label_to_id(settings_cfg.separation_model.as_str())
                    .to_string();
            let separation_segment_size = settings_cfg.separation_segment_size.max(1);
            let audio_sep_path = settings_cfg.audio_separator_path.to_string();

            let (stop_flag, pause_flag, active_phase, active_pid, vcd_ignore_all, bad_sector_tx_slot, log_store) = {
                let st = state_ref.borrow();
                (
                    std::sync::Arc::clone(&st.stop_flag),
                    std::sync::Arc::clone(&st.pause_flag),
                    std::sync::Arc::clone(&st.active_phase),
                    std::sync::Arc::clone(&st.active_pid),
                    std::sync::Arc::clone(&st.vcd_ignore_all_bad_sectors),
                    std::sync::Arc::clone(&st.bad_sector_tx),
                    st.log_store.clone(),
                )
            };

            stop_flag.store(false, Ordering::SeqCst);
            pause_flag.store(false, Ordering::SeqCst);
            active_phase.store(PHASE_IDLE, Ordering::SeqCst);
            active_pid.store(0, Ordering::SeqCst);

            ui.set_is_encoding(true);
            ui.set_is_paused(false);
            ui.set_conversion_progress(0.0);
            ui.set_status_text("Starting sequential encode queue...".into());
            log_store.append(
                LogSource::System,
                format!("Started sequential encode ({} pending item(s)).", pending.len()),
            );

            render::start_queue_worker(
                ui.as_weak(),
                pending,
                settings_cfg,
                ffmpeg_bin,
                ytdlp_bin,
                vocal_engine,
                separation_machine,
                separation_mode,
                separation_model_id,
                separation_segment_size,
                audio_sep_path,
                active_sep_env,
                stop_flag,
                pause_flag,
                active_phase,
                active_pid,
                vcd_ignore_all,
                bad_sector_tx_slot,
                log_store,
            );
        });
    }


    // Pause / Resume
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_pause_encode_clicked(move || {
            let Some(ui) = ui_handle.upgrade() else { return };
            if !ui.get_is_encoding() {
                return;
            }
            let st = state_ref.borrow();
            let now_paused = !st.pause_flag.load(Ordering::SeqCst);
            st.pause_flag.store(now_paused, Ordering::SeqCst);
            ui.set_is_paused(now_paused);

            let phase = st.active_phase.load(Ordering::SeqCst);
            let pid = st.active_pid.load(Ordering::SeqCst);
            if phase == PHASE_FFMPEG {
                suspend_or_resume_pid(pid, now_paused);
                ui.set_status_text(
                    if now_paused {
                        "FFmpeg conversion paused."
                    } else {
                        "FFmpeg conversion resumed."
                    }
                    .into(),
                );
            } else {
                ui.set_status_text(
                    if now_paused {
                        "Pause queued (YT-DLP / Audio Separation cannot be paused mid-step)."
                    } else {
                        "Resumed."
                    }
                    .into(),
                );
            }
        });
    }

    // Stop
    {
        let ui_handle = ui.as_weak();
        let state_ref = Rc::clone(&state);
        ui.on_stop_encode_clicked(move || {
            let Some(ui) = ui_handle.upgrade() else { return };
            if !ui.get_is_encoding() {
                return;
            }
            let st = state_ref.borrow();
            let pid = st.active_pid.load(Ordering::SeqCst);
            if st.pause_flag.load(Ordering::SeqCst) {
                suspend_or_resume_pid(pid, false);
            }
            st.pause_flag.store(false, Ordering::SeqCst);
            st.stop_flag.store(true, Ordering::SeqCst);
            ui.set_status_text("Stopping encode...".into());
            st.log_store.append(LogSource::System, "Stop requested by user.");
        });
    }

    // Cleanup helper on exit / close
    let mcp_enabled_flag = Arc::new(AtomicBool::new(ui.get_settings_config().enable_mcp_server));
    let (tray_rx, tray_handle) = systray::start_systray(Arc::clone(&mcp_enabled_flag));
    let tray_handle = Rc::new(tray_handle);

    let cleanup_on_exit = {
        let state_ref = Rc::clone(&state);
        let tray_c = Rc::clone(&tray_handle);
        move |reason: &str| {
            tray_c.shutdown();
            let mut st = state_ref.borrow_mut();
            st.log_store.append(LogSource::System, format!("Exiting Nusa Media Mux ({reason})."));
            let pid = st.active_pid.load(Ordering::SeqCst);
            if st.pause_flag.load(Ordering::SeqCst) {
                suspend_or_resume_pid(pid, false);
            }
            st.pause_flag.store(false, Ordering::SeqCst);
            st.stop_flag.store(true, Ordering::SeqCst);
            if let Some(win) = st.active_output_window.take() {
                match win {
                    ActiveOutputWindow::Photo(w) => { let _ = w.hide(); }
                    ActiveOutputWindow::Audio(w) => { let _ = w.hide(); }
                    ActiveOutputWindow::Video(w) => { let _ = w.hide(); }
                    ActiveOutputWindow::Vcd(w) => { let _ = w.hide(); }
                    ActiveOutputWindow::YouTube(w) => { let _ = w.hide(); }
                    ActiveOutputWindow::Exif(w) => { let _ = w.hide(); }
                }
            }
            if let Some(w) = st.active_log_window.take() {
                let _ = w.hide();
            }
            if let Some(w) = st.active_about_window.take() {
                let _ = w.hide();
            }
            let _ = slint::quit_event_loop();
        }
    };

    // Main window close button (X)
    {
        let cleanup = cleanup_on_exit.clone();
        ui.window().on_close_requested(move || {
            cleanup("window close");
            slint::CloseRequestResponse::HideWindow
        });
    }

    // File -> Exit
    {
        let cleanup = cleanup_on_exit.clone();
        ui.on_exit_clicked(move || {
            cleanup("File -> Exit");
        });
    }

    // Poll Win32 Systray events + keep MCP tray checkmark & debug console synced with Settings
    let _systray_timer = slint::Timer::default();
    {
        let ui_handle = ui.as_weak();
        let mcp_flag = Arc::clone(&mcp_enabled_flag);
        let log_store_c = state.borrow().log_store.clone();
        let cleanup = cleanup_on_exit;
        _systray_timer.start(slint::TimerMode::Repeated, Duration::from_millis(120), move || {
            let Some(ui) = ui_handle.upgrade() else { return };
            let cfg = ui.get_settings_config();
            mcp_flag.store(cfg.enable_mcp_server, Ordering::SeqCst);
            log_store_c.set_console_echo(cfg.enable_debugging);
            while let Ok(ev) = tray_rx.try_recv() {
                match ev {
                    systray::SystrayEvent::Open => {
                        ui.window().set_minimized(false);
                        let _ = ui.show();
                    }
                    systray::SystrayEvent::ToggleMcp => {
                        let mut s = ui.get_settings_config();
                        s.enable_mcp_server = !s.enable_mcp_server;
                        mcp_flag.store(s.enable_mcp_server, Ordering::SeqCst);
                        ui.set_settings_config(s.clone());
                        let _ = settings::save_settings_to_disk(&s);
                        ui.set_status_text(
                            if s.enable_mcp_server {
                                "MCP Server enabled from Systray."
                            } else {
                                "MCP Server disabled from Systray."
                            }
                            .into(),
                        );
                    }
                    systray::SystrayEvent::Exit => {
                        cleanup("Systray -> Exit");
                    }
                }
            }
        });
    }

    let res = ui.run();
    tray_handle.shutdown();
    state
        .borrow()
        .log_store
        .append(LogSource::System, "Nusa Media Mux event loop terminated.");
    res.map_err(|e| format!("Slint event loop exited with error: {e}"))
}
