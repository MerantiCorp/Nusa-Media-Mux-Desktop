/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! Audio encoding configuration defaults and FFmpeg audio codec/bitrate/sampling-rate argument builder.

use crate::OutputEncodingConfig;

/// Builds a default [`OutputEncodingConfig`] for standalone audio conversion (`mp3`, 192 kbps).
pub fn default_audio_config(source_path: &str, default_hw: &str) -> OutputEncodingConfig {
    OutputEncodingConfig {
        source_path: source_path.into(),
        destination_path: "".into(),
        media_kind: "Audio".into(),
        output_format: "mp3".into(),
        video_encoder: "".into(),
        hw_accel: default_hw.into(),
        color_space: "Auto (Follow Source)".into(),
        audio_encoder: "MP3".into(),
        audio_passthrough: "None".into(),
        video_bitrate_auto: true,
        video_bitrate_kbps: "".into(),
        resolution: "Auto (Follow Source)".into(),
        aspect_ratio: "Auto".into(),
        custom_width: "".into(),
        custom_height: "".into(),
        fps: "".into(),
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

/// Appends `-c:a`, `-b:a`, and `-ar` flags to `args` according to [`OutputEncodingConfig`].
pub fn append_audio_args(args: &mut Vec<String>, cfg: &OutputEncodingConfig) {
    if cfg.audio_encoder == "Passthrough / Copy" || cfg.audio_passthrough != "None" {
        args.extend(["-c:a".to_string(), "copy".to_string()]);
        return;
    }

    let acodec = match cfg.audio_encoder.as_str() {
        "MP3" => "libmp3lame",
        "WAV" | "PCM / WAV" => "pcm_s16le",
        "FLAC" => "flac",
        "ALAC" => "alac",
        "AC3" => "ac3",
        "E-AC3" => "eac3",
        "MP2" => "mp2",
        "Opus" => "libopus",
        "Vorbis" => "libvorbis",
        "AMR" => "libopencore_amrnb",
        "WMAv2" => "wmav2",
        "WMAv1" => "wmav1",
        _ => "aac",
    };
    args.extend(["-c:a".to_string(), acodec.to_string()]);

    if !cfg.audio_bitrate_auto && !cfg.audio_bitrate_kbps.trim().is_empty() {
        args.extend([
            "-b:a".to_string(),
            format!("{}k", cfg.audio_bitrate_kbps.trim()),
        ]);
    }
    if cfg.sampling_rate != "Auto (Follow Source)" {
        if let Some(hz) = cfg.sampling_rate.split_whitespace().next() {
            if !hz.is_empty() {
                args.extend(["-ar".to_string(), hz.to_string()]);
            }
        }
    }
}

/// Builds the complete FFmpeg CLI argument list for an audio-only transcode.
pub fn build_audio_ffmpeg_args(
    source: &str,
    output: &str,
    cfg: &OutputEncodingConfig,
) -> Vec<String> {
    let mut args = vec![
        "-y".to_string(),
        "-i".to_string(),
        source.to_string(),
        "-vn".to_string(),
    ];
    append_audio_args(&mut args, cfg);
    args.push(output.to_string());
    args
}
