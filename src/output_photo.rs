/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! Photo encoding configuration defaults and FFmpeg CLI argument builder.

use crate::OutputEncodingConfig;

/// Builds a default [`OutputEncodingConfig`] for image/photo conversion (`jpg`, auto resolution),
/// automatically setting `hdr` to `"Yes"` when the source photo contains HDR / GainMap metadata.
pub fn default_photo_config(source_path: &str, default_hw: &str) -> OutputEncodingConfig {
    let hdr_val = if crate::exif::detect_image_hdr(source_path) {
        "Yes"
    } else {
        "No"
    };
    OutputEncodingConfig {
        source_path: source_path.into(),
        destination_path: "".into(),
        media_kind: "Photo".into(),
        output_format: "jpg".into(),
        video_encoder: "".into(),
        hw_accel: default_hw.into(),
        color_space: "Auto (Follow Source)".into(),
        audio_encoder: "".into(),
        audio_passthrough: "None".into(),
        video_bitrate_auto: true,
        video_bitrate_kbps: "".into(),
        resolution: "Auto (Follow Source)".into(),
        aspect_ratio: "Auto".into(),
        custom_width: "".into(),
        custom_height: "".into(),
        fps: "".into(),
        audio_bitrate_auto: true,
        audio_bitrate_kbps: "".into(),
        sampling_rate: "".into(),
        stem_vocal_instrument: false,
        karaoke_lr_channel: false,
        dpi: "".into(),
        bit_depth: "".into(),
        hdr: hdr_val.into(),
        photo_quality_mode: "Auto (Follow Source)".into(),
        photo_quality: 80,
        photo_lossless: false,
        repair_timestamps: false,
    }
}

/// Translates photo [`OutputEncodingConfig`] options into FFmpeg CLI arguments
/// (WebP `libwebp` / `libwebp_anim`, white background compositing for alpha-to-JPG,
/// Custom Quality `-quality` / `-q:v`, Lossless `-lossless 1`, and scaling).
pub fn build_photo_ffmpeg_args(
    source: &str,
    output: &str,
    cfg: &OutputEncodingConfig,
) -> Vec<String> {
    let mut args = vec!["-y".to_string(), "-i".to_string(), source.to_string()];

    let src_ext = std::path::Path::new(source)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let out_ext = cfg.output_format.trim().trim_start_matches('.').to_ascii_lowercase();

    let is_gif_in = src_ext == "gif";
    let is_webp_out = out_ext == "webp";
    let is_jpg_out = out_ext == "jpg" || out_ext == "jpeg";
    let may_have_alpha = matches!(
        src_ext.as_str(),
        "png" | "webp" | "gif" | "tiff" | "tif" | "heif" | "heic" | "avif" | "ico" | "tga" | "dds" | "jxl"
    );

    let scale_filter = if cfg.resolution == "Custom" {
        let w = cfg.custom_width.trim();
        let h = cfg.custom_height.trim();
        if !w.is_empty() && !h.is_empty() {
            Some(format!("scale={w}:{h}"))
        } else {
            None
        }
    } else {
        match cfg.resolution.as_str() {
            "4K (3840x2160)" => Some("scale=3840:2160".to_string()),
            "2K (2560x1440)" => Some("scale=2560:1440".to_string()),
            "1080p (1920x1080)" => Some("scale=1920:1080".to_string()),
            "720p (1280x720)" => Some("scale=1280:720".to_string()),
            _ => None,
        }
    };

    if is_jpg_out && may_have_alpha {
        // Composite transparent / alpha images onto a solid white background for JPEG output
        let fc = if let Some(ref sc) = scale_filter {
            format!(
                "[0:v]split[fg][base];[base]format=rgb24,drawbox=c=white:t=fill[bg];[bg][fg]overlay=shortest=1:format=auto,{sc},format=yuv420p"
            )
        } else {
            "[0:v]split[fg][base];[base]format=rgb24,drawbox=c=white:t=fill[bg];[bg][fg]overlay=shortest=1:format=auto,format=yuv420p".to_string()
        };
        args.extend(["-filter_complex".to_string(), fc]);
    } else if let Some(sc) = scale_filter {
        args.extend(["-vf".to_string(), sc]);
    }

    if is_webp_out {
        if is_gif_in {
            args.extend(["-c:v".to_string(), "libwebp_anim".to_string()]);
        } else {
            args.extend(["-c:v".to_string(), "libwebp".to_string(), "-frames:v".to_string(), "1".to_string()]);
        }
        if cfg.photo_lossless {
            args.extend(["-lossless".to_string(), "1".to_string()]);
        }
        if cfg.photo_quality_mode == "Custom" {
            let q = cfg.photo_quality.clamp(0, 100);
            args.extend(["-quality".to_string(), q.to_string()]);
        }
    } else {
        args.extend(["-frames:v".to_string(), "1".to_string()]);
        if cfg.photo_quality_mode == "Custom" {
            let q = cfg.photo_quality.clamp(1, 5);
            args.extend(["-q:v".to_string(), q.to_string()]);
        }
    }

    args.push(output.to_string());
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webp_and_gif_to_webp_use_expected_codecs_and_quality() {
        let mut cfg = default_photo_config("photo.png", "None");
        cfg.output_format = "webp".into();
        cfg.photo_quality_mode = "Custom".into();
        cfg.photo_quality = 85;
        cfg.photo_lossless = true;
        let args = build_photo_ffmpeg_args("photo.png", "photo.webp", &cfg);
        assert!(args.windows(2).any(|w| w == ["-c:v", "libwebp"]));
        assert!(args.windows(2).any(|w| w == ["-lossless", "1"]));
        assert!(args.windows(2).any(|w| w == ["-quality", "85"]));

        let anim_args = build_photo_ffmpeg_args("anim.gif", "anim.webp", &cfg);
        assert!(anim_args.windows(2).any(|w| w == ["-c:v", "libwebp_anim"]));
        assert!(!anim_args.iter().any(|a| a == "-frames:v"));
    }

    #[test]
    fn png_to_jpg_adds_white_background_filter_and_qv() {
        let mut cfg = default_photo_config("logo.png", "None");
        cfg.output_format = "jpg".into();
        cfg.photo_quality_mode = "Custom".into();
        cfg.photo_quality = 2;
        let args = build_photo_ffmpeg_args("logo.png", "logo.jpg", &cfg);
        assert!(args.windows(2).any(|w| {
            w[0] == "-filter_complex"
                && w[1].contains("drawbox=c=white:t=fill[bg];[bg][fg]overlay=shortest=1:format=auto,format=yuv420p")
        }));
        assert!(args.windows(2).any(|w| w == ["-q:v", "2"]));
    }
}
