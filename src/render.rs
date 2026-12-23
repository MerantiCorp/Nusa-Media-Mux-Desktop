/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! Background process execution, progress parsing, and sequential render worker.
//!
//! Provides OS process spawning ([`run_logged_process`]), Windows process pause/resume
//! ([`suspend_or_resume_pid`]), real-time progress extractors for FFmpeg / YT-DLP / Separation,
//! and the main sequential Queue render loop ([`start_queue_worker`]).

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::audio_separation::{run_separation_pipeline, SeparationRunContext};
use crate::logviewer::{LogSource, LogStore};
use crate::queue::{
    update_row_and_global_progress, QueueEntry, PHASE_FFMPEG, PHASE_IDLE, PHASE_VCD, PHASE_YTDLP,
};
use crate::{output, output_vcd, output_youtube, settings, AppSettingsConfig, AppWindow};

/// Suspends or resumes a Windows process by PID using `ntdll.dll` (`NtSuspendProcess` / `NtResumeProcess`).
#[cfg(target_os = "windows")]
pub fn suspend_or_resume_pid(pid: u32, suspend: bool) {
    if pid == 0 {
        return;
    }
    const PROCESS_SUSPEND_RESUME: u32 = 0x0800;
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut core::ffi::c_void;
        fn CloseHandle(handle: *mut core::ffi::c_void) -> i32;
    }
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn NtSuspendProcess(handle: *mut core::ffi::c_void) -> i32;
        fn NtResumeProcess(handle: *mut core::ffi::c_void) -> i32;
    }
    unsafe {
        let handle = OpenProcess(PROCESS_SUSPEND_RESUME, 0, pid);
        if !handle.is_null() {
            if suspend {
                let _ = NtSuspendProcess(handle);
            } else {
                let _ = NtResumeProcess(handle);
            }
            let _ = CloseHandle(handle);
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn suspend_or_resume_pid(_pid: u32, _suspend: bool) {}

/// Opens a file/URL in the OS default handler, or reveals it in File Explorer when `reveal_in_folder` is true.
pub fn open_path_in_os(path: &str, reveal_in_folder: bool) {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed == "-" {
        return;
    }
    #[cfg(target_os = "windows")]
    {
        if reveal_in_folder && Path::new(trimmed).exists() {
            let _ = Command::new("explorer")
                .arg(format!("/select,{trimmed}"))
                .spawn();
        } else if reveal_in_folder {
            if let Some(parent) = Path::new(trimmed).parent() {
                let _ = Command::new("explorer").arg(parent).spawn();
            }
        } else {
            let _ = Command::new("cmd").args(["/C", "start", "", trimmed]).spawn();
        }
    }
    #[cfg(target_os = "macos")]
    {
        if reveal_in_folder {
            let _ = Command::new("open").args(["-R", trimmed]).spawn();
        } else {
            let _ = Command::new("open").arg(trimmed).spawn();
        }
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let target = if reveal_in_folder {
            Path::new(trimmed)
                .parent()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|| trimmed.to_string())
        } else {
            trimmed.to_string()
        };
        let _ = Command::new("xdg-open").arg(target).spawn();
    }
}

/// Opens a directory in the OS file manager (creating it first if missing).
pub fn open_folder_in_os(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("explorer").arg(dir).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(dir).spawn();
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let _ = Command::new("xdg-open").arg(dir).spawn();
    }
}

fn parse_hms_to_secs(hms: &str) -> Option<f64> {
    let mut parts = hms.trim().split(':');
    let h: f64 = parts.next()?.parse().ok()?;
    let m: f64 = parts.next()?.parse().ok()?;
    let s: f64 = parts.next()?.parse().ok()?;
    Some(h * 3600.0 + m * 60.0 + s)
}

/// Parses `Duration: HH:MM:SS.xx` from an FFmpeg log line.
pub fn extract_ffmpeg_duration(line: &str) -> Option<f64> {
    let idx = line.find("Duration:")?;
    let rest = line[idx + 9..].trim_start();
    let end = rest.find(',').unwrap_or(rest.len());
    parse_hms_to_secs(&rest[..end])
}

/// Parses `time=HH:MM:SS.xx` from an FFmpeg progress line.
pub fn extract_ffmpeg_time(line: &str) -> Option<f64> {
    let idx = line.find("time=")?;
    let rest = line[idx + 5..].trim_start();
    let end = rest.find(|c: char| c.is_whitespace()).unwrap_or(rest.len());
    parse_hms_to_secs(&rest[..end])
}

/// Parses `[download]  42.5%` from a `yt-dlp` output line.
pub fn extract_ytdlp_percent(line: &str) -> Option<f32> {
    if !line.contains("[download]") {
        return None;
    }
    let pct_idx = line.find('%')?;
    let before = line[..pct_idx].trim_end();
    let num_start = before
        .rfind(|c: char| !c.is_ascii_digit() && c != '.')
        .map(|i| i + 1)
        .unwrap_or(0);
    let val: f32 = before[num_start..].parse().ok()?;
    Some((val / 100.0).clamp(0.0, 1.0))
}

/// Parses percentage progress (`42%`) from audio separation CLI/tqdm output.
pub fn extract_sep_percent(line: &str) -> Option<f32> {
    let pct_idx = line.find('%')?;
    let before = line[..pct_idx].trim_end();
    let num_start = before
        .rfind(|c: char| !c.is_ascii_digit() && c != '.')
        .map(|i| i + 1)
        .unwrap_or(0);
    let val: f32 = before[num_start..].parse().ok()?;
    Some((val / 100.0).clamp(0.0, 1.0))
}

/// Spawns `bin` with `args` in the background, streams stdout/stderr into `log_store`,
/// invokes `on_line` for real-time progress parsing, and captures the last 8 lines on failure.
pub fn run_logged_process<F>(
    bin: &str,
    args: &[String],
    source: LogSource,
    log_store: &LogStore,
    stop_flag: &Arc<AtomicBool>,
    active_pid: &Arc<AtomicU32>,
    enable_debugging: bool,
    on_line: F,
) -> Result<(), String>
where
    F: Fn(&str) + Send + Sync + 'static,
{
    let logged_args = args
        .iter()
        .map(|a| {
            if a.contains(' ') {
                format!("\"{a}\"")
            } else {
                a.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    log_store.append(source, format!("Running: {bin} {logged_args}"));

    let cb = Arc::new(on_line);
    let tail_lines = Arc::new(Mutex::new(std::collections::VecDeque::<String>::with_capacity(10)));
    let push_tail = |tail: &Arc<Mutex<std::collections::VecDeque<String>>>, line: &str| {
        if let Ok(mut q) = tail.lock() {
            if q.len() >= 8 {
                q.pop_front();
            }
            q.push_back(line.to_string());
        }
    };
    let format_tail_err = |tail: &Arc<Mutex<std::collections::VecDeque<String>>>, base: String| -> String {
        if let Ok(q) = tail.lock() {
            if !q.is_empty() {
                let joined = q.iter().cloned().collect::<Vec<_>>().join("\n");
                return format!("{base}\n\nLast plugin output:\n{joined}");
            }
        }
        base
    };

    let extra_ffmpeg_dir = if matches!(source, LogSource::Separation) {
        let cfg = settings::load_settings();
        let ff = settings::resolve_ffmpeg_bin(&cfg);
        Path::new(&ff)
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.to_string_lossy().into_owned())
    } else {
        None
    };

    let _ = enable_debugging;
    let mut cmd = Command::new(bin);
    cmd.args(args)
        .env("PYTHONUNBUFFERED", "1")
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(ref ff_dir) = extra_ffmpeg_dir {
        let cur_path = std::env::var_os("PATH").unwrap_or_default();
        let mut paths = vec![PathBuf::from(ff_dir)];
        paths.extend(std::env::split_paths(&cur_path));
        if let Ok(joined) = std::env::join_paths(paths) {
            cmd.env("PATH", joined);
        }
    }
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }

    let mut child: Child = cmd
        .spawn()
        .map_err(|e| format!("Failed to start {bin}: {e}"))?;

    active_pid.store(child.id(), Ordering::SeqCst);

    let stderr_handle = child.stderr.take().map(|stderr| {
        let store = log_store.clone();
        let cb_c = Arc::clone(&cb);
        let tail_c = Arc::clone(&tail_lines);
        thread::spawn(move || {
            let mut reader = BufReader::new(stderr);
            let mut buf = Vec::new();
            while reader.read_until(b'\n', &mut buf).unwrap_or(0) > 0 {
                let text = String::from_utf8_lossy(&buf).to_string();
                for part in text.split('\r') {
                    let t = part.trim();
                    if !t.is_empty() {
                        store.append(source, t);
                        push_tail(&tail_c, t);
                        cb_c(t);
                    }
                }
                buf.clear();
            }
        })
    });

    let stdout_handle = child.stdout.take().map(|stdout| {
        let store = log_store.clone();
        let cb_c = Arc::clone(&cb);
        let tail_c = Arc::clone(&tail_lines);
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut buf = Vec::new();
            while reader.read_until(b'\n', &mut buf).unwrap_or(0) > 0 {
                let text = String::from_utf8_lossy(&buf).to_string();
                for part in text.split('\r') {
                    let t = part.trim();
                    if !t.is_empty() {
                        store.append(source, t);
                        push_tail(&tail_c, t);
                        cb_c(t);
                    }
                }
                buf.clear();
            }
        })
    });

    let status = loop {
        if stop_flag.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            active_pid.store(0, Ordering::SeqCst);
            return Err("Stopped by user".to_string());
        }
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => thread::sleep(Duration::from_millis(120)),
            Err(e) => {
                active_pid.store(0, Ordering::SeqCst);
                return Err(format!("Process wait error: {e}"));
            }
        }
    };

    active_pid.store(0, Ordering::SeqCst);
    if let Some(h) = stderr_handle {
        let _ = h.join();
    }
    if let Some(h) = stdout_handle {
        let _ = h.join();
    }

    if status.success() {
        Ok(())
    } else {
        Err(format_tail_err(
            &tail_lines,
            format!("{bin} exited with status {status}"),
        ))
    }
}

/// Returns available free bytes on the filesystem containing `path` (or its nearest existing ancestor).
fn available_disk_bytes(path: &Path) -> Option<u64> {
    let mut probe = path;
    while !probe.exists() {
        probe = probe.parent()?;
    }

    #[cfg(target_os = "windows")]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetDiskFreeSpaceExW(
                lp_directory_name: *const u16,
                lp_free_bytes_available_to_caller: *mut u64,
                lp_total_number_of_bytes: *mut u64,
                lp_total_number_of_free_bytes: *mut u64,
            ) -> i32;
        }
        let wide: Vec<u16> = probe
            .as_os_str()
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut free_avail: u64 = 0;
        let mut total: u64 = 0;
        let mut total_free: u64 = 0;
        let ok = unsafe {
            GetDiskFreeSpaceExW(wide.as_ptr(), &mut free_avail, &mut total, &mut total_free)
        };
        if ok != 0 {
            return Some(free_avail);
        }
        None
    }

    #[cfg(not(target_os = "windows"))]
    {
        let out = Command::new("df")
            .arg("-k")
            .arg(probe)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let stdout = String::from_utf8_lossy(&out.stdout);
        let data_line = stdout.lines().nth(1)?;
        let cols: Vec<&str> = data_line.split_whitespace().collect();
        let avail_kb: u64 = cols.get(3)?.parse().ok()?;
        Some(avail_kb.saturating_mul(1024))
    }
}

/// Checks whether destination storage is completely full (0 bytes available).
fn check_destination_storage(dest_path: &str) -> Result<(), String> {
    if let Some(avail) = available_disk_bytes(Path::new(dest_path)) {
        if avail == 0 {
            return Err(format!(
                "Destination storage is full (0 bytes available) for '{dest_path}'."
            ));
        }
    }
    Ok(())
}

/// Spawns the sequential Queue worker thread to process `pending` items (YouTube, FFmpeg, and Audio Separation).
#[allow(clippy::too_many_arguments)]
pub fn start_queue_worker(
    ui_weak: slint::Weak<AppWindow>,
    pending: Vec<QueueEntry>,
    settings_cfg: AppSettingsConfig,
    ffmpeg_bin: String,
    ytdlp_bin: String,
    vocal_engine: String,
    separation_machine: String,
    separation_mode: String,
    separation_model_id: String,
    separation_segment_size: i32,
    audio_sep_path: String,
    active_sep_env: Vec<(String, String)>,
    stop_flag: Arc<AtomicBool>,
    pause_flag: Arc<AtomicBool>,
    active_phase: Arc<AtomicU8>,
    active_pid: Arc<AtomicU32>,
    vcd_ignore_all: Arc<AtomicBool>,
    bad_sector_tx_slot: Arc<Mutex<Option<std::sync::mpsc::Sender<output_vcd::BadSectorAction>>>>,
    log_store: LogStore,
) {
    let total = pending.len();
    let enable_vocal_remover = settings_cfg.enable_vocal_remover;
    let enable_debugging = settings_cfg.enable_debugging;

    thread::spawn(move || {
        for (idx, entry) in pending.iter().enumerate() {
            if stop_flag.load(Ordering::SeqCst) {
                break;
            }
            while pause_flag.load(Ordering::SeqCst) && !stop_flag.load(Ordering::SeqCst) {
                thread::sleep(Duration::from_millis(150));
            }
            if stop_flag.load(Ordering::SeqCst) {
                break;
            }

            let item_id = entry.id;
            let filename = entry.filename.clone();
            let mut final_dest = entry.output_path.clone();
            let mut item_error: Option<String> = None;
            let mut item_cancelled = false;
            let mut step1_succeeded = false;

            if entry.origin_kind == "VCD" {
                if let Err(storage_err) = check_destination_storage(&final_dest) {
                    log_store.append(LogSource::Vcd, &storage_err);
                    item_error = Some(storage_err);
                } else {
                    let post_step = output_vcd::post_extraction_step(&entry.config);
                    let use_temp = post_step != output_vcd::VcdPostStep::None;
                    let extract_dest = if use_temp {
                        output_vcd::temp_mpg_path_for(&final_dest)
                    } else {
                        PathBuf::from(&final_dest)
                    };

                    active_phase.store(PHASE_VCD, Ordering::SeqCst);
                    update_row_and_global_progress(
                        &ui_weak,
                        item_id,
                        Some("Extracting"),
                        0.0,
                        idx,
                        total,
                        None,
                    );

                    let ui_prog = ui_weak.clone();
                    let ui_bs = ui_weak.clone();
                    let tx_slot_c = Arc::clone(&bad_sector_tx_slot);
                    let bs_filename = filename.clone();

                    let extract_res = output_vcd::extract_m2f2_mpeg(
                        Path::new(&entry.source_path),
                        &extract_dest,
                        &stop_flag,
                        &vcd_ignore_all,
                        &log_store,
                        move |pct| {
                            update_row_and_global_progress(
                                &ui_prog,
                                item_id,
                                None,
                                pct,
                                idx,
                                total,
                                None,
                            );
                        },
                        move |sector_idx, byte_offset, err_msg| {
                            let (tx, rx) = std::sync::mpsc::channel();
                            if let Ok(mut guard) = tx_slot_c.lock() {
                                *guard = Some(tx);
                            }
                            let msg = format!(
                                "File: {bs_filename}\nSector: {sector_idx} (byte offset {byte_offset})\nDetail: {err_msg}"
                            );
                            let ui_c = ui_bs.clone();
                            let _ = slint::invoke_from_event_loop(move || {
                                if let Some(ui) = ui_c.upgrade() {
                                    ui.set_bad_sector_message(msg.into());
                                    ui.set_show_bad_sector_dialog(true);
                                }
                            });
                            rx.recv().unwrap_or(output_vcd::BadSectorAction::Cancel)
                        },
                    );

                    match extract_res {
                        Err(output_vcd::ExtractError::Cancelled) => {
                            item_cancelled = true;
                            if use_temp {
                                output_vcd::remove_temp_file(&extract_dest, &log_store);
                            }
                        }
                        Err(output_vcd::ExtractError::Io(e)) => {
                            item_error = Some(e);
                            if use_temp {
                                output_vcd::remove_temp_file(&extract_dest, &log_store);
                            }
                        }
                        Ok(_) => {
                            if post_step != output_vcd::VcdPostStep::None {
                                let tmp_str = extract_dest.to_string_lossy().into_owned();
                                let (ff_status, ff_args) =
                                    if post_step == output_vcd::VcdPostStep::Remux {
                                        (
                                            "Remuxing",
                                            output_vcd::build_vcd_remux_args(
                                                &tmp_str,
                                                &final_dest,
                                            ),
                                        )
                                    } else {
                                        (
                                            "Converting",
                                            output::build_ffmpeg_args(
                                                &tmp_str,
                                                &final_dest,
                                                &entry.config,
                                            ),
                                        )
                                    };

                                active_phase.store(PHASE_FFMPEG, Ordering::SeqCst);
                                update_row_and_global_progress(
                                    &ui_weak,
                                    item_id,
                                    Some(ff_status),
                                    0.0,
                                    idx,
                                    total,
                                    None,
                                );

                                let total_dur = Arc::new(Mutex::new(None::<f64>));
                                let dur_c = Arc::clone(&total_dur);
                                let last_tick =
                                    Arc::new(Mutex::new(Instant::now() - Duration::from_secs(1)));
                                let ui_line = ui_weak.clone();

                                let ff_res = run_logged_process(
                                    &ffmpeg_bin,
                                    &ff_args,
                                    LogSource::FFmpeg,
                                    &log_store,
                                    &stop_flag,
                                    &active_pid,
                                    enable_debugging,
                                    move |line| {
                                        if let Some(d) = extract_ffmpeg_duration(line) {
                                            if let Ok(mut g) = dur_c.lock() {
                                                *g = Some(d);
                                            }
                                        }
                                        if let Some(t) = extract_ffmpeg_time(line) {
                                            let dur_opt = dur_c.lock().ok().and_then(|g| *g);
                                            if let Some(d) = dur_opt {
                                                if d > 0.0 {
                                                    if let Ok(mut guard) = last_tick.lock() {
                                                        if guard.elapsed()
                                                            >= Duration::from_millis(120)
                                                        {
                                                            *guard = Instant::now();
                                                            drop(guard);
                                                            let pct =
                                                                (t / d).clamp(0.0, 0.99) as f32;
                                                            update_row_and_global_progress(
                                                                &ui_line,
                                                                item_id,
                                                                None,
                                                                pct,
                                                                idx,
                                                                total,
                                                                None,
                                                            );
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    },
                                );
                                if let Err(e) = ff_res {
                                    item_error = Some(e);
                                }
                                output_vcd::remove_temp_file(&extract_dest, &log_store);
                            }
                        }
                    }
                }
            } else if entry.is_youtube {
                update_row_and_global_progress(
                    &ui_weak,
                    item_id,
                    Some("Checking"),
                    0.0,
                    idx,
                    total,
                    None,
                );
                if Path::new(&final_dest).exists() {
                    if let Some(ref probe) = entry.yt_probe {
                        final_dest = output_youtube::resolve_youtube_destination(
                            &probe.title,
                            entry.config.output_format.as_str(),
                            &settings_cfg,
                            &[],
                        );
                    }
                }
                update_row_and_global_progress(
                    &ui_weak,
                    item_id,
                    Some("Downloading"),
                    0.0,
                    idx,
                    total,
                    Some(&final_dest),
                );

                active_phase.store(PHASE_YTDLP, Ordering::SeqCst);
                if let Err(storage_err) = check_destination_storage(&final_dest) {
                    log_store.append(LogSource::YtDlp, &storage_err);
                    item_error = Some(storage_err);
                } else {
                let dl_args = output_youtube::build_ytdlp_download_args(
                    &entry.source_path,
                    &final_dest,
                    &entry.config,
                    &entry.yt_quality,
                    &settings_cfg,
                );

                let ui_line = ui_weak.clone();
                let last_tick = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(1)));
                let entered_merging = Arc::new(AtomicBool::new(false));
                let entered_merging_c = Arc::clone(&entered_merging);
                let res = run_logged_process(
                    &ytdlp_bin,
                    &dl_args,
                    LogSource::YtDlp,
                    &log_store,
                    &stop_flag,
                    &active_pid,
                    enable_debugging,
                    move |line| {
                        if line.contains("[Merger]") || line.contains("Merging formats") {
                            entered_merging_c.store(true, Ordering::SeqCst);
                            update_row_and_global_progress(
                                &ui_line,
                                item_id,
                                Some("Merging"),
                                0.0,
                                idx,
                                total,
                                None,
                            );
                        } else if let Some(pct) = extract_ytdlp_percent(line) {
                            if let Ok(mut guard) = last_tick.lock() {
                                if guard.elapsed() >= Duration::from_millis(120) {
                                    *guard = Instant::now();
                                    drop(guard);
                                    update_row_and_global_progress(
                                        &ui_line,
                                        item_id,
                                        None,
                                        pct,
                                        idx,
                                        total,
                                        None,
                                    );
                                }
                            }
                        }
                    },
                );
                if let Err(e) = res {
                    let _ = entered_merging.load(Ordering::SeqCst);
                    item_error = Some(e);
                } else {
                    step1_succeeded = true;
                }
                }
            }

            if item_error.is_none()
                && enable_vocal_remover
                && entry.config.media_kind != "Photo"
                && entry.config.stem_vocal_instrument
            {
                let sep_ctx = SeparationRunContext {
                    entry,
                    item_id,
                    idx,
                    total,
                    final_dest: &final_dest,
                    ffmpeg_bin: &ffmpeg_bin,
                    vocal_engine: &vocal_engine,
                    separation_machine: &separation_machine,
                    separation_mode: &separation_mode,
                    separation_model_id: &separation_model_id,
                    separation_segment_size,
                    audio_sep_path: &audio_sep_path,
                    active_sep_env: &active_sep_env,
                    settings_cfg: &settings_cfg,
                    enable_debugging,
                    ui_weak: &ui_weak,
                    stop_flag: &stop_flag,
                    active_pid: &active_pid,
                    active_phase: &active_phase,
                    log_store: &log_store,
                };
                run_separation_pipeline(&sep_ctx, &mut item_error, &mut step1_succeeded);
            } else if !entry.is_youtube && entry.origin_kind != "VCD" {
                update_row_and_global_progress(
                    &ui_weak,
                    item_id,
                    Some("Processing"),
                    0.0,
                    idx,
                    total,
                    None,
                );

                active_phase.store(PHASE_FFMPEG, Ordering::SeqCst);
                if let Err(storage_err) = check_destination_storage(&final_dest) {
                    log_store.append(LogSource::FFmpeg, &storage_err);
                    item_error = Some(storage_err);
                } else {
                let ff_args =
                    output::build_ffmpeg_args(&entry.source_path, &final_dest, &entry.config);
                let total_dur = Arc::new(Mutex::new(None::<f64>));
                let dur_c = Arc::clone(&total_dur);
                let last_tick = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(1)));
                let ui_line = ui_weak.clone();

                let res = run_logged_process(
                    &ffmpeg_bin,
                    &ff_args,
                    LogSource::FFmpeg,
                    &log_store,
                    &stop_flag,
                    &active_pid,
                    enable_debugging,
                    move |line| {
                        if let Some(d) = extract_ffmpeg_duration(line) {
                            if let Ok(mut g) = dur_c.lock() {
                                *g = Some(d);
                            }
                        }
                        if let Some(t) = extract_ffmpeg_time(line) {
                            let dur_opt = dur_c.lock().ok().and_then(|g| *g);
                            if let Some(d) = dur_opt {
                                if d > 0.0 {
                                    if let Ok(mut guard) = last_tick.lock() {
                                        if guard.elapsed() >= Duration::from_millis(120) {
                                            *guard = Instant::now();
                                            drop(guard);
                                            let pct = (t / d).clamp(0.0, 0.99) as f32;
                                            update_row_and_global_progress(
                                                &ui_line,
                                                item_id,
                                                None,
                                                pct,
                                                idx,
                                                total,
                                                None,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    },
                );
                if let Err(e) = res {
                    item_error = Some(e);
                }
                }
            }

            active_phase.store(PHASE_IDLE, Ordering::SeqCst);

            let final_item_status = if item_cancelled {
                "Cancelled".to_string()
            } else if stop_flag.load(Ordering::SeqCst) {
                "Stopped".to_string()
            } else if item_error.is_some() {
                if step1_succeeded {
                    "Partial Success".to_string()
                } else {
                    "Fail".to_string()
                }
            } else {
                "Done".to_string()
            };
            let final_prog = if final_item_status == "Done" { 1.0 } else { 0.0 };

            update_row_and_global_progress(
                &ui_weak,
                item_id,
                Some(&final_item_status),
                final_prog,
                idx,
                total,
                Some(&final_dest),
            );

            let status_c = final_item_status.clone();
            let dest_c = final_dest.clone();
            let ui_c = ui_weak.clone();
            let err_msg = item_error.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = ui_c.upgrade() {
                    let err_str: slint::SharedString = err_msg.as_deref().unwrap_or("").into();
                    ui.invoke_queue_item_sync(
                        item_id,
                        status_c.into(),
                        dest_c.into(),
                        final_prog,
                        err_str,
                    );
                    if let Some(err) = err_msg {
                        let short_err = err.lines().next().unwrap_or(&err);
                        ui.set_status_text(format!("Failed ({filename}): {short_err}").into());
                    }
                }
            });
        }

        let stopped = stop_flag.load(Ordering::SeqCst);
        let ui_c = ui_weak.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = ui_c.upgrade() {
                ui.set_is_encoding(false);
                ui.set_is_paused(false);
                ui.set_conversion_progress(if stopped { 0.0 } else { 1.0 });
                let summary_msg = if stopped {
                    "Encoding stopped by user."
                } else {
                    "All queued items processed."
                };
                ui.set_status_text(summary_msg.into());
                log_store.append(LogSource::System, summary_msg);
            }
        });
    });
}
