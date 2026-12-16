/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! Audio separation and Karaoke L/R remuxing pipeline for Nusa Media Mux.
//!
//! Handles the multi-stage stem separation workflow:
//! 1. **Demuxing**: extracts/converts video sources to audio matching `Export File Format` (keeping the original audio file when `media_kind == "Audio"`).
//! 2. **Separating audio**: runs `audio-separator` / `demucs` with the configured model, segment size, and GPU/CPU mode.
//! 3. **Stem Export & Remuxing**: saves `_Vocals` and `_Instrumental` stems in the destination folder, and optionally remuxes Instrumental (100% Left) + Original (100% Right).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::logviewer::{LogSource, LogStore};
use crate::queue::{update_row_and_global_progress, QueueEntry, PHASE_FFMPEG, PHASE_SEPARATION};
use crate::render::{
    extract_ffmpeg_duration, extract_ffmpeg_time, extract_sep_percent, run_logged_process,
};
use crate::{output_audio, output_youtube, settings, AppSettingsConfig, AppWindow};

/// Configuration and runtime handles passed into [`run_separation_pipeline`].
pub struct SeparationRunContext<'a> {
    pub entry: &'a QueueEntry,
    pub item_id: i32,
    pub idx: usize,
    pub total: usize,
    pub final_dest: &'a str,
    pub ffmpeg_bin: &'a str,
    pub vocal_engine: &'a str,
    pub separation_machine: &'a str,
    pub separation_mode: &'a str,
    pub separation_model_id: &'a str,
    pub separation_segment_size: i32,
    pub audio_sep_path: &'a str,
    pub active_sep_env: &'a [(String, String)],
    pub settings_cfg: &'a AppSettingsConfig,
    pub enable_debugging: bool,
    pub ui_weak: &'a slint::Weak<AppWindow>,
    pub stop_flag: &'a Arc<AtomicBool>,
    pub active_pid: &'a Arc<AtomicU32>,
    pub active_phase: &'a Arc<AtomicU8>,
    pub log_store: &'a LogStore,
}

/// Resolves the `audio-separator` binary path from Settings or `.venv-sep`.
pub fn resolve_separator_binary(audio_sep_path: &str, _vocal_engine: &str) -> String {
    if !audio_sep_path.trim().is_empty() {
        return audio_sep_path.trim().to_string();
    }
    let mut cands = Vec::new();
    #[cfg(target_os = "windows")]
    let venv_sub = ["Scripts", "audio-separator.exe"];
    #[cfg(not(target_os = "windows"))]
    let venv_sub = ["bin", "audio-separator"];
    if let Ok(d) = std::env::current_dir() {
        cands.push(d.join(".venv-sep").join(venv_sub[0]).join(venv_sub[1]));
    }
    if let Ok(exe) = std::env::current_exe() {
        for anc in exe.ancestors() {
            cands.push(anc.join(".venv-sep").join(venv_sub[0]).join(venv_sub[1]));
        }
    }
    if let Some(p) = cands.into_iter().find(|p| p.is_file()) {
        p.to_string_lossy().into_owned()
    } else {
        "audio-separator".to_string()
    }
}

/// Builds engine-specific `audio-separator` CLI arguments based on engine & model extension:
/// - **MDX-NET** (`.onnx`): appends `--mdx_segment_size <val>`
/// - **Demucs** (`.yaml`): appends `--demucs_segment_size <seconds>`
/// - **MDXC / Roformer** (`.ckpt`): omits segment-size override so built-in YAML config is used
/// - **VR Arch** (`.pth`): appends `--vr_window_size <val>` when valid (`320`, `512`, `1024`)
fn build_audio_separator_args(
    sep_input: &str,
    sep_dir_str: &str,
    sep_output_format: &str,
    vocal_engine: &str,
    model_id: &str,
    segment_size: i32,
) -> Vec<String> {
    let mut args = vec![
        sep_input.to_string(),
        "--output_dir".to_string(),
        sep_dir_str.to_string(),
        "--output_format".to_string(),
        sep_output_format.to_string(),
        "-m".to_string(),
        model_id.to_string(),
    ];

    let eng_key = settings::vocal_engine_to_ini(vocal_engine);
    let seg = segment_size.max(1);
    if eng_key == "mdxc" || model_id.ends_with(".ckpt") {
        // MDXC / Roformer: intentionally omit --mdx_segment_size and --mdxc_segment_size
        // so audio-separator uses the model's native YAML configuration without tensor shape mismatch.
    } else if eng_key == "demucs" || model_id.ends_with(".yaml") {
        args.push("--demucs_segment_size".to_string());
        args.push(seg.to_string());
    } else if eng_key == "vr" || model_id.ends_with(".pth") {
        if matches!(seg, 320 | 512 | 1024) {
            args.push("--vr_window_size".to_string());
            args.push(seg.to_string());
        }
    } else {
        // MDX-NET (.onnx)
        args.push("--mdx_segment_size".to_string());
        args.push(seg.to_string());
    }

    args
}

/// Executes the full Demuxing -> Separating audio -> Stem Export / Karaoke Remuxing pipeline.
///
/// Updates `item_error` and `step1_succeeded` in place so the caller can distinguish `"Fail"`
/// from `"Partial Success"`.
pub fn run_separation_pipeline(
    ctx: &SeparationRunContext<'_>,
    item_error: &mut Option<String>,
    step1_succeeded: &mut bool,
) {
    let sep_out_dir = Path::new(ctx.final_dest)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();

    let mut sep_input = if ctx.entry.is_youtube {
        ctx.final_dest.to_string()
    } else {
        ctx.entry.source_path.clone()
    };

    // Step A: Demux / convert video source to audio before separation
    let src_ext = Path::new(&sep_input)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let is_video_source = ctx.entry.config.media_kind == "Video"
        || ctx.entry.origin_kind == "Video"
        || matches!(
            src_ext.as_str(),
            "mp4" | "mkv" | "mov" | "avi" | "wmv" | "webm" | "flv" | "mpg"
                | "mpeg" | "ts" | "mts" | "m4v" | "3gp" | "vob" | "rmvb" | "ogv"
        );

    if is_video_source {
        update_row_and_global_progress(
            ctx.ui_weak,
            ctx.item_id,
            Some("Demuxing"),
            0.0,
            ctx.idx,
            ctx.total,
            None,
        );
        ctx.active_phase.store(PHASE_FFMPEG, Ordering::SeqCst);
        let demux_ext = if ctx.entry.config.media_kind == "Audio"
            && !ctx.entry.config.output_format.trim().is_empty()
        {
            ctx.entry.config.output_format.as_str()
        } else {
            "mp3"
        };
        let orig_stem = if ctx.entry.is_youtube {
            ctx.entry
                .yt_probe
                .as_ref()
                .map(|p| output_youtube::sanitize_filename(&p.title))
                .unwrap_or_else(|| "youtube_audio".to_string())
        } else {
            Path::new(&ctx.entry.source_path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("output")
                .to_string()
        };
        let keep_demux_in_dest =
            ctx.entry.config.media_kind == "Audio" && !ctx.entry.config.karaoke_lr_channel;
        let demux_target = if keep_demux_in_dest {
            let _ = std::fs::create_dir_all(&sep_out_dir);
            sep_out_dir
                .join(format!(
                    "{orig_stem}{}.{demux_ext}",
                    ctx.settings_cfg.default_prefix
                ))
                .to_string_lossy()
                .into_owned()
        } else {
            std::env::temp_dir()
                .join(format!("nusa_demux_{}.{demux_ext}", ctx.item_id))
                .to_string_lossy()
                .into_owned()
        };

        let mut demux_args = vec![
            "-y".to_string(),
            "-i".to_string(),
            sep_input.clone(),
            "-vn".to_string(),
        ];
        if ctx.entry.config.media_kind == "Audio" {
            let mut a_cfg = ctx.entry.config.clone();
            if a_cfg.audio_encoder == "Passthrough / Copy" {
                a_cfg.audio_encoder = "MP3".into();
            }
            output_audio::append_audio_args(&mut demux_args, &a_cfg);
        } else {
            demux_args.extend([
                "-c:a".to_string(),
                "libmp3lame".to_string(),
                "-q:a".to_string(),
                "2".to_string(),
            ]);
        }
        demux_args.push(demux_target.clone());

        let total_dur = Arc::new(Mutex::new(None::<f64>));
        let dur_c = Arc::clone(&total_dur);
        let last_tick = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(1)));
        let ui_line = ctx.ui_weak.clone();
        let item_id = ctx.item_id;
        let idx = ctx.idx;
        let total = ctx.total;

        if let Err(e) = run_logged_process(
            ctx.ffmpeg_bin,
            &demux_args,
            LogSource::FFmpeg,
            ctx.log_store,
            ctx.stop_flag,
            ctx.active_pid,
            ctx.enable_debugging,
            move |line| {
                if let Some(d) = extract_ffmpeg_duration(line) {
                    *dur_c.lock().unwrap() = Some(d);
                }
                if let Some(t) = extract_ffmpeg_time(line) {
                    if let Some(d) = *dur_c.lock().unwrap() {
                        if d > 0.0 {
                            let mut guard = last_tick.lock().unwrap();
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
            },
        ) {
            *item_error = Some(e);
        } else {
            *step1_succeeded = true;
            sep_input = demux_target;
        }
    }

    // Step B: Separating audio
    if item_error.is_none() && ctx.separation_machine == "Remote" {
        *item_error = Some(
            "Remote GPU server audio separation is coming soon (not yet implemented).".to_string(),
        );
    } else if item_error.is_none() {
        update_row_and_global_progress(
            ctx.ui_weak,
            ctx.item_id,
            Some("Separating audio"),
            0.0,
            ctx.idx,
            ctx.total,
            None,
        );
        ctx.active_phase.store(PHASE_SEPARATION, Ordering::SeqCst);
        let sep_dir_str = sep_out_dir.to_string_lossy().into_owned();
        let resolved_sep_bin = resolve_separator_binary(ctx.audio_sep_path, ctx.vocal_engine);
        let sep_output_format = if ctx.entry.config.media_kind == "Audio"
            && !ctx.entry.config.output_format.trim().is_empty()
        {
            ctx.entry.config.output_format.trim().to_ascii_lowercase()
        } else {
            "wav".to_string()
        };
        let sep_path_obj = Path::new(&resolved_sep_bin);
        let is_py_script = sep_path_obj
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("py"))
            .unwrap_or(false);

        let force_cpu = ctx.separation_mode.eq_ignore_ascii_case("CPU")
            || ctx
                .active_sep_env
                .iter()
                .any(|(k, v)| k == "CUDA_VISIBLE_DEVICES" && v == "-1");

        let eng_key = settings::vocal_engine_to_ini(ctx.vocal_engine);
        let is_mdxc = eng_key == "mdxc" || ctx.separation_model_id.ends_with(".ckpt");
        if is_mdxc && !force_cpu && ctx.settings_cfg.current_vram_mb < 4096 {
            *item_error = Some(format!(
                "MDXC / Roformer model '{}' requires at least 4 GB GPU VRAM (detected {} MB) or CPU mode to avoid GPU TDR crash.",
                ctx.separation_model_id, ctx.settings_cfg.current_vram_mb
            ));
            return;
        }

        let core_args = build_audio_separator_args(
            &sep_input,
            &sep_dir_str,
            &sep_output_format,
            ctx.vocal_engine,
            ctx.separation_model_id,
            ctx.separation_segment_size,
        );

        let (sep_bin, sep_args): (String, Vec<String>) = if is_py_script {
            let parent_dir = sep_path_obj
                .parent()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
            let py_bin = settings::resolve_uvr_python(&parent_dir);
            let mut full = vec![resolved_sep_bin];
            full.extend(core_args);
            (py_bin, full)
        } else {
            (resolved_sep_bin, core_args)
        };

        if force_cpu {
            unsafe {
                std::env::set_var("CUDA_VISIBLE_DEVICES", "-1");
            }
        } else {
            unsafe {
                std::env::remove_var("CUDA_VISIBLE_DEVICES");
            }
        }

        let ui_line = ctx.ui_weak.clone();
        let last_tick = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(1)));
        let item_id = ctx.item_id;
        let idx = ctx.idx;
        let total = ctx.total;

        if let Err(e) = run_logged_process(
            &sep_bin,
            &sep_args,
            LogSource::Separation,
            ctx.log_store,
            ctx.stop_flag,
            ctx.active_pid,
            ctx.enable_debugging,
            move |line| {
                if let Some(pct) = extract_sep_percent(line) {
                    let mut guard = last_tick.lock().unwrap();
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
            },
        ) {
            *item_error = Some(e);
        } else {
            *step1_succeeded = true;
        }
    }

    // Step C1: Always finalize & keep separated Vocals and Instrumental stems in destination folder
    let mut saved_inst_path: Option<String> = None;
    if item_error.is_none() {
        let stem_base = Path::new(&sep_input)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        let out_base = if ctx.entry.is_youtube {
            ctx.entry
                .yt_probe
                .as_ref()
                .map(|p| output_youtube::sanitize_filename(&p.title))
                .unwrap_or_else(|| "youtube_audio".to_string())
        } else {
            Path::new(&ctx.entry.source_path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("output")
                .to_string()
        };
        let export_ext = if ctx.entry.config.media_kind == "Audio" {
            ctx.entry.config.output_format.as_str()
        } else {
            "mp3"
        };

        let find_stem = |is_inst: bool| -> Option<PathBuf> {
            std::fs::read_dir(&sep_out_dir)
                .ok()?
                .filter_map(Result::ok)
                .map(|e| e.path())
                .find(|p| {
                    let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                    let low = name.to_lowercase();
                    let ext_ok = low.ends_with(&format!(".{export_ext}")) || low.ends_with(".wav");
                    let matches_base = stem_base.is_empty() || name.contains(stem_base);
                    if is_inst {
                        ext_ok
                            && matches_base
                            && (low.contains("instrumental") || low.contains("no_vocals"))
                    } else {
                        ext_ok && matches_base && low.contains("vocals") && !low.contains("no_vocals")
                    }
                })
        };

        let mut stem_targets = Vec::new();
        if let Some(inst_src) = find_stem(true) {
            let dest_inst = sep_out_dir
                .join(format!(
                    "{out_base}{}.{export_ext}",
                    ctx.settings_cfg.instrumental_stem_prefix
                ))
                .to_string_lossy()
                .into_owned();
            saved_inst_path = Some(dest_inst.clone());
            stem_targets.push((inst_src, dest_inst));
        }
        if let Some(voc_src) = find_stem(false) {
            let dest_voc = sep_out_dir
                .join(format!(
                    "{out_base}{}.{export_ext}",
                    ctx.settings_cfg.vocal_stem_prefix
                ))
                .to_string_lossy()
                .into_owned();
            stem_targets.push((voc_src, dest_voc));
        }

        if !stem_targets.is_empty() {
            if !ctx.entry.config.karaoke_lr_channel {
                update_row_and_global_progress(
                    ctx.ui_weak,
                    ctx.item_id,
                    Some("Muxing"),
                    0.0,
                    ctx.idx,
                    ctx.total,
                    None,
                );
            }
            ctx.active_phase.store(PHASE_FFMPEG, Ordering::SeqCst);
            for (src_stem, dest_stem) in stem_targets {
                if item_error.is_some() {
                    break;
                }
                let src_str = src_stem.to_string_lossy().into_owned();
                if src_str.eq_ignore_ascii_case(&dest_stem) {
                    continue;
                }
                let src_ext = src_stem
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if src_ext == export_ext.to_ascii_lowercase() {
                    let _ = std::fs::remove_file(&dest_stem);
                    if std::fs::rename(&src_stem, &dest_stem).is_err() {
                        if let Err(e) = std::fs::copy(&src_stem, &dest_stem) {
                            *item_error = Some(format!("Failed to save stem {dest_stem}: {e}"));
                        } else {
                            let _ = std::fs::remove_file(&src_stem);
                        }
                    }
                    continue;
                }
                let mut conv_args = vec!["-y".to_string(), "-i".to_string(), src_str];
                let mut stem_cfg = ctx.entry.config.clone();
                if stem_cfg.audio_encoder == "Passthrough / Copy" {
                    stem_cfg.audio_encoder = "MP3".into();
                }
                output_audio::append_audio_args(&mut conv_args, &stem_cfg);
                conv_args.push(dest_stem);
                if let Err(e) = run_logged_process(
                    ctx.ffmpeg_bin,
                    &conv_args,
                    LogSource::FFmpeg,
                    ctx.log_store,
                    ctx.stop_flag,
                    ctx.active_pid,
                    ctx.enable_debugging,
                    |_| {},
                ) {
                    *item_error = Some(e);
                } else {
                    let _ = std::fs::remove_file(&src_stem);
                }
            }
        }
    }

    // Step C2: Remuxing L/R Karaoke (100% Left = Instrument, 100% Right = Original Audio), keeping Vocals & Instrumental files!
    if item_error.is_none() && ctx.entry.config.karaoke_lr_channel {
        let remux_label = if ctx.entry.config.media_kind == "Audio" {
            "Remuxing"
        } else {
            "Muxing"
        };
        update_row_and_global_progress(
            ctx.ui_weak,
            ctx.item_id,
            Some(remux_label),
            0.0,
            ctx.idx,
            ctx.total,
            None,
        );
        ctx.active_phase.store(PHASE_FFMPEG, Ordering::SeqCst);

        let inst_file = saved_inst_path.unwrap_or_else(|| sep_input.clone());
        let orig_audio_src = if ctx.entry.is_youtube {
            ctx.final_dest.to_string()
        } else {
            ctx.entry.source_path.clone()
        };

        let mut mux_args = vec![
            "-y".to_string(),
            "-i".to_string(),
            orig_audio_src,
            "-i".to_string(),
            inst_file,
            "-filter_complex".to_string(),
            "[1:a]aformat=channel_layouts=mono[inst];[0:a]aformat=channel_layouts=mono[orig];[inst][orig]join=inputs=2:channel_layout=stereo[aout]".to_string(),
        ];
        if ctx.entry.config.media_kind == "Video" {
            mux_args.extend([
                "-map".to_string(),
                "0:v:0".to_string(),
                "-map".to_string(),
                "[aout]".to_string(),
                "-c:v".to_string(),
                "copy".to_string(),
            ]);
        } else {
            mux_args.extend(["-map".to_string(), "[aout]".to_string()]);
        }
        let mut remux_cfg = ctx.entry.config.clone();
        if remux_cfg.audio_encoder == "Passthrough / Copy" {
            remux_cfg.audio_encoder = "AAC / HE-AAC".into();
        }
        output_audio::append_audio_args(&mut mux_args, &remux_cfg);
        mux_args.push(ctx.final_dest.to_string());

        let total_dur = Arc::new(Mutex::new(None::<f64>));
        let dur_c = Arc::clone(&total_dur);
        let last_tick = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(1)));
        let ui_line = ctx.ui_weak.clone();
        let item_id = ctx.item_id;
        let idx = ctx.idx;
        let total = ctx.total;

        if let Err(e) = run_logged_process(
            ctx.ffmpeg_bin,
            &mux_args,
            LogSource::FFmpeg,
            ctx.log_store,
            ctx.stop_flag,
            ctx.active_pid,
            ctx.enable_debugging,
            move |line| {
                if let Some(d) = extract_ffmpeg_duration(line) {
                    *dur_c.lock().unwrap() = Some(d);
                }
                if let Some(t) = extract_ffmpeg_time(line) {
                    if let Some(d) = *dur_c.lock().unwrap() {
                        if d > 0.0 {
                            let mut guard = last_tick.lock().unwrap();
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
            },
        ) {
            *item_error = Some(e);
        }
    }
}
