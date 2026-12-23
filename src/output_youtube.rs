/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! YouTube probing (`yt-dlp -F -j`), quality/format enumeration, filename sanitization,
//! and download/merge CLI argument generation.

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;

use crate::{settings, AppSettingsConfig, OutputEncodingConfig};

/// Metadata and available video/audio quality options returned by `yt-dlp -F -j`.
#[derive(Clone, Debug)]
pub struct YouTubeProbeResult {
    pub url: String,
    pub title: String,
    pub channel: String,
    pub duration: String,
    pub thumbnail_url: String,
    pub video_qualities: Vec<String>,
    pub audio_qualities: Vec<String>,
}

/// Replaces OS-unsupported filename characters (`\ / : * ? " < > |` and control chars) with `_`.
pub fn sanitize_filename(name: &str) -> String {
    let sanitized: String = name
        .chars()
        .map(|c| match c {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let trimmed = sanitized.trim().trim_matches('.');
    if trimmed.is_empty() {
        "youtube_video".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Formats a duration in seconds as `HH:MM:SS` or `MM:SS` (or `"-"` when unknown).
pub fn format_duration(secs: Option<f64>) -> String {
    let Some(s) = secs else {
        return "-".to_string();
    };
    let total = s.max(0.0) as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let sec = total % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{sec:02}")
    } else {
        format!("{m:02}:{sec:02}")
    }
}

/// Builds a default [`OutputEncodingConfig`] for a YouTube download (`mp4`, video copy, AAC audio).
pub fn default_youtube_config(url: &str, title: &str, app_settings: &AppSettingsConfig) -> OutputEncodingConfig {
    let mut cfg = OutputEncodingConfig {
        source_path: url.into(),
        destination_path: "".into(),
        media_kind: "Video".into(),
        output_format: "mp4".into(),
        video_encoder: "Passthrough / Copy".into(),
        hw_accel: "None (Software only)".into(),
        color_space: "Auto (Follow Source)".into(),
        audio_encoder: "AAC / HE-AAC".into(),
        audio_passthrough: "None".into(),
        video_bitrate_auto: true,
        video_bitrate_kbps: "".into(),
        resolution: "Auto (Follow Source)".into(),
        aspect_ratio: "Auto".into(),
        custom_width: "".into(),
        custom_height: "".into(),
        fps: "Auto (Follow Source)".into(),
        audio_bitrate_auto: true,
        audio_bitrate_kbps: "".into(),
        sampling_rate: "Auto (Follow Source)".into(),
        stem_vocal_instrument: false,
        karaoke_lr_channel: false,
        dpi: "".into(),
        bit_depth: "".into(),
        hdr: "No".into(),
        photo_quality_mode: "Auto (Follow Source)".into(),
        photo_quality: 80,
        photo_lossless: false,
        repair_timestamps: false,
    };
    cfg.destination_path = resolve_youtube_destination(title, "mp4", app_settings, &[]).into();
    cfg
}

/// Resolves a collision-free destination path for a YouTube download using settings output rules.
pub fn resolve_youtube_destination(
    title: &str,
    ext: &str,
    app_settings: &AppSettingsConfig,
    existing_destinations: &[String],
) -> String {
    resolve_youtube_destination_with_override(title, ext, app_settings, existing_destinations, None)
}

pub fn resolve_youtube_destination_with_override(
    title: &str,
    ext: &str,
    app_settings: &AppSettingsConfig,
    existing_destinations: &[String],
    session_dir_override: Option<&str>,
) -> String {
    let dir: PathBuf = if let Some(ov) = session_dir_override.map(str::trim).filter(|s| !s.is_empty()) {
        PathBuf::from(ov)
    } else if !app_settings.output_same_as_source
        && !app_settings.custom_output_dir.trim().is_empty()
    {
        PathBuf::from(app_settings.custom_output_dir.trim())
    } else if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        let dl = PathBuf::from(home).join("Downloads");
        if dl.is_dir() {
            dl
        } else {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        }
    } else {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    };

    let prefix = app_settings.default_prefix.trim();
    let base = format!("{}{}", sanitize_filename(title), prefix);
    let ext = ext.trim().trim_start_matches('.');
    let initial = dir.join(format!("{base}.{ext}"));
    let initial_str = initial.to_string_lossy().into_owned();
    let in_queue = |p: &str| existing_destinations.iter().any(|d| d.eq_ignore_ascii_case(p));

    if !initial.exists() && !in_queue(&initial_str) {
        return initial_str;
    }

    let mut seq = 1usize;
    loop {
        let candidate = dir.join(format!("{base}_{seq}.{ext}"));
        let candidate_str = candidate.to_string_lossy().into_owned();
        if !candidate.exists() && !in_queue(&candidate_str) {
            return candidate_str;
        }
        seq += 1;
    }
}

/// Runs `yt-dlp -F -j <url>` to validate availability and parse metadata & formats.
pub fn probe_youtube(url: &str, app_settings: &AppSettingsConfig) -> Result<YouTubeProbeResult, String> {
    let ytdlp = settings::resolve_ytdlp_bin(app_settings);
    let mut args = settings::ytdlp_cookie_args(app_settings);
    args.extend(["-F".to_string(), "-j".to_string(), url.to_string()]);

    let mut cmd = Command::new(&ytdlp);
    cmd.args(&args);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW

    let out = cmd
        .output()
        .map_err(|_| "Invalid URL or video not found".to_string())?;

    if !out.status.success() {
        return Err("Invalid URL or video not found".to_string());
    }

    let stdout = String::from_utf8_lossy(&out.stdout);
    // yt-dlp -F -j prints format table then JSON (or JSON lines); find the JSON object line
    let json_line = stdout
        .lines()
        .rev()
        .find(|l| l.trim_start().starts_with('{'))
        .ok_or_else(|| "Invalid URL or video not found".to_string())?;

    let v: Value = serde_json::from_str(json_line)
        .map_err(|_| "Invalid URL or video not found".to_string())?;

    let title = v["title"].as_str().unwrap_or("YouTube Video").to_string();
    let channel = v["channel"]
        .as_str()
        .or_else(|| v["uploader"].as_str())
        .unwrap_or("-")
        .to_string();
    let duration = format_duration(v["duration"].as_f64());

    // Prefer highest-resolution JPEG/PNG thumbnail over WebP if available
    let thumbnail_url = v["thumbnails"]
        .as_array()
        .and_then(|arr| {
            arr.iter()
                .rev()
                .filter_map(|t| t["url"].as_str())
                .find(|u| {
                    let clean = u.split('?').next().unwrap_or(u).to_lowercase();
                    clean.ends_with(".jpg") || clean.ends_with(".jpeg") || clean.ends_with(".png")
                })
                .or_else(|| arr.last().and_then(|t| t["url"].as_str()))
        })
        .or_else(|| v["thumbnail"].as_str())
        .unwrap_or("")
        .to_string();

    let mut video_heights: BTreeSet<(u64, bool)> = BTreeSet::new();
    let mut audio_abrs: BTreeSet<u64> = BTreeSet::new();

    if let Some(formats) = v["formats"].as_array() {
        for f in formats {
            let vcodec = f["vcodec"].as_str().unwrap_or("none");
            let acodec = f["acodec"].as_str().unwrap_or("none");
            if vcodec != "none" {
                if let Some(h) = f["height"].as_u64() {
                    let dyn_range = f["dynamic_range"].as_str().unwrap_or("SDR");
                    let is_hdr = dyn_range.contains("HDR") || dyn_range.contains("HLG") || dyn_range.contains("PQ");
                    video_heights.insert((h, is_hdr));
                }
            }
            if acodec != "none" && vcodec == "none" {
                if let Some(abr) = f["abr"].as_f64() {
                    audio_abrs.insert(abr.round() as u64);
                }
            }
        }
    }

    let mut video_qualities = vec!["Best Quality".to_string()];
    for (h, is_hdr) in video_heights.into_iter().rev() {
        let label = match h {
            2160 => "2160p (4K)".to_string(),
            1440 => "1440p (2K)".to_string(),
            _ => format!("{h}p"),
        };
        if is_hdr {
            video_qualities.push(format!("{label} HDR"));
        } else {
            video_qualities.push(label);
        }
    }

    let mut audio_qualities = vec!["Best Quality".to_string()];
    for abr in audio_abrs.into_iter().rev() {
        if abr > 0 {
            audio_qualities.push(format!("{abr} kbps"));
        }
    }

    Ok(YouTubeProbeResult {
        url: url.to_string(),
        title,
        channel,
        duration,
        thumbnail_url,
        video_qualities,
        audio_qualities,
    })
}

/// Builds `yt-dlp` arguments using `--ffmpeg-location`, video codec selection, and cookie settings.
pub fn build_ytdlp_download_args(
    url: &str,
    dest_path: &str,
    cfg: &OutputEncodingConfig,
    quality: &str,
    app_settings: &AppSettingsConfig,
) -> Vec<String> {
    let mut args = settings::ytdlp_cookie_args(app_settings);
    let ext = cfg.output_format.as_str();

    if cfg.media_kind == "Audio" {
        args.extend(["-f".to_string(), "bestaudio/best".to_string()]);
        args.extend([
            "-x".to_string(),
            "--audio-format".to_string(),
            if ext == "webm" { "opus" } else { "m4a" }.to_string(),
        ]);
    } else {
        let height: String = if quality == "Best Quality" || quality.is_empty() {
            String::new()
        } else {
            quality.chars().take_while(|c| c.is_ascii_digit()).collect()
        };
        let h_filter = if height.is_empty() {
            String::new()
        } else {
            format!("[height<={height}]")
        };

        let enc = cfg.video_encoder.to_ascii_lowercase();
        let (selector, sort_codec): (String, Option<&str>) = if enc.contains("h.264") || enc.contains("avc") {
            let sel = if h_filter.is_empty() {
                "bv*[vcodec^=avc1]+ba[ext=m4a]/b[vcodec^=avc1]".to_string()
            } else {
                format!(
                    "bv*{h_filter}[vcodec^=avc1]+ba[ext=m4a]/b{h_filter}[vcodec^=avc1]/bv*[vcodec^=avc1]+ba[ext=m4a]/b[vcodec^=avc1]"
                )
            };
            (sel, None)
        } else if enc.contains("vp9") {
            let sel = if h_filter.is_empty() {
                "bv*[vcodec^=vp9]+ba/bv*+ba/b".to_string()
            } else {
                format!("bv*{h_filter}[vcodec^=vp9]+ba/bv*{h_filter}+ba/b{h_filter}/b")
            };
            (sel, Some("vcodec:vp9"))
        } else if enc.contains("av1") || enc.contains("av01") {
            let sel = if h_filter.is_empty() {
                "bv*[vcodec^=av01]+ba/bv*+ba/b".to_string()
            } else {
                format!("bv*{h_filter}[vcodec^=av01]+ba/bv*{h_filter}+ba/b{h_filter}/b")
            };
            (sel, Some("vcodec:av01"))
        } else if enc.contains("h.265") || enc.contains("hevc") {
            let sel = if h_filter.is_empty() {
                "bv*[vcodec^=hev1]+ba/bv*[vcodec^=hvc1]+ba/bv*+ba/b".to_string()
            } else {
                format!(
                    "bv*{h_filter}[vcodec^=hev1]+ba/bv*{h_filter}[vcodec^=hvc1]+ba/bv*{h_filter}+ba/b{h_filter}/b"
                )
            };
            (sel, Some("vcodec:h265"))
        } else if h_filter.is_empty() {
            let sel = if ext == "mp4" {
                "bestvideo[ext=mp4]+bestaudio[ext=m4a]/best[ext=mp4]/best"
            } else {
                "bestvideo[ext=webm]+bestaudio[ext=webm]/best[ext=webm]/best"
            };
            (sel.to_string(), None)
        } else {
            (
                format!("bestvideo{h_filter}+bestaudio/best{h_filter}/best"),
                None,
            )
        };

        if let Some(sort) = sort_codec {
            args.extend(["-S".to_string(), sort.to_string()]);
        }
        args.extend([
            "-f".to_string(),
            selector,
            "--merge-output-format".to_string(),
            ext.to_string(),
        ]);
    }

    let ffmpeg_loc = settings::resolve_ffmpeg_location_for_ytdlp(app_settings);
    args.push(format!("--ffmpeg-location={ffmpeg_loc}"));
    args.extend([
        "--newline".to_string(),
        "-o".to_string(),
        dest_path.to_string(),
        url.to_string(),
    ]);
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_settings() -> AppSettingsConfig {
        AppSettingsConfig {
            language: "English (en)".into(),
            output_same_as_source: true,
            custom_output_dir: "".into(),
            karaoke_lr_prefix: "_(Karaoke_LR)".into(),
            vocal_stem_prefix: "_(Vocals)".into(),
            instrumental_stem_prefix: "_(Instrumental)".into(),
            default_prefix: "".into(),
            ffmpeg_mode: "External (Custom Path)".into(),
            ffmpeg_path: "ffmpeg".into(),
            ytdlp_mode: "System".into(),
            ytdlp_path: "yt-dlp".into(),
            ytdlp_cookies_from: "None".into(),
            ytdlp_cookies_value: "".into(),
            ytdlp_browser_profile: "".into(),
            enable_vocal_remover: false,
            current_vram_mb: 0,
            vocal_remover_engine: "MDX-NET (Fast)".into(),
            separation_machine: "Local".into(),
            separation_mode: "GPU".into(),
            separation_model: "".into(),
            separation_segment_size: 128,
            audio_separator_path: "".into(),
            separation_server_host: "".into(),
            separation_server_port: "".into(),
            separation_server_token: "".into(),
            enable_mcp_server: false,
            enable_debugging: false,
        }
    }

    #[test]
    fn sanitize_filename_replaces_invalid_os_chars() {
        assert_eq!(
            sanitize_filename("Song: Best / Hit? *2026* | <HD>"),
            "Song_ Best _ Hit_ _2026_ _ _HD_"
        );
    }

    #[test]
    fn ytdlp_args_select_requested_video_codec() {
        let app_settings = test_settings();
        let mut cfg = default_youtube_config("https://youtu.be/test", "Test", &app_settings);

        cfg.video_encoder = "H.264 (x264)".into();
        let h264_args = build_ytdlp_download_args("https://youtu.be/test", "out.mp4", &cfg, "Best Quality", &app_settings);
        assert!(h264_args.contains(&"bv*[vcodec^=avc1]+ba[ext=m4a]/b[vcodec^=avc1]".to_string()));

        cfg.video_encoder = "VP9".into();
        let vp9_args = build_ytdlp_download_args("https://youtu.be/test", "out.mp4", &cfg, "Best Quality", &app_settings);
        assert!(vp9_args.contains(&"-S".to_string()));
        assert!(vp9_args.contains(&"vcodec:vp9".to_string()));
        assert!(vp9_args.contains(&"bv*[vcodec^=vp9]+ba/bv*+ba/b".to_string()));

        cfg.video_encoder = "H.265 (HEVC)".into();
        let hevc_args = build_ytdlp_download_args("https://youtu.be/test", "out.mp4", &cfg, "Best Quality", &app_settings);
        assert!(hevc_args.contains(&"vcodec:h265".to_string()));
        assert!(hevc_args.contains(&"bv*[vcodec^=hev1]+ba/bv*[vcodec^=hvc1]+ba/bv*+ba/b".to_string()));

        cfg.video_encoder = "AV1".into();
        let av1_args = build_ytdlp_download_args("https://youtu.be/test", "out.mp4", &cfg, "1080p", &app_settings);
        assert!(av1_args.contains(&"vcodec:av01".to_string()));
        assert!(av1_args.contains(&"bv*[height<=1080][vcodec^=av01]+ba/bv*[height<=1080]+ba/b[height<=1080]/b".to_string()));
    }
}
