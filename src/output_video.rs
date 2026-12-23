/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! Video encoding configuration defaults, container/codec compatibility matrix,
//! aspect-ratio resolution remapping, and FFmpeg video argument generation.

use crate::output_audio;
use crate::OutputEncodingConfig;

/// Builds a default [`OutputEncodingConfig`] for video conversion (`mp4`, H.264, audio passthrough).
pub fn default_video_config(source_path: &str, default_hw: &str) -> OutputEncodingConfig {
    OutputEncodingConfig {
        source_path: source_path.into(),
        destination_path: "".into(),
        media_kind: "Video".into(),
        output_format: "mp4".into(),
        video_encoder: "H.264 (x264)".into(),
        hw_accel: default_hw.into(),
        color_space: "Auto (Follow Source)".into(),
        audio_encoder: "Passthrough / Copy".into(),
        audio_passthrough: "None".into(),
        video_bitrate_auto: true,
        video_bitrate_kbps: "5000".into(),
        resolution: "Auto (Follow Source)".into(),
        aspect_ratio: "Auto".into(),
        custom_width: "".into(),
        custom_height: "".into(),
        fps: "Auto (Follow Source)".into(),
        audio_bitrate_auto: true,
        audio_bitrate_kbps: "192".into(),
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
    }
}

/// Returns compatible Video Encoders for a given container format (always includes Passthrough / Copy).
pub fn video_encoders_for_format(fmt: &str) -> Vec<&'static str> {
    match fmt {
        "mpg" => vec![
            "Passthrough / Copy",
            "DVD-NTSC (ntsc-dvd)",
            "DVD-PAL (pal-dvd)",
            "SVCD-NTSC (ntsc-svcd)",
            "SVCD-PAL (pal-svcd)",
            "VCD-NTSC (ntsc-vcd)",
            "VCD-PAL (pal-vcd)",
            "MPEG-2",
            "MPEG-1",
        ],
        "vob" => vec![
            "Passthrough / Copy",
            "DVD-NTSC (ntsc-dvd)",
            "DVD-PAL (pal-dvd)",
            "MPEG-2",
            "MPEG-1",
        ],
        "mp4" | "m4v" => vec![
            "Passthrough / Copy",
            "H.264 (x264)",
            "H.265 (HEVC)",
            "AV1",
            "MPEG-4",
            "MPEG-2",
            "MPEG-1",
        ],
        "mov" => vec![
            "Passthrough / Copy",
            "H.264 (x264)",
            "H.265 (HEVC)",
            "AV1",
            "MPEG-4",
            "MPEG-2",
            "ProRes",
            "MJPEG",
        ],
        "mkv" => vec![
            "Passthrough / Copy",
            "H.264 (x264)",
            "H.265 (HEVC)",
            "AV1",
            "VP9",
            "VP8",
            "MPEG-4",
            "MPEG-2",
            "MPEG-1",
            "Theora",
        ],
        "webm" => vec!["Passthrough / Copy", "VP9", "VP8", "AV1"],
        "avi" => vec![
            "Passthrough / Copy",
            "Xvid / MPEG-4",
            "DivX (MPEG-4)",
            "H.264 (x264)",
            "MPEG-2",
            "MPEG-1",
            "MJPEG",
            "WMV2",
        ],
        "wmv" => vec!["Passthrough / Copy", "WMV2", "WMV1"],
        "3gp" => vec!["Passthrough / Copy", "H.263", "MPEG-4", "H.264 (x264)"],
        "flv" => vec!["Passthrough / Copy", "H.264 (x264)", "FLV1 (Sorenson Spark)"],
        "ts" | "mts" => vec!["Passthrough / Copy", "H.264 (x264)", "H.265 (HEVC)", "MPEG-2"],
        "ogv" => vec!["Passthrough / Copy", "Theora", "VP8"],
        "rmvb" => vec!["Passthrough / Copy", "RV20", "RV10"],
        _ => vec!["Passthrough / Copy", "H.264 (x264)", "H.265 (HEVC)", "MPEG-4"],
    }
}

/// Returns compatible Audio Encoders for a given video/audio container format.
pub fn audio_encoders_for_format(fmt: &str) -> Vec<&'static str> {
    match fmt {
        "mpg" | "vob" => vec!["Passthrough / Copy", "MP2", "AC3", "MP3"],
        "mp4" | "m4v" => vec!["Passthrough / Copy", "AAC / HE-AAC", "MP3", "AC3", "E-AC3", "Opus", "FLAC", "ALAC"],
        "mov" => vec!["Passthrough / Copy", "AAC / HE-AAC", "PCM / WAV", "ALAC", "MP3", "AC3"],
        "mkv" => vec!["Passthrough / Copy", "AAC / HE-AAC", "Opus", "FLAC", "AC3", "E-AC3", "MP3", "Vorbis", "PCM / WAV"],
        "webm" => vec!["Passthrough / Copy", "Opus", "Vorbis"],
        "avi" => vec!["Passthrough / Copy", "MP3", "AC3", "PCM / WAV"],
        "wmv" => vec!["Passthrough / Copy", "WMAv2", "WMAv1", "MP3"],
        "3gp" => vec!["Passthrough / Copy", "AAC / HE-AAC", "AMR"],
        "flv" => vec!["Passthrough / Copy", "AAC / HE-AAC", "MP3"],
        "ts" | "mts" => vec!["Passthrough / Copy", "AAC / HE-AAC", "AC3", "E-AC3", "MP2", "MP3"],
        "ogv" => vec!["Passthrough / Copy", "Vorbis", "Opus", "FLAC"],
        "rmvb" => vec!["Passthrough / Copy", "AAC / HE-AAC", "AC3"],
        // Audio-only formats when Media Category == "Audio" (no Passthrough / Copy)
        "mp3" => vec!["MP3"],
        "m4a" | "aac" => vec!["AAC / HE-AAC", "ALAC"],
        "wav" => vec!["PCM / WAV"],
        "flac" => vec!["FLAC"],
        "ogg" => vec!["Vorbis", "Opus", "FLAC"],
        "opus" => vec!["Opus"],
        "ac3" => vec!["AC3"],
        "amr" => vec!["AMR"],
        _ => vec!["AAC / HE-AAC", "MP3", "Opus"],
    }
}

pub fn mpeg_resolution_for_encoder(encoder: &str) -> &'static str {
    if encoder.contains("ntsc-dvd") {
        "720x480 (NTSC DVD)"
    } else if encoder.contains("pal-dvd") {
        "720x576 (PAL DVD)"
    } else if encoder.contains("ntsc-svcd") {
        "480x480 (NTSC SVCD)"
    } else if encoder.contains("pal-svcd") {
        "480x576 (PAL SVCD)"
    } else if encoder.contains("ntsc-vcd") {
        "352x240 (NTSC VCD)"
    } else if encoder.contains("pal-vcd") {
        "352x288 (PAL VCD)"
    } else {
        "720x480 (NTSC DVD)"
    }
}

pub fn is_mpeg_standard_encoder(encoder: &str) -> bool {
    encoder.contains("dvd") || encoder.contains("svcd") || encoder.contains("vcd")
}

pub fn is_dvd_encoder(encoder: &str) -> bool {
    encoder.contains("dvd")
}

/// Returns `true` if `format` and `encoder` support hardware-accelerated encoding.
pub fn supports_hw_accel(format: &str, encoder: &str) -> bool {
    if format == "mpg" || format == "vob" || encoder == "Passthrough / Copy" {
        return false;
    }
    matches!(encoder, "H.264 (x264)" | "H.265 (HEVC)" | "AV1")
}

/// Returns `true` if custom Color Space selection is supported for `format` + `encoder`.
pub fn supports_color_space(format: &str, encoder: &str) -> bool {
    if encoder == "Passthrough / Copy" || is_mpeg_standard_encoder(encoder) {
        return false;
    }
    let modern_container = matches!(
        format,
        "mp4" | "mov" | "mkv" | "webm" | "ts" | "mts" | "m4v"
    );
    let modern_codec = matches!(
        encoder,
        "H.264 (x264)" | "H.265 (HEVC)" | "AV1" | "VP9" | "ProRes"
    );
    modern_container && modern_codec
}

/// Enforces container/codec compatibility rules (MPEG standards, HW accel fallback, Color Space lock).
pub fn apply_format_compatibility(cfg: &mut OutputEncodingConfig, default_hw: &str) {
    let valid_v = video_encoders_for_format(cfg.output_format.as_str());
    if !valid_v.contains(&cfg.video_encoder.as_str()) {
        let default_v = valid_v
            .iter()
            .copied()
            .find(|e| *e != "Passthrough / Copy")
            .unwrap_or("Passthrough / Copy");
        cfg.video_encoder = default_v.into();
    }

    if (cfg.output_format == "mpg" || cfg.output_format == "vob")
        && is_mpeg_standard_encoder(cfg.video_encoder.as_str())
    {
        cfg.resolution = mpeg_resolution_for_encoder(cfg.video_encoder.as_str()).into();
        cfg.audio_passthrough = "None".into();
        if !is_dvd_encoder(cfg.video_encoder.as_str()) {
            cfg.aspect_ratio = "Auto".into();
        }
    } else if cfg.resolution.contains("DVD")
        || cfg.resolution.contains("SVCD")
        || cfg.resolution.contains("VCD")
    {
        cfg.resolution = "Auto (Follow Source)".into();
    }

    if !supports_hw_accel(cfg.output_format.as_str(), cfg.video_encoder.as_str()) {
        cfg.hw_accel = "None (Software only)".into();
    } else if cfg.hw_accel == "None (Software only)" && default_hw != "None (Software only)" {
        cfg.hw_accel = default_hw.into();
    }

    if !supports_color_space(cfg.output_format.as_str(), cfg.video_encoder.as_str()) {
        cfg.color_space = "Auto (Follow Source)".into();
    }

    let valid_a = audio_encoders_for_format(cfg.output_format.as_str());
    if !valid_a.contains(&cfg.audio_encoder.as_str()) {
        if let Some(first_a) = valid_a.first() {
            cfg.audio_encoder = (*first_a).into();
        }
    }
}

/// Remaps resolution presets (e.g. `1080p`) to match the selected `aspect_ratio` (`4:3`, `16:10`, `16:9`).
pub fn remap_resolution_for_aspect_ratio(current_res: &str, aspect_ratio: &str) -> &'static str {
    if current_res == "Custom" || current_res == "Auto (Follow Source)" {
        return match current_res {
            "Custom" => "Custom",
            _ => "Auto (Follow Source)",
        };
    }

    match aspect_ratio {
        "4:3" => {
            if current_res.starts_with("4K") {
                "4K (2880x2160)"
            } else if current_res.starts_with("2K") {
                "2K (1920x1440)"
            } else if current_res.starts_with("1080p") {
                "1080p (1440x1080)"
            } else if current_res.starts_with("720p") {
                "720p (960x720)"
            } else if current_res.starts_with("480p") {
                "480p (640x480)"
            } else if current_res.starts_with("360p") {
                "360p (480x360)"
            } else if current_res.starts_with("240p") {
                "240p (320x240)"
            } else {
                "Auto (Follow Source)"
            }
        }
        "16:10" => {
            if current_res.starts_with("4K") {
                "4K (3840x2400)"
            } else if current_res.starts_with("2K") {
                "2K (2560x1600)"
            } else if current_res.starts_with("1080p") {
                "1080p (1920x1200)"
            } else if current_res.starts_with("720p") {
                "720p (1280x800)"
            } else if current_res.starts_with("480p") {
                "480p (768x480)"
            } else if current_res.starts_with("360p") {
                "360p (576x360)"
            } else if current_res.starts_with("240p") {
                "240p (384x240)"
            } else {
                "Auto (Follow Source)"
            }
        }
        _ => {
            if current_res.starts_with("4K DCI") {
                "4K DCI (4096x2160)"
            } else if current_res.starts_with("4K") {
                "4K (3840x2160)"
            } else if current_res.starts_with("2K") {
                "2K (2560x1440)"
            } else if current_res.starts_with("1080p") {
                "1080p (1920x1080)"
            } else if current_res.starts_with("720p") {
                "720p (1280x720)"
            } else if current_res.starts_with("480p") {
                "480p (854x480)"
            } else if current_res.starts_with("360p") {
                "360p (640x360)"
            } else if current_res.starts_with("240p") {
                "240p (426x240)"
            } else {
                "Auto (Follow Source)"
            }
        }
    }
}

/// Maps a UI video encoder label and hardware-accel selection to an FFmpeg `-c:v` codec name.
fn resolve_video_encoder(codec: &str, hw_accel: &str) -> &'static str {
    let is_nvenc = hw_accel.contains("NVENC");
    let is_qsv = hw_accel.contains("Quick Sync");
    let is_amf = hw_accel.contains("AMF");
    let is_vt = hw_accel.contains("VideoToolbox");

    match codec {
        "Passthrough / Copy" => "copy",
        "H.265 (HEVC)" => {
            if is_nvenc {
                "hevc_nvenc"
            } else if is_qsv {
                "hevc_qsv"
            } else if is_amf {
                "hevc_amf"
            } else if is_vt {
                "hevc_videotoolbox"
            } else {
                "libx265"
            }
        }
        "AV1" => {
            if is_nvenc {
                "av1_nvenc"
            } else if is_qsv {
                "av1_qsv"
            } else if is_amf {
                "av1_amf"
            } else {
                "libaom-av1"
            }
        }
        "MPEG-1" => "mpeg1video",
        "MPEG-2" => "mpeg2video",
        "MPEG-4" | "DivX (MPEG-4)" => "mpeg4",
        "Xvid / MPEG-4" => "libxvid",
        "H.263" => "h263",
        "ProRes" => "prores_ks",
        "MJPEG" => "mjpeg",
        "Theora" => "libtheora",
        "WMV2" => "wmv2",
        "WMV1" => "wmv1",
        "FLV1 (Sorenson Spark)" => "flv",
        "RV20" => "rv20",
        "RV10" => "rv10",
        "VP8" => "libvpx",
        "VP9" => "libvpx-vp9",
        _ => {
            if is_nvenc {
                "h264_nvenc"
            } else if is_qsv {
                "h264_qsv"
            } else if is_amf {
                "h264_amf"
            } else if is_vt {
                "h264_videotoolbox"
            } else {
                "libx264"
            }
        }
    }
}

/// Extracts `(width, height)` strings from either `"Custom"` inputs or `"1080p (1920x1080)"`-style labels.
fn parse_dimensions(resolution: &str, custom_w: &str, custom_h: &str) -> Option<(String, String)> {
    if resolution == "Custom" {
        let w = custom_w.trim();
        let h = custom_h.trim();
        if !w.is_empty() && !h.is_empty() {
            return Some((w.to_string(), h.to_string()));
        }
        return None;
    }

    for token in resolution.split(|c: char| c == '(' || c == ')' || c.is_whitespace()) {
        if let Some((w, h)) = token.split_once('x') {
            if w.chars().all(|c| c.is_ascii_digit())
                && h.chars().all(|c| c.is_ascii_digit())
                && !w.is_empty()
                && !h.is_empty()
            {
                return Some((w.to_string(), h.to_string()));
            }
        }
    }
    None
}

/// Builds the full FFmpeg CLI argument list for video (or audio-extracted-from-video) transcoding.
pub fn build_video_ffmpeg_args(
    source: &str,
    output: &str,
    cfg: &OutputEncodingConfig,
) -> Vec<String> {
    if cfg.media_kind == "Audio" {
        return output_audio::build_audio_ffmpeg_args(source, output, cfg);
    }

    let mut args = vec!["-y".to_string(), "-i".to_string(), source.to_string()];

    if cfg.video_encoder == "Passthrough / Copy" {
        args.extend(["-c:v".to_string(), "copy".to_string()]);
        output_audio::append_audio_args(&mut args, cfg);
        args.push(output.to_string());
        return args;
    }

    if (cfg.output_format == "mpg" || cfg.output_format == "vob")
        && is_mpeg_standard_encoder(cfg.video_encoder.as_str())
    {
        let (target, canvas_w, canvas_h, target_w, target_h) =
            if cfg.video_encoder.contains("pal-dvd") {
                ("pal-dvd", 768, 576, 720, 576)
            } else if cfg.video_encoder.contains("ntsc-svcd") {
                ("ntsc-svcd", 640, 480, 480, 480)
            } else if cfg.video_encoder.contains("pal-svcd") {
                ("pal-svcd", 768, 576, 480, 576)
            } else if cfg.video_encoder.contains("ntsc-vcd") {
                ("ntsc-vcd", 352, 264, 352, 240)
            } else if cfg.video_encoder.contains("pal-vcd") {
                ("pal-vcd", 384, 288, 352, 288)
            } else {
                ("ntsc-dvd", 720, 540, 720, 480)
            };
        args.extend(["-target".to_string(), target.to_string()]);
        let is_dvd = is_dvd_encoder(cfg.video_encoder.as_str());
        if is_dvd {
            if cfg.aspect_ratio.contains("16:9") {
                args.extend(["-aspect".to_string(), "16:9".to_string()]);
            } else if cfg.aspect_ratio == "4:3" {
                args.extend(["-aspect".to_string(), "4:3".to_string()]);
                args.extend([
                    "-vf".to_string(),
                    format!(
                        "scale={canvas_w}:{canvas_h}:force_original_aspect_ratio=decrease,pad={canvas_w}:{canvas_h}:(ow-iw)/2:(oh-ih)/2:black,scale={target_w}:{target_h},setdar=4/3"
                    ),
                ]);
            }
        } else {
            // SVCD and VCD only support 4:3; letterbox/pillarbox on a 4:3 square-pixel canvas first
            // so non-4:3 sources are not stretched to fill the anamorphic target frame.
            args.extend([
                "-vf".to_string(),
                format!(
                    "scale={canvas_w}:{canvas_h}:force_original_aspect_ratio=decrease,pad={canvas_w}:{canvas_h}:(ow-iw)/2:(oh-ih)/2:black,scale={target_w}:{target_h},setdar=4/3"
                ),
            ]);
        }
        args.push(output.to_string());
        return args;
    }

    let vcodec = resolve_video_encoder(cfg.video_encoder.as_str(), cfg.hw_accel.as_str());
    args.extend(["-c:v".to_string(), vcodec.to_string()]);

    if !cfg.video_bitrate_auto && !cfg.video_bitrate_kbps.trim().is_empty() {
        args.extend([
            "-b:v".to_string(),
            format!("{}k", cfg.video_bitrate_kbps.trim()),
        ]);
    }

    if let Some((w, h)) = parse_dimensions(
        cfg.resolution.as_str(),
        cfg.custom_width.as_str(),
        cfg.custom_height.as_str(),
    ) {
        if cfg.resolution != "Custom" && cfg.aspect_ratio != "Auto" {
            args.extend([
                "-vf".to_string(),
                format!("scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:black"),
            ]);
        } else {
            args.extend(["-vf".to_string(), format!("scale={w}:{h}")]);
        }
    } else if cfg.aspect_ratio == "4:3" {
        args.extend([
            "-vf".to_string(),
            "pad=ih*4/3:ih:(ow-iw)/2:(oh-ih)/2:black".to_string(),
        ]);
    } else if cfg.aspect_ratio == "16:10" {
        args.extend([
            "-vf".to_string(),
            "pad=iw:iw*10/16:(ow-iw)/2:(oh-ih)/2:black".to_string(),
        ]);
    } else if cfg.aspect_ratio == "Widescreen (16:9)" {
        args.extend([
            "-vf".to_string(),
            "pad=iw:iw*9/16:(ow-iw)/2:(oh-ih)/2:black".to_string(),
        ]);
    }

    if cfg.fps != "Auto (Follow Source)" && !cfg.fps.trim().is_empty() {
        args.extend(["-r".to_string(), cfg.fps.to_string()]);
    }

    output_audio::append_audio_args(&mut args, cfg);
    args.push(output.to_string());
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aspect_ratio_16_10_maps_resolutions() {
        assert_eq!(
            remap_resolution_for_aspect_ratio("2K (2560x1440)", "16:10"),
            "2K (2560x1600)"
        );
        assert_eq!(
            remap_resolution_for_aspect_ratio("1080p (1920x1080)", "16:10"),
            "1080p (1920x1200)"
        );
    }

    #[test]
    fn video_passthrough_uses_copy() {
        let mut cfg = default_video_config("in.mp4", "None (Software only)");
        cfg.video_encoder = "Passthrough / Copy".into();
        let args = build_video_ffmpeg_args("in.mp4", "out.mp4", &cfg);
        assert!(args.windows(2).any(|w| w == ["-c:v", "copy"]));
    }

    #[test]
    fn format_compatibility_filters_codecs() {
        let mut cfg = default_video_config("in.mp4", "NVIDIA NVENC");
        cfg.output_format = "webm".into();
        apply_format_compatibility(&mut cfg, "NVIDIA NVENC");
        assert_eq!(cfg.video_encoder.as_str(), "VP9");
        assert_eq!(cfg.audio_encoder.as_str(), "Passthrough / Copy");
        assert_eq!(cfg.hw_accel.as_str(), "None (Software only)");
    }

    #[test]
    fn mpg_locks_color_space_and_hw_accel() {
        let mut cfg = default_video_config("in.mp4", "NVIDIA NVENC");
        cfg.output_format = "mpg".into();
        cfg.color_space = "Rec. 2020".into();
        apply_format_compatibility(&mut cfg, "NVIDIA NVENC");
        assert_eq!(cfg.hw_accel.as_str(), "None (Software only)");
        assert_eq!(cfg.color_space.as_str(), "Auto (Follow Source)");
    }

    #[test]
    fn mpg_disc_targets_add_4_3_letterbox_filter() {
        let mut cfg = default_video_config("in.mp4", "None (Software only)");
        cfg.output_format = "mpg".into();

        // DVD-NTSC 4:3 -> 720x540 square-pixel 4:3 canvas padded, then scaled to 720x480 with DAR 4:3
        cfg.video_encoder = "DVD-NTSC (ntsc-dvd)".into();
        cfg.aspect_ratio = "4:3".into();
        let args = build_video_ffmpeg_args("in.mp4", "out.mpg", &cfg);
        assert!(args.windows(2).any(|w| w == ["-target", "ntsc-dvd"]));
        assert!(args.windows(2).any(|w| w == ["-aspect", "4:3"]));
        assert!(args.contains(&"scale=720:540:force_original_aspect_ratio=decrease,pad=720:540:(ow-iw)/2:(oh-ih)/2:black,scale=720:480,setdar=4/3".to_string()));

        // SVCD-PAL Auto -> 768x576 canvas padded, then scaled to 480x576 with DAR 4:3
        cfg.video_encoder = "SVCD-PAL (pal-svcd)".into();
        cfg.aspect_ratio = "Auto".into();
        let svcd_args = build_video_ffmpeg_args("in.mp4", "out.mpg", &cfg);
        assert!(svcd_args.windows(2).any(|w| w == ["-target", "pal-svcd"]));
        assert!(svcd_args.contains(&"scale=768:576:force_original_aspect_ratio=decrease,pad=768:576:(ow-iw)/2:(oh-ih)/2:black,scale=480:576,setdar=4/3".to_string()));

        // DVD-NTSC 16:9 -> keeps -aspect 16:9 without 4:3 letterbox filter
        cfg.video_encoder = "DVD-NTSC (ntsc-dvd)".into();
        cfg.aspect_ratio = "Widescreen (16:9)".into();
        let wide_args = build_video_ffmpeg_args("in.mp4", "out.mpg", &cfg);
        assert!(wide_args.windows(2).any(|w| w == ["-aspect", "16:9"]));
        assert!(!wide_args.contains(&"-vf".to_string()));
    }
}
