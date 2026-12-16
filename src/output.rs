/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! Shared media-output utilities: tool availability checks, hardware acceleration probing,
//! output path collision resolution, FFmpeg argument dispatch, and L/R waveform analysis.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{output_audio, output_photo, output_video};
use crate::{AppSettingsConfig, OutputEncodingConfig, SelectedMediaInfo};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

/// Checks whether the configured FFmpeg binary can be executed (`ffmpeg -version`).
pub fn is_ffmpeg_available(ffmpeg_bin: &str) -> bool {
    let trimmed = ffmpeg_bin.trim();
    if trimmed.is_empty() {
        return false;
    }
    let mut cmd = Command::new(trimmed);
    cmd.arg("-version");
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    cmd.output().map(|o| o.status.success()).unwrap_or(false)
}

/// Checks whether the configured YT-DLP binary can be executed (`yt-dlp --version`).
pub fn is_ytdlp_available(ytdlp_bin: &str) -> bool {
    let trimmed = ytdlp_bin.trim();
    if trimmed.is_empty() {
        return false;
    }
    let mut cmd = Command::new(trimmed);
    cmd.arg("--version");
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    cmd.output().map(|o| o.status.success()).unwrap_or(false)
}

/// Probes `ffmpeg -hide_banner -encoders` to choose the best default HW acceleration.
///
/// Priority:
/// 1. NVIDIA NVENC / AMD AMF / Apple VideoToolbox (if available)
/// 2. Intel Quick Sync (QSV) (if none of the above are available)
/// 3. None (Software only)
pub fn detect_default_hw_accel(ffmpeg_bin: &str) -> &'static str {
    let mut cmd = Command::new(ffmpeg_bin);
    cmd.args(["-hide_banner", "-encoders"]);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW

    let Ok(out) = cmd.output() else {
        return "None (Software only)";
    };

    if !out.status.success() {
        return "None (Software only)";
    }

    let text = String::from_utf8_lossy(&out.stdout);
    if text.contains("h264_nvenc") || text.contains("hevc_nvenc") {
        "NVIDIA NVENC"
    } else if text.contains("h264_amf") || text.contains("hevc_amf") {
        "AMD AMF / VCE"
    } else if text.contains("h264_videotoolbox") || text.contains("hevc_videotoolbox") {
        "Apple VideoToolbox"
    } else if text.contains("h264_qsv") || text.contains("hevc_qsv") {
        "Intel Quick Sync (QSV)"
    } else {
        "None (Software only)"
    }
}

/// Builds a concise preset description for the Queue list's Preset column.
pub fn build_preset_summary(cfg: &OutputEncodingConfig) -> String {
    let fmt = cfg.output_format.to_uppercase();
    match cfg.media_kind.as_str() {
        "Photo" => {
            if cfg.resolution == "Custom" {
                format!("{fmt} ({}x{})", cfg.custom_width, cfg.custom_height)
            } else {
                format!("{fmt} ({})", cfg.resolution)
            }
        }
        "Audio" => {
            let mut parts = vec![fmt, cfg.audio_encoder.to_string()];
            if !cfg.audio_bitrate_auto {
                parts.push(format!("{}k", cfg.audio_bitrate_kbps));
            }
            if cfg.stem_vocal_instrument {
                if cfg.karaoke_lr_channel {
                    parts.push("Karaoke L/R".to_string());
                } else {
                    parts.push("Vocal+Inst Stem".to_string());
                }
            }
            parts.join(" / ")
        }
        _ => {
            let mut parts = vec![fmt, cfg.video_encoder.to_string(), cfg.audio_encoder.to_string()];
            if cfg.stem_vocal_instrument {
                if cfg.karaoke_lr_channel {
                    parts.push("Karaoke L/R".to_string());
                } else {
                    parts.push("Stem".to_string());
                }
            }
            parts.join(" / ")
        }
    }
}

/// Computes the output file path applying output location, category prefix rules,
/// and sequence numbering (`_1`, `_2`, ...) if a file with the same name already exists.
pub fn resolve_output_path(
    cfg: &OutputEncodingConfig,
    settings: &AppSettingsConfig,
    existing_destinations: &[String],
) -> String {
    let src = cfg.source_path.trim();
    if src.is_empty() {
        return "(No source selected)".to_string();
    }

    let is_url = src.starts_with("http://") || src.starts_with("https://");
    let src_path = Path::new(src);

    let stem = if is_url {
        "youtube_download".to_string()
    } else {
        src_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output")
            .to_string()
    };

    let output_dir: PathBuf = if settings.output_same_as_source && !is_url {
        src_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
    } else if !settings.custom_output_dir.trim().is_empty() {
        PathBuf::from(settings.custom_output_dir.trim())
    } else {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    };

    let suffix = if cfg.media_kind != "Photo" && cfg.stem_vocal_instrument {
        if cfg.karaoke_lr_channel {
            settings.karaoke_lr_prefix.as_str()
        } else {
            settings.instrumental_stem_prefix.as_str()
        }
    } else {
        settings.default_prefix.as_str()
    };

    let ext = cfg.output_format.trim().trim_start_matches('.');
    let base = format!("{stem}{suffix}");

    let initial = output_dir.join(format!("{base}.{ext}"));
    let initial_str = initial.to_string_lossy().into_owned();
    let in_queue = |p: &str| existing_destinations.iter().any(|d| d.eq_ignore_ascii_case(p));

    if !initial.exists() && !in_queue(&initial_str) {
        return initial_str;
    }

    let mut seq = 1usize;
    loop {
        let candidate = output_dir.join(format!("{base}_{seq}.{ext}"));
        let candidate_str = candidate.to_string_lossy().into_owned();
        if !candidate.exists() && !in_queue(&candidate_str) {
            return candidate_str;
        }
        seq += 1;
    }
}

pub fn build_ffmpeg_args(source: &str, output: &str, cfg: &OutputEncodingConfig) -> Vec<String> {
    match cfg.media_kind.as_str() {
        "Photo" => output_photo::build_photo_ffmpeg_args(source, output, cfg),
        "Audio" => output_audio::build_audio_ffmpeg_args(source, output, cfg),
        _ => output_video::build_video_ffmpeg_args(source, output, cfg),
    }
}

pub fn build_selected_media_info(
    source_path: &str,
    output_path: &str,
    status: &str,
    is_youtube: bool,
    cfg: &OutputEncodingConfig,
    source_summary: Option<&crate::exif::SourceMediaSummary>,
) -> SelectedMediaInfo {
    let resolution_display = if cfg.resolution == "Custom" {
        format!("{}x{} px", cfg.custom_width.trim(), cfg.custom_height.trim())
    } else {
        cfg.resolution.to_string()
    };

    let v_bitrate = if cfg.video_bitrate_auto {
        "Auto (Follow Source)".to_string()
    } else {
        format!("{} Kbps", cfg.video_bitrate_kbps)
    };

    let a_bitrate = if cfg.audio_bitrate_auto {
        "Auto (Follow Source)".to_string()
    } else {
        format!("{} Kbps", cfg.audio_bitrate_kbps)
    };

    let karaoke = if cfg.stem_vocal_instrument {
        if cfg.karaoke_lr_channel {
            "Enabled (Left: Instrument, Right: Original)".to_string()
        } else {
            "Enabled (Stem Vocal & Instrument)".to_string()
        }
    } else {
        "Disabled".to_string()
    };

    let exp_format = cfg.output_format.to_uppercase();
    let exp_dpi: String = if cfg.dpi.trim().is_empty() {
        "Follow Source".into()
    } else {
        cfg.dpi.to_string()
    };
    let exp_bd: String = if cfg.bit_depth.trim().is_empty() {
        "Follow Source".into()
    } else {
        cfg.bit_depth.to_string()
    };

    let (
        src_fmt,
        src_v_enc,
        src_v_br,
        src_res,
        src_ar,
        src_fps,
        src_cs,
        src_a_enc,
        src_a_br,
        src_sr,
        src_dpi,
        src_bd,
        src_hdr,
    ) = if let Some(s) = source_summary {
        (
            s.format.clone(),
            s.video_encoder.clone(),
            s.video_bitrate.clone(),
            s.resolution.clone(),
            s.aspect_ratio.clone(),
            s.fps.clone(),
            s.color_space.clone(),
            s.audio_encoder.clone(),
            s.audio_bitrate.clone(),
            s.sampling_rate.clone(),
            s.dpi.clone(),
            s.bit_depth.clone(),
            s.hdr.clone(),
        )
    } else {
        (
            exp_format.clone(),
            cfg.video_encoder.to_string(),
            v_bitrate.clone(),
            resolution_display.clone(),
            cfg.aspect_ratio.to_string(),
            cfg.fps.to_string(),
            cfg.color_space.to_string(),
            cfg.audio_encoder.to_string(),
            a_bitrate.clone(),
            cfg.sampling_rate.to_string(),
            exp_dpi.clone(),
            exp_bd.clone(),
            cfg.hdr.to_string(),
        )
    };

    SelectedMediaInfo {
        has_selection: true,
        is_youtube,
        media_category: cfg.media_kind.clone(),
        status: status.into(),
        source_path: source_path.into(),
        destination_path: output_path.into(),
        format: exp_format.into(),
        video_encoder: cfg.video_encoder.clone(),
        video_bitrate: v_bitrate.into(),
        resolution: resolution_display.into(),
        aspect_ratio: cfg.aspect_ratio.clone(),
        fps: cfg.fps.clone(),
        color_space: cfg.color_space.clone(),
        audio_encoder: cfg.audio_encoder.clone(),
        audio_bitrate: a_bitrate.into(),
        sampling_rate: cfg.sampling_rate.clone(),
        karaoke_stemming: karaoke.into(),
        dpi: exp_dpi.into(),
        bit_depth: exp_bd.into(),
        hdr: cfg.hdr.clone(),
        source_format: src_fmt.into(),
        source_video_encoder: src_v_enc.into(),
        source_video_bitrate: src_v_br.into(),
        source_resolution: src_res.into(),
        source_aspect_ratio: src_ar.into(),
        source_fps: src_fps.into(),
        source_color_space: src_cs.into(),
        source_audio_encoder: src_a_enc.into(),
        source_audio_bitrate: src_a_br.into(),
        source_sampling_rate: src_sr.into(),
        source_dpi: src_dpi.into(),
        source_bit_depth: src_bd.into(),
        source_hdr: src_hdr.into(),
    }
}

pub struct WaveformAnalysis {
    pub left_peaks: Vec<f32>,
    pub right_peaks: Vec<f32>,
    pub summary: String,
}

/// Decodes up to 2 channels of audio via FFmpeg (`-ac 2 -ar 2000 -f s16le pipe:1`)
/// and computes 48-bin peak amplitudes for Channel 1 (Left) and Channel 2 (Right)
/// plus the normalized RMS channel difference percentage.
pub fn analyze_lr_waveform(ffmpeg_bin: &str, file_path: &str) -> Result<WaveformAnalysis, String> {
    let path = file_path.trim();
    if path.is_empty() || !Path::new(path).exists() {
        return Err("File not found. Convert/export the file first or browse an existing file.".to_string());
    }

    let mut cmd = Command::new(ffmpeg_bin);
    cmd.args([
        "-v",
        "error",
        "-i",
        path,
        "-vn",
        "-ac",
        "2",
        "-ar",
        "2000",
        "-f",
        "s16le",
        "pipe:1",
    ]);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW

    let out = cmd
        .output()
        .map_err(|e| format!("Failed to run FFmpeg for wave analysis: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "FFmpeg failed to decode audio stream.".to_string()
        } else {
            err
        });
    }

    let bytes = &out.stdout;
    let total_frames = bytes.len() / 4;
    if total_frames == 0 {
        return Err("No audio samples found in file.".to_string());
    }

    const BINS: usize = 48;
    let mut left_peaks = vec![0.0_f32; BINS];
    let mut right_peaks = vec![0.0_f32; BINS];
    let mut diff_sq_sum: f64 = 0.0;
    let mut energy_sum: f64 = 0.0;

    for (i, chunk) in bytes.chunks_exact(4).enumerate() {
        let l = i16::from_le_bytes([chunk[0], chunk[1]]) as f32 / 32768.0;
        let r = i16::from_le_bytes([chunk[2], chunk[3]]) as f32 / 32768.0;
        let bin = (i * BINS) / total_frames;
        let bin = bin.min(BINS - 1);
        let al = l.abs();
        let ar = r.abs();
        if al > left_peaks[bin] {
            left_peaks[bin] = al;
        }
        if ar > right_peaks[bin] {
            right_peaks[bin] = ar;
        }
        let d = (l - r) as f64;
        diff_sq_sum += d * d;
        energy_sum += ((l as f64) * (l as f64) + (r as f64) * (r as f64)) * 0.5;
    }

    let diff_percent = if energy_sum > 1e-9 {
        ((diff_sq_sum / (2.0 * energy_sum)).sqrt() * 100.0).clamp(0.0, 100.0) as f32
    } else {
        0.0
    };

    let summary = if diff_percent < 1.0 {
        format!(
            "Channels are nearly identical ({diff_percent:.1}% difference) — Mono / Dual-Mono."
        )
    } else {
        format!(
            "Channel 1 (Left) and Channel 2 (Right) differ by {diff_percent:.1}% — Distinct L/R channels verified."
        )
    };

    Ok(WaveformAnalysis {
        left_peaks,
        right_peaks,
        summary,
    })
}
