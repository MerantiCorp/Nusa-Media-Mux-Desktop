/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! Image & Video EXIF, XMP, ICC, UltraHDR GainMap, MP4/MOV/MKV container metadata,
//! GPS Google Maps link builder, C2PA provenance chain parser, and AI content detector.

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::fs;
use std::path::Path;
use std::process::Command;

/// Structured EXIF, MediaInfo stream, C2PA provenance, and AI-detection report for `ExifWindow`.
#[derive(Debug, Clone, Default)]
pub struct ExifReport {
    pub file_name: String,
    pub file_path: String,
    pub file_size: String,
    pub container_format: String,
    pub hdr_info: String,
    pub recorded_date: String,
    pub encoded_date: String,
    pub mastered_date: String,
    pub recorded_location: String,
    pub writing_app: String,
    pub writing_hardware: String,
    pub camera_make: String,
    pub camera_model: String,
    pub lens: String,
    pub iso_speed: String,
    pub aperture: String,
    pub shutter_speed: String,
    pub exposure_mode: String,
    pub exposure_bias: String,
    pub focal_length: String,
    pub focal_length_35mm: String,
    pub flash: String,
    pub white_balance: String,
    pub date_taken: String,
    pub software_app: String,
    pub artist_copyright: String,
    pub has_gps: bool,
    pub gps_coordinates: String,
    pub gps_altitude: String,
    pub google_maps_url: String,
    pub ai_detected: bool,
    pub ai_status: String,
    pub ai_app_name: String,
    pub ai_evidence: String,
    pub c2pa_present: bool,
    pub c2pa_status: String,
    pub provenance_chain: String,
    pub streams_report: String,
    pub raw_summary: String,
}

/// Source-file metadata summary displayed in the Summary tab (`Media Info`).
#[derive(Debug, Clone, Default)]
pub struct SourceMediaSummary {
    pub format: String,
    pub resolution: String,
    pub aspect_ratio: String,
    pub dpi: String,
    pub bit_depth: String,
    pub hdr: String,
    pub video_encoder: String,
    pub video_bitrate: String,
    pub fps: String,
    pub color_space: String,
    pub audio_encoder: String,
    pub audio_bitrate: String,
    pub sampling_rate: String,
}

/// Probes the source media file (Photo, Audio, or Video) and returns its native metadata summary
/// for the Summary tab (`Media Info`), keeping it separate from export settings.
pub fn probe_source_media_summary(
    path_str: &str,
    media_kind: &str,
    ffmpeg_bin: Option<&str>,
) -> SourceMediaSummary {
    let path = Path::new(path_str);
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_uppercase())
        .unwrap_or_else(|| "-".to_string());

    let mut sum = SourceMediaSummary {
        format: if ext.is_empty() { "-".to_string() } else { ext.clone() },
        resolution: "-".to_string(),
        aspect_ratio: "-".to_string(),
        dpi: "-".to_string(),
        bit_depth: "-".to_string(),
        hdr: "No".to_string(),
        video_encoder: "-".to_string(),
        video_bitrate: "-".to_string(),
        fps: "-".to_string(),
        color_space: "-".to_string(),
        audio_encoder: "-".to_string(),
        audio_bitrate: "-".to_string(),
        sampling_rate: "-".to_string(),
    };

    if media_kind == "Photo" {
        if let Ok(bytes) = fs::read(path) {
            if bytes.starts_with(&[0xFF, 0xD8]) {
                sum.format = "JPEG".to_string();
                let mut exif_tiff = None;
                let mut blobs = Vec::new();
                let mut iccs = Vec::new();
                let mut has_mpf = false;
                let mut eoi = None;
                let sof = parse_jpeg_Structure(
                    &bytes,
                    &mut exif_tiff,
                    &mut blobs,
                    &mut iccs,
                    &mut has_mpf,
                    &mut eoi,
                );
                if sof.width > 0 && sof.height > 0 {
                    sum.resolution = format!("{}x{}", sof.width, sof.height);
                    sum.aspect_ratio = compute_aspect_ratio_label(sof.width, sof.height);
                }
                if sof.bit_depth > 0 {
                    sum.bit_depth = format!("{}-bit", sof.bit_depth);
                }
                if let Some(tiff) = exif_tiff {
                    if let Some(dpi) = extract_tiff_dpi(tiff) {
                        sum.dpi = dpi;
                    }
                }
            } else if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
                sum.format = "PNG".to_string();
                if let Some((w, h, bd, dpi)) = parse_png_summary_fields(&bytes) {
                    if w > 0 && h > 0 {
                        sum.resolution = format!("{w}x{h}");
                        sum.aspect_ratio = compute_aspect_ratio_label(w, h);
                    }
                    if bd > 0 {
                        sum.bit_depth = format!("{bd}-bit");
                    }
                    if let Some(d) = dpi {
                        sum.dpi = d;
                    }
                }
            } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
                sum.format = "WEBP".to_string();
            }
            if detect_hdr_in_bytes(&bytes).is_some()
                || matches!(ext.as_str(), "HDR" | "EXR")
            {
                sum.hdr = "Yes".to_string();
            }
        }
        // FFmpeg fallback if resolution/bit-depth still missing (e.g. HEIC, RAW, WebP, AVIF)
        if sum.resolution == "-" {
            if let Some(stderr) = run_ffmpeg_probe_stderr(path_str, ffmpeg_bin) {
                fill_summary_from_ffmpeg(&stderr, media_kind, &mut sum);
            }
        }
        return sum;
    }

    if let Some(stderr) = run_ffmpeg_probe_stderr(path_str, ffmpeg_bin) {
        fill_summary_from_ffmpeg(&stderr, media_kind, &mut sum);
    }
    sum
}

fn compute_aspect_ratio_label(w: u32, h: u32) -> String {
    if w == 0 || h == 0 {
        return "-".to_string();
    }
    let ratio = w as f64 / h as f64;
    let common: &[(f64, &str)] = &[
        (16.0 / 9.0, "16:9"),
        (9.0 / 16.0, "9:16"),
        (16.0 / 10.0, "16:10"),
        (4.0 / 3.0, "4:3"),
        (3.0 / 4.0, "3:4"),
        (3.0 / 2.0, "3:2"),
        (2.0 / 3.0, "2:3"),
        (1.0, "1:1"),
        (21.0 / 9.0, "21:9"),
    ];
    for &(r, label) in common {
        if (ratio - r).abs() < 0.03 {
            return label.to_string();
        }
    }
    fn gcd(mut a: u32, mut b: u32) -> u32 {
        while b != 0 {
            let t = a % b;
            a = b;
            b = t;
        }
        a.max(1)
    }
    let g = gcd(w, h);
    format!("{}:{}", w / g, h / g)
}

fn extract_tiff_dpi(tiff: &[u8]) -> Option<String> {
    if tiff.len() < 8 {
        return None;
    }
    let endian = if &tiff[0..4] == b"II\x2A\x00" {
        Endian::Little
    } else if &tiff[0..4] == b"MM\x00\x2A" {
        Endian::Big
    } else {
        return None;
    };
    let ifd0_off = endian.u32(&tiff[4..8]) as usize;
    let mut x_dpi: Option<u32> = None;
    let _ = read_ifd(tiff, ifd0_off, endian, |tag, typ, count, val_bytes, full| {
        if tag == 0x011A {
            if let Some((n, d)) = read_rational(full, typ, count, val_bytes, endian, 0) {
                if d > 0 {
                    x_dpi = Some((n as f64 / d as f64).round() as u32);
                }
            }
        }
    });
    x_dpi.filter(|&d| d > 0).map(|d| format!("{d} DPI"))
}

fn parse_png_summary_fields(bytes: &[u8]) -> Option<(u32, u32, u8, Option<String>)> {
    let mut pos = 8usize;
    let mut w = 0u32;
    let mut h = 0u32;
    let mut bd = 0u8;
    let mut dpi: Option<String> = None;
    while pos + 12 <= bytes.len() {
        let len = u32::from_be_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]])
            as usize;
        if pos + 12 + len > bytes.len() {
            break;
        }
        let ctype = &bytes[pos + 4..pos + 8];
        let data = &bytes[pos + 8..pos + 8 + len];
        if ctype == b"IHDR" && data.len() >= 9 {
            w = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
            h = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
            bd = data[8];
        } else if ctype == b"pHYs" && data.len() >= 9 && data[8] == 1 {
            let ppm_x = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
            if ppm_x > 0 {
                let d = ((ppm_x as f64) * 0.0254).round() as u32;
                if d > 0 {
                    dpi = Some(format!("{d} DPI"));
                }
            }
        } else if ctype == b"IEND" {
            break;
        }
        pos += 12 + len;
    }
    Some((w, h, bd, dpi))
}

fn run_ffmpeg_probe_stderr(path_str: &str, ffmpeg_bin: Option<&str>) -> Option<String> {
    let ff = ffmpeg_bin
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("ffmpeg");
    let mut cmd = Command::new(ff);
    cmd.args(["-hide_banner", "-i", path_str]);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    let out = cmd.output().ok()?;
    Some(String::from_utf8_lossy(&out.stderr).to_string())
}

fn fill_summary_from_ffmpeg(stderr: &str, media_kind: &str, sum: &mut SourceMediaSummary) {
    let mut container_bitrate: Option<String> = None;
    for line in stderr.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("Duration:") {
            if let Some(idx) = trimmed.find("bitrate:") {
                let br = trimmed[idx + "bitrate:".len()..].trim();
                if !br.is_empty() && br != "N/A" {
                    container_bitrate = Some(br.to_string());
                }
            }
        } else if trimmed.starts_with("Stream #0:") {
            if let Some((_, rest)) = trimmed.split_once("Video:") {
                let parts: Vec<&str> = rest.split(',').map(|s| s.trim()).collect();
                if let Some(codec) = parts.first() {
                    let c_name = codec.split_whitespace().next().unwrap_or(codec);
                    if !c_name.is_empty() && sum.video_encoder == "-" {
                        sum.video_encoder = c_name.to_uppercase();
                    }
                }
                for p in &parts[1..] {
                    if sum.color_space == "-"
                        && (p.starts_with("yuv")
                            || p.starts_with("rgb")
                            || p.starts_with("bgr")
                            || p.starts_with("gray")
                            || p.starts_with("gbrp"))
                    {
                        sum.color_space = p.to_string();
                    }
                    // Resolution token e.g. "1920x1080" or "1920x1080 [SAR 1:1 DAR 16:9]"
                    let first_tok = p.split_whitespace().next().unwrap_or("");
                    if sum.resolution == "-" {
                        if let Some((ws, hs)) = first_tok.split_once('x') {
                            if let (Ok(w), Ok(h)) = (ws.parse::<u32>(), hs.parse::<u32>()) {
                                sum.resolution = format!("{w}x{h}");
                                sum.aspect_ratio = compute_aspect_ratio_label(w, h);
                            }
                        }
                    }
                    if sum.fps == "-" && p.ends_with("fps") {
                        sum.fps = p.to_string();
                    }
                    if sum.video_bitrate == "-" && p.ends_with("kb/s") {
                        sum.video_bitrate = p.to_string();
                    }
                }
            } else if let Some((_, rest)) = trimmed.split_once("Audio:") {
                let parts: Vec<&str> = rest.split(',').map(|s| s.trim()).collect();
                if let Some(codec) = parts.first() {
                    let c_name = codec.split_whitespace().next().unwrap_or(codec);
                    if !c_name.is_empty() && sum.audio_encoder == "-" {
                        sum.audio_encoder = c_name.to_uppercase();
                    }
                }
                for p in &parts[1..] {
                    if sum.sampling_rate == "-" && p.ends_with("Hz") {
                        sum.sampling_rate = p.to_string();
                    }
                    if sum.audio_bitrate == "-" && p.ends_with("kb/s") {
                        sum.audio_bitrate = p.to_string();
                    }
                }
            }
        }
    }
    if media_kind == "Audio" && sum.audio_bitrate == "-" {
        if let Some(br) = container_bitrate {
            sum.audio_bitrate = br;
        }
    } else if media_kind == "Video" && sum.video_bitrate == "-" {
        if let Some(br) = container_bitrate {
            sum.video_bitrate = br;
        }
    }
}

/// Fast check returning `true` if an image file contains HDR metadata (UltraHDR GainMap,
/// MPF GainMap, Adobe `hdrgm:`, Apple HDR GainMap, PQ/HLG transfer, or Radiance/OpenEXR).
pub fn detect_image_hdr(path_str: &str) -> bool {
    let path = Path::new(path_str);
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        if matches!(ext.to_ascii_lowercase().as_str(), "hdr" | "exr") {
            return true;
        }
    }
    let Ok(bytes) = fs::read(path) else {
        return false;
    };
    detect_hdr_in_bytes(&bytes).is_some()
}

/// Detects HDR / GainMap format from raw image bytes, returning a descriptive label when present.
fn detect_hdr_in_bytes(bytes: &[u8]) -> Option<String> {
    // Check textual XMP / ISO-BMFF / ICC markers inside the first 256 KB and any APP segments
    let mut text_blobs = Vec::new();
    let mut icc_descs = Vec::new();
    let mut has_mpf = false;
    let mut has_secondary_jpeg = false;

    if bytes.starts_with(&[0xFF, 0xD8]) {
        let mut exif_tiff = None;
        let mut primary_eoi = None;
        parse_jpeg_Structure(
            bytes,
            &mut exif_tiff,
            &mut text_blobs,
            &mut icc_descs,
            &mut has_mpf,
            &mut primary_eoi,
        );
        if let Some(eoi) = primary_eoi {
            if eoi + 4 < bytes.len() && find_subslice(&bytes[eoi..], &[0xFF, 0xD8, 0xFF]).is_some() {
                has_secondary_jpeg = true;
            }
        }
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        // Check PNG cICP chunk (PQ=16, HLG=18)
        let mut pos = 8usize;
        while pos + 12 <= bytes.len() {
            let len = u32::from_be_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]])
                as usize;
            if pos + 12 + len > bytes.len() {
                break;
            }
            let ctype = &bytes[pos + 4..pos + 8];
            let data = &bytes[pos + 8..pos + 8 + len];
            if ctype == b"cICP" && data.len() >= 3 && (data[2] == 16 || data[2] == 18) {
                return Some(if data[2] == 16 {
                    "Yes (PNG cICP PQ / HDR10)".to_string()
                } else {
                    "Yes (PNG cICP HLG)".to_string()
                });
            } else if ctype == b"iTXt" || ctype == b"tEXt" {
                text_blobs.push(String::from_utf8_lossy(data).to_string());
            }
            pos += 12 + len;
        }
    } else {
        // Scan header window (up to 256 KB) for HEIF/AVIF/JXL GainMap / nclx PQ/HLG markers
        let cap = bytes.len().min(262_144);
        text_blobs.push(String::from_utf8_lossy(&bytes[..cap]).to_string());
        if bytes[..cap].windows(4).any(|w| w == b"tmap") {
            return Some("Yes (ISO 21496-1 GainMap HDR)".to_string());
        }
    }

    let combined = text_blobs.join("\n").to_ascii_lowercase();
    if combined.contains("hdrgm:")
        || combined.contains("semantic=\"gainmap\"")
        || combined.contains("semantic='gainmap'")
        || combined.contains("hdrgainmap")
        || combined.contains("gainmapmax")
    {
        return Some("Yes (Ultra HDR / GainMap)".to_string());
    }
    if has_mpf && has_secondary_jpeg && (combined.contains("gcontainer") || combined.contains("mpf"))
    {
        // MPF multi-picture with GContainer directory typically carries GainMap on modern phones
        if combined.contains("gainmap") {
            return Some("Yes (Ultra HDR / MPF GainMap)".to_string());
        }
    }
    for desc in &icc_descs {
        let low = desc.to_ascii_lowercase();
        if low.contains("pq")
            || low.contains("hlg")
            || low.contains("2100")
            || low.contains("smpte st 2084")
        {
            return Some(format!("Yes (ICC HDR — {desc})"));
        }
    }
    None
}

/// Backward-compatible image metadata entrypoint (without external FFmpeg binary).
#[allow(dead_code)]
pub fn extract_image_metadata(path_str: &str) -> ExifReport {
    extract_media_metadata(path_str, None)
}

/// Extracts EXIF, MediaInfo streams, GPS, C2PA provenance history, and AI-content detection
/// for both **Photo/Image** and **Video** files.
pub fn extract_media_metadata(path_str: &str, ffmpeg_bin: Option<&str>) -> ExifReport {
    let path = Path::new(path_str);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path_str)
        .to_string();

    let meta_len = fs::metadata(path).map(|m| m.len()).ok();
    let Some(total_file_bytes) = meta_len else {
        return ExifReport {
            file_name,
            file_path: path_str.to_string(),
            file_size: "Unavailable".to_string(),
            ai_status: "Unable to read file".to_string(),
            c2pa_status: "Unable to read file".to_string(),
            ..Default::default()
        };
    };

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let is_video_ext = matches!(
        ext.as_str(),
        "mp4" | "mov" | "mkv" | "webm" | "avi" | "wmv" | "flv" | "mpg"
            | "mpeg" | "ts" | "mts" | "m4v" | "3gp" | "vob" | "ogv" | "rmvb" | "mxf"
    );
    let is_audio_ext = matches!(
        ext.as_str(),
        "mp3" | "m4a" | "aac" | "wav" | "flac" | "ogg" | "opus" | "ac3"
            | "amr" | "raw" | "pcm" | "sam" | "wma" | "aiff" | "alac"
    );

    // For large videos/audio, read up to 16 MB from the start and 4 MB from the tail (where `moov` often lives!)
    let bytes = read_probe_bytes(path, total_file_bytes, is_video_ext || is_audio_ext);

    let mut report = ExifReport {
        file_name,
        file_path: path_str.to_string(),
        file_size: format_mib_size(total_file_bytes),
        ..Default::default()
    };

    let mut text_blobs: Vec<String> = Vec::new();
    let mut c2pa_payloads: Vec<Vec<u8>> = Vec::new();
    let mut raw_lines: Vec<String> = Vec::new();

    if !is_video_ext && !is_audio_ext && bytes.starts_with(&[0xFF, 0xD8]) {
        report.container_format = "JPEG".to_string();
        inspect_jpeg_full(&bytes, total_file_bytes, &mut report, &mut text_blobs, &mut c2pa_payloads, &mut raw_lines);
    } else if !is_video_ext && !is_audio_ext && bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        report.container_format = "PNG".to_string();
        inspect_png_full(&bytes, total_file_bytes, &mut report, &mut text_blobs, &mut c2pa_payloads, &mut raw_lines);
    } else if !is_video_ext && !is_audio_ext && bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        report.container_format = "WebP".to_string();
        inspect_webp_full(&bytes, total_file_bytes, &mut report, &mut text_blobs, &mut c2pa_payloads, &mut raw_lines);
    } else if !is_video_ext
        && !is_audio_ext
        && (bytes.starts_with(b"II\x2A\x00") || bytes.starts_with(b"MM\x00\x2A"))
        && bytes.len() > 8
    {
        report.container_format = "TIFF".to_string();
        parse_tiff_exif(&bytes, &mut report, &mut text_blobs, &mut raw_lines);
    } else {
        // Video, Audio, or ISO-BMFF (HEIF/AVIF/MP4/MOV/MKV/M4A/WAV/FLAC/...)
        inspect_video_or_bmff(
            path_str,
            &ext,
            &bytes,
            total_file_bytes,
            ffmpeg_bin,
            &mut report,
            &mut text_blobs,
            &mut c2pa_payloads,
            &mut raw_lines,
        );
    }

    // Fallback: XMP CreatorTool / Software / Dates
    if report.software_app.is_empty() {
        if let Some(tool) = extract_xmp_tag(&text_blobs, "CreatorTool")
            .or_else(|| extract_xmp_tag(&text_blobs, "Software"))
            .or_else(|| extract_xmp_tag(&text_blobs, "SoftwareAgent"))
        {
            report.software_app = tool;
        }
    }
    if report.writing_app.is_empty() && !report.software_app.is_empty() {
        report.writing_app = report.software_app.clone();
    }
    if report.writing_hardware.is_empty() {
        report.writing_hardware = combine_make_model(&report.camera_make, &report.camera_model);
    }
    if report.recorded_date.is_empty() && !report.date_taken.is_empty() {
        report.recorded_date = report.date_taken.clone();
    }

    // HDR summary for images if not already populated
    if report.hdr_info.is_empty() {
        if !is_video_ext && !is_audio_ext {
            report.hdr_info = detect_hdr_in_bytes(&bytes).unwrap_or_else(|| "No (SDR)".to_string());
        } else if is_audio_ext {
            report.hdr_info = "N/A (Audio)".to_string();
        } else {
            report.hdr_info = "No (SDR)".to_string();
        }
    }

    // Build C2PA & XMP Provenance / Origin Chain History
    build_provenance_chain(&bytes, &c2pa_payloads, &text_blobs, &mut report);

    // Detect AI-generated / AI-edited content (Image & Video)
    let sw_app = report.software_app.clone();
    detect_ai_metadata(&bytes, &c2pa_payloads, &text_blobs, &sw_app, &mut report);

    sanitize_report(&mut report);
    fill_defaults(&mut report);

    if !raw_lines.is_empty() {
        report.raw_summary = raw_lines.join("\n");
    } else if !text_blobs.is_empty() {
        report.raw_summary = text_blobs
            .iter()
            .take(4)
            .map(|b| b.chars().take(240).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n---\n");
    } else {
        report.raw_summary = "No embedded EXIF or XMP metadata found.".to_string();
    }

    report
}

fn read_probe_bytes(path: &Path, total_len: u64, is_video: bool) -> Vec<u8> {
    const MAX_FULL_READ: u64 = 24 * 1024 * 1024;
    if !is_video || total_len <= MAX_FULL_READ {
        return fs::read(path).unwrap_or_default();
    }
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = fs::File::open(path) else {
        return Vec::new();
    };
    let head_len = (12 * 1024 * 1024).min(total_len as usize);
    let tail_len = (4 * 1024 * 1024).min((total_len as usize).saturating_sub(head_len));
    let mut buf = vec![0u8; head_len];
    let _ = f.read_exact(&mut buf);
    if tail_len > 0 {
        let mut tail = vec![0u8; tail_len];
        if f.seek(SeekFrom::End(-(tail_len as i64))).is_ok() && f.read_exact(&mut tail).is_ok() {
            buf.extend_from_slice(&tail);
        }
    }
    buf
}

fn combine_make_model(make: &str, model: &str) -> String {
    let mk = make.trim();
    let md = model.trim();
    if mk.is_empty() && md.is_empty() {
        String::new()
    } else if mk.is_empty() {
        md.to_string()
    } else if md.is_empty() {
        mk.to_string()
    } else if md.to_ascii_lowercase().starts_with(&mk.to_ascii_lowercase()) {
        md.to_string()
    } else {
        format!("{mk} {md}")
    }
}

fn format_mib_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.2} MiB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.1} KiB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

fn format_stream_size_pct(stream_bytes: u64, total_bytes: u64) -> String {
    let pct = if total_bytes > 0 {
        ((stream_bytes as f64 / total_bytes as f64) * 100.0).round() as u64
    } else {
        0
    };
    format!("{} ({pct}%)", format_mib_size(stream_bytes))
}

fn format_grouped_int(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (idx, ch) in s.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

#[derive(Default, Clone)]
struct JpegSofInfo {
    width: u32,
    height: u32,
    bit_depth: u8,
    components: u8,
    chroma_subsampling: String,
    color_space: String,
    lossless: bool,
    icc_color_space: String,
    icc_description: String,
}

/// Scans a single JPEG stream for SOF dimensions/chroma, APP2 ICC profile, and unstuffed EOI length.
#[allow(non_snake_case)]
fn parse_jpeg_Structure<'a>(
    bytes: &'a [u8],
    exif_tiff: &mut Option<&'a [u8]>,
    text_blobs: &mut Vec<String>,
    icc_descs: &mut Vec<String>,
    has_mpf: &mut bool,
    primary_eoi_end: &mut Option<usize>,
) -> JpegSofInfo {
    let mut info = JpegSofInfo::default();
    let mut icc_chunks: Vec<Vec<u8>> = Vec::new();
    let mut pos = 2usize;

    while pos + 2 <= bytes.len() {
        if bytes[pos] != 0xFF {
            pos += 1;
            continue;
        }
        while pos < bytes.len() && bytes[pos] == 0xFF {
            pos += 1;
        }
        if pos >= bytes.len() {
            break;
        }
        let marker = bytes[pos];
        pos += 1;

        if marker == 0xD9 {
            *primary_eoi_end = Some(pos);
            break;
        }
        if marker == 0x00 || (0xD0..=0xD8).contains(&marker) || marker == 0x01 {
            continue;
        }
        if pos + 2 > bytes.len() {
            break;
        }
        let seg_len = u16::from_be_bytes([bytes[pos], bytes[pos + 1]]) as usize;
        if seg_len < 2 || pos + seg_len > bytes.len() {
            break;
        }
        let payload = &bytes[pos + 2..pos + seg_len];

        match marker {
            0xE1 => {
                if payload.starts_with(b"Exif\0\0") && payload.len() > 6 && exif_tiff.is_none() {
                    *exif_tiff = Some(&payload[6..]);
                } else if payload.starts_with(b"http://ns.adobe.com/xap/1.0/\0") {
                    text_blobs.push(String::from_utf8_lossy(&payload[29..]).to_string());
                } else if payload.starts_with(b"http://ns.adobe.com/xmp/extension/\0")
                    && payload.len() > 75
                {
                    text_blobs.push(String::from_utf8_lossy(&payload[75..]).to_string());
                }
            }
            0xE2 => {
                if payload.starts_with(b"ICC_PROFILE\0") && payload.len() > 14 {
                    icc_chunks.push(payload[14..].to_vec());
                } else if payload.starts_with(b"MPF\0") {
                    *has_mpf = true;
                }
            }
            0xFE => {
                let com = String::from_utf8_lossy(payload).trim_matches('\0').to_string();
                if !com.is_empty() {
                    text_blobs.push(com);
                }
            }
            0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF => {
                if payload.len() >= 6 && info.width == 0 {
                    info.lossless = matches!(marker, 0xC3 | 0xC7 | 0xCB | 0xCF);
                    info.bit_depth = payload[0];
                    info.height = u16::from_be_bytes([payload[1], payload[2]]) as u32;
                    info.width = u16::from_be_bytes([payload[3], payload[4]]) as u32;
                    info.components = payload[5];
                    match info.components {
                        1 => {
                            info.color_space = "Y".to_string();
                        }
                        3 => {
                            info.color_space = "YUV".to_string();
                            if payload.len() >= 15 {
                                let samp1 = payload[7];
                                let samp2 = payload[10];
                                let (h1, v1) = (samp1 >> 4, samp1 & 0x0F);
                                let (h2, v2) = (samp2 >> 4, samp2 & 0x0F);
                                if h2 == 1 && v2 == 1 {
                                    info.chroma_subsampling = match (h1, v1) {
                                        (2, 2) => "4:2:0".to_string(),
                                        (2, 1) => "4:2:2".to_string(),
                                        (1, 1) => "4:4:4".to_string(),
                                        (4, 1) => "4:1:1".to_string(),
                                        _ => String::new(),
                                    };
                                }
                            }
                        }
                        4 => {
                            info.color_space = "CMYK".to_string();
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }

        pos += seg_len;

        // After Start Of Scan (SOS 0xDA), scan entropy-coded data until unstuffed EOI (0xFF 0xD9)
        if marker == 0xDA {
            while pos + 1 < bytes.len() {
                if bytes[pos] == 0xFF {
                    let next = bytes[pos + 1];
                    if next == 0x00 || (0xD0..=0xD7).contains(&next) {
                        pos += 2;
                        continue;
                    } else if next == 0xD9 {
                        *primary_eoi_end = Some(pos + 2);
                        pos += 2;
                        break;
                    } else if next == 0xFF {
                        pos += 1;
                        continue;
                    } else {
                        // Next marker inside stream
                        break;
                    }
                } else {
                    pos += 1;
                }
            }
            if primary_eoi_end.is_some() {
                break;
            }
        }
    }

    if !icc_chunks.is_empty() {
        let icc_data: Vec<u8> = icc_chunks.into_iter().flatten().collect();
        let (cs, desc) = parse_icc_profile(&icc_data);
        info.icc_color_space = cs;
        if !desc.is_empty() {
            icc_descs.push(desc.clone());
            info.icc_description = desc;
        }
    }

    info
}

fn parse_icc_profile(icc: &[u8]) -> (String, String) {
    if icc.len() < 132 {
        return (String::new(), String::new());
    }
    let cs_raw = String::from_utf8_lossy(&icc[16..20]).trim().to_string();
    let cs = match cs_raw.as_str() {
        "GRAY" => "Gray".to_string(),
        "YCbr" => "YCbCr".to_string(),
        other => other.to_string(),
    };
    let tag_count = u32::from_be_bytes([icc[128], icc[129], icc[130], icc[131]]) as usize;
    let mut pos = 132usize;
    let mut desc = String::new();
    for _ in 0..tag_count.min(64) {
        if pos + 12 > icc.len() {
            break;
        }
        let sig = &icc[pos..pos + 4];
        let off = u32::from_be_bytes([icc[pos + 4], icc[pos + 5], icc[pos + 6], icc[pos + 7]]) as usize;
        let sz = u32::from_be_bytes([icc[pos + 8], icc[pos + 9], icc[pos + 10], icc[pos + 11]]) as usize;
        if sig == b"desc" && off + sz <= icc.len() && sz >= 12 {
            let tdata = &icc[off..off + sz];
            if tdata.starts_with(b"desc") && tdata.len() >= 12 {
                let len = u32::from_be_bytes([tdata[8], tdata[9], tdata[10], tdata[11]]) as usize;
                let end = (12 + len).min(tdata.len());
                desc = String::from_utf8_lossy(&tdata[12..end])
                    .trim_matches('\0')
                    .trim()
                    .to_string();
            } else if tdata.starts_with(b"mluc") && tdata.len() >= 28 {
                let str_len = u32::from_be_bytes([tdata[20], tdata[21], tdata[22], tdata[23]]) as usize;
                let str_off = u32::from_be_bytes([tdata[24], tdata[25], tdata[26], tdata[27]]) as usize;
                if str_off + str_len <= tdata.len() {
                    desc = decode_utf16_bytes(&tdata[str_off..str_off + str_len], Endian::Big);
                }
            }
            break;
        }
        pos += 12;
    }
    (cs, desc)
}

fn format_jpeg_stream_block(
    index: usize,
    stream_type: &str,
    muxing_mode: Option<&str>,
    sof: &JpegSofInfo,
    stream_bytes: u64,
    total_bytes: u64,
) -> String {
    let mut lines = Vec::new();
    lines.push(format!("Image #{index}"));
    lines.push(format!("  Type                        : {stream_type}"));
    lines.push("  Format                      : JPEG".to_string());
    if let Some(mux) = muxing_mode {
        lines.push(format!("  Muxing mode                 : {mux}"));
    }
    if sof.width > 0 && sof.height > 0 {
        lines.push(format!(
            "  Width                       : {} pixels",
            format_grouped_int(sof.width)
        ));
        lines.push(format!(
            "  Height                      : {} pixels",
            format_grouped_int(sof.height)
        ));
    }
    if !sof.color_space.is_empty() {
        lines.push(format!("  Color space                 : {}", sof.color_space));
    }
    if !sof.chroma_subsampling.is_empty() {
        lines.push(format!(
            "  Chroma subsampling          : {}",
            sof.chroma_subsampling
        ));
    }
    if sof.bit_depth > 0 {
        lines.push(format!("  Bit depth                   : {} bits", sof.bit_depth));
    }
    lines.push(format!(
        "  Compression mode            : {}",
        if sof.lossless { "Lossless" } else { "Lossy" }
    ));
    lines.push(format!(
        "  Stream size                 : {}",
        format_stream_size_pct(stream_bytes, total_bytes)
    ));
    if !sof.icc_color_space.is_empty() {
        lines.push(format!("  ColorSpace_ICC              : {}", sof.icc_color_space));
    }
    if !sof.icc_description.is_empty() {
        lines.push(format!(
            "  colour_primaries_ICC_Descri : {}",
            sof.icc_description
        ));
    }
    lines.join("\n")
}

fn inspect_jpeg_full(
    bytes: &[u8],
    total_bytes: u64,
    report: &mut ExifReport,
    text_blobs: &mut Vec<String>,
    c2pa_payloads: &mut Vec<Vec<u8>>,
    raw_lines: &mut Vec<String>,
) {
    // Collect APP11 (0xFFEB) JUMBF / C2PA segments
    collect_jpeg_c2pa_segments(bytes, c2pa_payloads);

    let mut exif_tiff: Option<&[u8]> = None;
    let mut icc_descs: Vec<String> = Vec::new();
    let mut has_mpf = false;
    let mut primary_eoi: Option<usize> = None;

    let primary_sof = parse_jpeg_Structure(
        bytes,
        &mut exif_tiff,
        text_blobs,
        &mut icc_descs,
        &mut has_mpf,
        &mut primary_eoi,
    );

    let mut thumb_jpeg_slice: Option<&[u8]> = None;
    if let Some(tiff) = exif_tiff {
        thumb_jpeg_slice = parse_tiff_exif(tiff, report, text_blobs, raw_lines);
    }

    let mut stream_blocks: Vec<String> = Vec::new();
    let primary_end = primary_eoi.unwrap_or(bytes.len());
    let thumb_len_u64 = thumb_jpeg_slice.map(|s| s.len() as u64).unwrap_or(0);
    let primary_net_bytes = (primary_end as u64).saturating_sub(thumb_len_u64);

    stream_blocks.push(format_jpeg_stream_block(
        1,
        "Primary",
        None,
        &primary_sof,
        primary_net_bytes,
        total_bytes,
    ));

    let mut next_idx = 2usize;
    if let Some(tslice) = thumb_jpeg_slice {
        let mut dummy_exif = None;
        let mut dummy_blobs = Vec::new();
        let mut dummy_icc = Vec::new();
        let mut dummy_mpf = false;
        let mut dummy_eoi = None;
        let t_sof = parse_jpeg_Structure(
            tslice,
            &mut dummy_exif,
            &mut dummy_blobs,
            &mut dummy_icc,
            &mut dummy_mpf,
            &mut dummy_eoi,
        );
        stream_blocks.push(format_jpeg_stream_block(
            next_idx,
            "Thumbnail",
            Some("Exif"),
            &t_sof,
            tslice.len() as u64,
            total_bytes,
        ));
        next_idx += 1;
    }

    // Scan secondary MPF / GContainer XMP streams (such as Image #3 GainMap) after Primary EOI
    let combined_xmp = text_blobs.join("\n");
    let has_gcontainer = combined_xmp.contains("Container:Directory") || combined_xmp.contains("GContainer");
    let has_gainmap_xmp = combined_xmp.to_ascii_lowercase().contains("gainmap")
        || combined_xmp.to_ascii_lowercase().contains("hdrgm:");

    let mut scan_pos = primary_end;
    while scan_pos + 4 < bytes.len() {
        let Some(rel) = find_subslice(&bytes[scan_pos..], &[0xFF, 0xD8, 0xFF]) else {
            break;
        };
        let sec_start = scan_pos + rel;
        let sec_slice = &bytes[sec_start..];
        let mut sec_exif = None;
        let mut sec_blobs = Vec::new();
        let mut sec_icc = Vec::new();
        let mut sec_mpf = false;
        let mut sec_eoi = None;
        let sec_sof = parse_jpeg_Structure(
            sec_slice,
            &mut sec_exif,
            &mut sec_blobs,
            &mut sec_icc,
            &mut sec_mpf,
            &mut sec_eoi,
        );
        let sec_len = sec_eoi.unwrap_or(sec_slice.len());
        if sec_sof.width > 0 && sec_sof.height > 0 {
            let sec_has_hdrgm = sec_blobs
                .iter()
                .any(|b| b.to_ascii_lowercase().contains("hdrgm:") || b.to_ascii_lowercase().contains("gainmap"));
            let is_gainmap = sec_has_hdrgm || has_gainmap_xmp || sec_sof.components == 1;
            let stype = if is_gainmap { "GainMap" } else { "Secondary" };
            let mux = match (has_mpf, has_gcontainer || sec_has_hdrgm) {
                (true, true) => Some("MPF / GContainer XMP"),
                (true, false) => Some("MPF"),
                (false, true) => Some("GContainer XMP"),
                (false, false) => None,
            };
            if is_gainmap {
                report.hdr_info = "Yes (Ultra HDR / GainMap)".to_string();
            }
            stream_blocks.push(format_jpeg_stream_block(
                next_idx,
                stype,
                mux,
                &sec_sof,
                sec_len as u64,
                total_bytes,
            ));
            next_idx += 1;
            text_blobs.extend(sec_blobs);
        }
        scan_pos = sec_start + sec_len.max(4);
        if next_idx > 6 {
            break;
        }
    }

    report.streams_report = stream_blocks.join("\n\n");
}

fn collect_jpeg_c2pa_segments(bytes: &[u8], c2pa_payloads: &mut Vec<Vec<u8>>) {
    let mut pos = 2usize;
    while pos + 4 <= bytes.len() {
        if bytes[pos] != 0xFF {
            pos += 1;
            continue;
        }
        let marker = bytes[pos + 1];
        if marker == 0xDA || marker == 0xD9 {
            break;
        }
        if marker == 0xFF || (0xD0..=0xD8).contains(&marker) || marker == 0x01 {
            pos += 2;
            continue;
        }
        let seg_len = u16::from_be_bytes([bytes[pos + 2], bytes[pos + 3]]) as usize;
        if seg_len < 2 || pos + 2 + seg_len > bytes.len() {
            break;
        }
        let payload = &bytes[pos + 4..pos + 2 + seg_len];
        if marker == 0xEB {
            c2pa_payloads.push(payload.to_vec());
        }
        pos += 2 + seg_len;
    }
}

fn inspect_png_full(
    bytes: &[u8],
    total_bytes: u64,
    report: &mut ExifReport,
    text_blobs: &mut Vec<String>,
    c2pa_payloads: &mut Vec<Vec<u8>>,
    raw_lines: &mut Vec<String>,
) {
    let mut exif_tiff: Option<&[u8]> = None;
    let mut width = 0u32;
    let mut height = 0u32;
    let mut bit_depth = 0u8;
    let mut color_space = String::new();
    let mut icc_name = String::new();

    let mut pos = 8usize;
    while pos + 12 <= bytes.len() {
        let len = u32::from_be_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]])
            as usize;
        if pos + 12 + len > bytes.len() {
            break;
        }
        let ctype = &bytes[pos + 4..pos + 8];
        let data = &bytes[pos + 8..pos + 8 + len];
        match ctype {
            b"IHDR" if data.len() >= 10 => {
                width = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
                height = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
                bit_depth = data[8];
                color_space = match data[9] {
                    0 => "Grayscale",
                    2 => "RGB",
                    3 => "Indexed",
                    4 => "Grayscale+Alpha",
                    6 => "RGBA",
                    _ => "Unknown",
                }
                .to_string();
            }
            b"iCCP" => {
                if let Some(nul) = data.iter().position(|&b| b == 0) {
                    icc_name = String::from_utf8_lossy(&data[..nul]).to_string();
                }
            }
            b"cICP" if data.len() >= 3 => {
                if data[2] == 16 {
                    report.hdr_info = "Yes (PNG cICP PQ / HDR10)".to_string();
                } else if data[2] == 18 {
                    report.hdr_info = "Yes (PNG cICP HLG)".to_string();
                }
            }
            b"eXIf" if exif_tiff.is_none() => {
                exif_tiff = Some(data);
            }
            b"caBX" => {
                c2pa_payloads.push(data.to_vec());
            }
            b"tEXt" | b"iTXt" => {
                let s = String::from_utf8_lossy(data).replace('\0', ": ");
                if !s.trim().is_empty() {
                    text_blobs.push(s);
                }
            }
            b"IEND" => break,
            _ => {}
        }
        pos += 12 + len;
    }

    if let Some(tiff) = exif_tiff {
        let _ = parse_tiff_exif(tiff, report, text_blobs, raw_lines);
    }

    let mut lines = vec![
        "Image #1".to_string(),
        "  Type                        : Primary".to_string(),
        "  Format                      : PNG".to_string(),
    ];
    if width > 0 && height > 0 {
        lines.push(format!("  Width                       : {} pixels", format_grouped_int(width)));
        lines.push(format!("  Height                      : {} pixels", format_grouped_int(height)));
    }
    if !color_space.is_empty() {
        lines.push(format!("  Color space                 : {color_space}"));
    }
    if bit_depth > 0 {
        lines.push(format!("  Bit depth                   : {bit_depth} bits"));
    }
    lines.push("  Compression mode            : Lossless".to_string());
    lines.push(format!("  Stream size                 : {}", format_mib_size(total_bytes)));
    if !icc_name.is_empty() {
        lines.push(format!("  ICC Profile                 : {icc_name}"));
    }
    report.streams_report = lines.join("\n");
}

fn inspect_webp_full(
    bytes: &[u8],
    total_bytes: u64,
    report: &mut ExifReport,
    text_blobs: &mut Vec<String>,
    c2pa_payloads: &mut Vec<Vec<u8>>,
    raw_lines: &mut Vec<String>,
) {
    let mut exif_tiff: Option<&[u8]> = None;
    let mut pos = 12usize;
    while pos + 8 <= bytes.len() {
        let ctype = &bytes[pos..pos + 4];
        let len = u32::from_le_bytes([bytes[pos + 4], bytes[pos + 5], bytes[pos + 6], bytes[pos + 7]])
            as usize;
        if pos + 8 + len > bytes.len() {
            break;
        }
        let data = &bytes[pos + 8..pos + 8 + len];
        if ctype == b"EXIF" && exif_tiff.is_none() {
            if data.starts_with(b"Exif\0\0") && data.len() > 6 {
                exif_tiff = Some(&data[6..]);
            } else {
                exif_tiff = Some(data);
            }
        } else if ctype == b"XMP " {
            let s = String::from_utf8_lossy(data).to_string();
            if !s.trim().is_empty() {
                text_blobs.push(s);
            }
        } else if ctype == b"C2PA" || ctype == b"jumb" {
            c2pa_payloads.push(data.to_vec());
        }
        pos += 8 + len + (len & 1);
    }
    if let Some(tiff) = exif_tiff {
        let _ = parse_tiff_exif(tiff, report, text_blobs, raw_lines);
    }
    report.streams_report = format!(
        "Image #1\n  Type                        : Primary\n  Format                      : WebP\n  Stream size                 : {}",
        format_mib_size(total_bytes)
    );
}

/// Inspects Video or ISO-BMFF (MP4/MOV/MKV/WebM/AVI/HEIF/AVIF) files via binary boxes + `ffmpeg -i`.
#[allow(clippy::too_many_arguments)]
fn inspect_video_or_bmff(
    path_str: &str,
    ext: &str,
    bytes: &[u8],
    _total_bytes: u64,
    ffmpeg_bin: Option<&str>,
    report: &mut ExifReport,
    text_blobs: &mut Vec<String>,
    c2pa_payloads: &mut Vec<Vec<u8>>,
    raw_lines: &mut Vec<String>,
) {
    report.container_format = match ext {
        "mp4" | "m4v" => "MPEG-4 (MP4)".to_string(),
        "mov" => "QuickTime (MOV)".to_string(),
        "mkv" => "Matroska (MKV)".to_string(),
        "webm" => "WebM".to_string(),
        "avi" => "AVI".to_string(),
        "mpg" | "mpeg" | "vob" => "MPEG-PS".to_string(),
        "ts" | "mts" => "MPEG-TS".to_string(),
        "mxf" => "MXF (Material Exchange Format)".to_string(),
        "heif" | "heic" => "HEIF / HEIC".to_string(),
        "avif" => "AVIF".to_string(),
        "mp3" => "MPEG Audio (MP3)".to_string(),
        "m4a" | "aac" => "MPEG-4 Audio (M4A / AAC)".to_string(),
        "wav" => "RIFF WAVE (WAV)".to_string(),
        "flac" => "FLAC".to_string(),
        "ogg" | "opus" => "Ogg / Opus".to_string(),
        "raw" | "pcm" | "sam" => format!("RAW Audio ({})", ext.to_uppercase()),
        other => other.to_uppercase(),
    };

    // If RIFF WAV, also scan for `JUMB` / `c2pa` chunks
    if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WAVE") {
        let mut p = 12usize;
        while p + 8 <= bytes.len() {
            let cid = &bytes[p..p + 4];
            let clen = u32::from_le_bytes([bytes[p + 4], bytes[p + 5], bytes[p + 6], bytes[p + 7]])
                as usize;
            if p + 8 + clen > bytes.len() {
                break;
            }
            if cid == b"JUMB" || cid == b"c2pa" || cid == b"C2PA" {
                c2pa_payloads.push(bytes[p + 8..p + 8 + clen].to_vec());
            } else if cid == b"LIST" || cid == b"id3 " || cid == b"ID3 " {
                text_blobs.extend(extract_printable_runs(&bytes[p + 8..p + 8 + clen], 4));
            }
            p += 8 + clen + (clen & 1);
        }
    } else if bytes.starts_with(b"ID3") || bytes.starts_with(b"fLaC") || bytes.starts_with(b"OggS")
    {
        let cap = bytes.len().min(262_144);
        text_blobs.extend(extract_printable_runs(&bytes[..cap], 4));
    }

    // 1. Scan ISO-BMFF boxes for C2PA JUMBF uuid (d8fec3d6-1b0e-483c-9297-5828877ec481) and XMP uuid
    const C2PA_UUID: [u8; 16] = [
        0xd8, 0xfe, 0xc3, 0xd6, 0x1b, 0x0e, 0x48, 0x3c, 0x92, 0x97, 0x58, 0x28, 0x87, 0x7e, 0xc4,
        0x81,
    ];
    const XMP_UUID: [u8; 16] = [
        0xbe, 0x7a, 0xcf, 0xcb, 0x97, 0xa9, 0x42, 0xe8, 0x9c, 0x71, 0x99, 0x94, 0x91, 0xe3, 0xaf,
        0xac,
    ];
    for (idx, win) in bytes.windows(16).enumerate() {
        if win == C2PA_UUID && idx >= 8 {
            let box_len =
                u32::from_be_bytes([bytes[idx - 8], bytes[idx - 7], bytes[idx - 6], bytes[idx - 5]])
                    as usize;
            let end = (idx - 8 + box_len).min(bytes.len());
            if idx + 16 < end {
                c2pa_payloads.push(bytes[idx + 16..end].to_vec());
            }
        } else if win == XMP_UUID && idx >= 8 {
            let box_len =
                u32::from_be_bytes([bytes[idx - 8], bytes[idx - 7], bytes[idx - 6], bytes[idx - 5]])
                    as usize;
            let end = (idx - 8 + box_len).min(bytes.len());
            if idx + 16 < end {
                text_blobs.push(String::from_utf8_lossy(&bytes[idx + 16..end]).to_string());
            }
        }
    }

    // 2. Scan ISO-6709 GPS string (e.g. "+01.0043+102.7060+009.00/" in `©xyz` or `location` tag)
    if let Some((lat, lon, alt_opt)) = scan_iso6709_gps(bytes) {
        apply_gps_coords(lat, lon, alt_opt, report);
    }

    // 3. Query FFmpeg (`ffmpeg -hide_banner -i <file>`) for rich video/audio stream & tag metadata
    let ff = ffmpeg_bin
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("ffmpeg");
    let mut cmd = Command::new(ff);
    cmd.args(["-hide_banner", "-i", path_str]);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW

    if let Ok(out) = cmd.output() {
        let stderr = String::from_utf8_lossy(&out.stderr).to_string();
        parse_ffmpeg_probe_stderr(&stderr, report, text_blobs, raw_lines);
    }
}

fn parse_ffmpeg_probe_stderr(
    stderr: &str,
    report: &mut ExifReport,
    text_blobs: &mut Vec<String>,
    raw_lines: &mut Vec<String>,
) {
    let mut stream_blocks: Vec<String> = Vec::new();
    let mut video_idx = 0usize;
    let mut audio_idx = 0usize;

    for line in stderr.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("Input #0,") {
            raw_lines.push(trimmed.to_string());
        } else if trimmed.starts_with("Duration:") {
            raw_lines.push(trimmed.to_string());
        } else if trimmed.starts_with("Stream #0:") {
            raw_lines.push(trimmed.to_string());
            if let Some((_, rest)) = trimmed.split_once("Video:") {
                video_idx += 1;
                let detail = rest.trim();
                let low = detail.to_ascii_lowercase();
                if low.contains("smpte2084") || low.contains("bt2020") && low.contains("pq") {
                    report.hdr_info = "Yes (HDR10 / PQ BT.2020)".to_string();
                } else if low.contains("arib-std-b67") || low.contains("hlg") {
                    report.hdr_info = "Yes (HLG HDR)".to_string();
                } else if low.contains("dvhe") || low.contains("dvh1") || low.contains("dolby vision")
                {
                    report.hdr_info = "Yes (Dolby Vision)".to_string();
                }
                stream_blocks.push(format!("Video #{video_idx}\n  Details                     : {detail}"));
            } else if let Some((_, rest)) = trimmed.split_once("Audio:") {
                audio_idx += 1;
                stream_blocks.push(format!(
                    "Audio #{audio_idx}\n  Details                     : {}",
                    rest.trim()
                ));
            }
        } else if let Some((k, v)) = trimmed.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            if val.is_empty() {
                continue;
            }
            match key.as_str() {
                "creation_time" => {
                    if report.recorded_date.is_empty() {
                        report.recorded_date = val.to_string();
                    }
                    if report.encoded_date.is_empty() {
                        report.encoded_date = val.to_string();
                    }
                    if report.date_taken.is_empty() {
                        report.date_taken = val.to_string();
                    }
                }
                "encoder" | "com.apple.quicktime.software" | "writing_application" => {
                    if report.writing_app.is_empty() {
                        report.writing_app = val.to_string();
                    }
                    if report.software_app.is_empty() {
                        report.software_app = val.to_string();
                    }
                    text_blobs.push(format!("{key}: {val}"));
                }
                "make" | "com.apple.quicktime.make" => {
                    if report.camera_make.is_empty() {
                        report.camera_make = val.to_string();
                    }
                }
                "model" | "com.apple.quicktime.model" | "com.android.model" => {
                    if report.camera_model.is_empty() {
                        report.camera_model = val.to_string();
                    }
                }
                "location" | "com.apple.quicktime.location.iso6709" => {
                    if !report.has_gps {
                        if let Some((lat, lon, alt)) = parse_iso6709_str(val) {
                            apply_gps_coords(lat, lon, alt, report);
                        }
                    }
                }
                "comment" | "description" | "title" | "artist" | "copyright" => {
                    if (key == "artist" || key == "copyright") && report.artist_copyright.is_empty() {
                        report.artist_copyright = val.to_string();
                    }
                    text_blobs.push(format!("{key}: {val}"));
                }
                _ => {}
            }
        }
    }

    if !stream_blocks.is_empty() {
        report.streams_report = stream_blocks.join("\n\n");
    }
}

fn scan_iso6709_gps(bytes: &[u8]) -> Option<(f64, f64, Option<f64>)> {
    // Look for `©xyz` (`\xA9xyz`) atom in MP4/MOV
    if let Some(pos) = find_subslice(bytes, b"\xA9xyz") {
        let slice = &bytes[pos + 4..(pos + 48).min(bytes.len())];
        let s = String::from_utf8_lossy(slice);
        if let Some(res) = parse_iso6709_str(&s) {
            return Some(res);
        }
    }
    None
}

fn parse_iso6709_str(raw: &str) -> Option<(f64, f64, Option<f64>)> {
    let start = raw.find(['+', '-'])?;
    let s = raw[start..].trim_end_matches('/');
    let mut parts: Vec<f64> = Vec::new();
    let mut cur = String::new();
    for ch in s.chars() {
        if (ch == '+' || ch == '-') && !cur.is_empty() {
            if let Ok(v) = cur.parse::<f64>() {
                parts.push(v);
            }
            cur.clear();
            cur.push(ch);
        } else if ch.is_ascii_digit() || ch == '.' || ((ch == '+' || ch == '-') && cur.is_empty()) {
            cur.push(ch);
        } else if !cur.is_empty() {
            break;
        }
    }
    if let Ok(v) = cur.parse::<f64>() {
        parts.push(v);
    }
    if parts.len() >= 2 && (-90.0..=90.0).contains(&parts[0]) && (-180.0..=180.0).contains(&parts[1])
    {
        Some((parts[0], parts[1], parts.get(2).copied()))
    } else {
        None
    }
}

fn format_dms(deg_val: f64, pos_hemi: char, neg_hemi: char) -> String {
    let hemi = if deg_val < 0.0 { neg_hemi } else { pos_hemi };
    let abs = deg_val.abs();
    let d = abs.floor() as u32;
    let min_full = (abs - d as f64) * 60.0;
    let m = min_full.floor() as u32;
    let sec = (min_full - m as f64) * 60.0;
    format!("{d}°{m:02}'{sec:09.6}\"{hemi}")
}

fn apply_gps_coords(lat: f64, lon: f64, alt_opt: Option<f64>, report: &mut ExifReport) {
    report.has_gps = true;
    report.gps_coordinates = format!("{lat:.6}, {lon:.6}");
    report.google_maps_url = format!("https://www.google.com/maps?q={lat:.6},{lon:.6}");
    let dms_lat = format_dms(lat, 'N', 'S');
    let dms_lon = format_dms(lon, 'E', 'W');
    if let Some(alt) = alt_opt {
        report.gps_altitude = format!("{alt:.1} m");
        report.recorded_location = format!("{dms_lat} {dms_lon} {}m", alt.round() as i64);
    } else {
        report.recorded_location = format!("{dms_lat} {dms_lon}");
    }
}

#[derive(Copy, Clone)]
enum Endian {
    Little,
    Big,
}

impl Endian {
    fn u16(self, b: &[u8]) -> u16 {
        match self {
            Endian::Little => u16::from_le_bytes([b[0], b[1]]),
            Endian::Big => u16::from_be_bytes([b[0], b[1]]),
        }
    }
    fn u32(self, b: &[u8]) -> u32 {
        match self {
            Endian::Little => u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
            Endian::Big => u32::from_be_bytes([b[0], b[1], b[2], b[3]]),
        }
    }
    fn i32(self, b: &[u8]) -> i32 {
        match self {
            Endian::Little => i32::from_le_bytes([b[0], b[1], b[2], b[3]]),
            Endian::Big => i32::from_be_bytes([b[0], b[1], b[2], b[3]]),
        }
    }
}

/// Parses TIFF/EXIF IFD0, ExifIFD, GPSIFD, and IFD1 (returning embedded Exif thumbnail JPEG slice if present).
fn parse_tiff_exif<'a>(
    tiff: &'a [u8],
    report: &mut ExifReport,
    text_blobs: &mut Vec<String>,
    raw_lines: &mut Vec<String>,
) -> Option<&'a [u8]> {
    if tiff.len() < 8 {
        return None;
    }
    let endian = if &tiff[0..4] == b"II\x2A\x00" {
        Endian::Little
    } else if &tiff[0..4] == b"MM\x00\x2A" {
        Endian::Big
    } else {
        return None;
    };

    let ifd0_off = endian.u32(&tiff[4..8]) as usize;
    let mut exif_ifd_off: Option<usize> = None;
    let mut gps_ifd_off: Option<usize> = None;
    let mut dt_mod = String::new();

    let ifd1_off = read_ifd(tiff, ifd0_off, endian, |tag, typ, count, val_bytes, full| match tag {
        0x010F => {
            if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                report.camera_make = s.clone();
                raw_lines.push(format!("Make: {s}"));
            }
        }
        0x0110 => {
            if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                report.camera_model = s.clone();
                raw_lines.push(format!("Model: {s}"));
            }
        }
        0x0131 => {
            if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                report.software_app = s.clone();
                report.writing_app = s.clone();
                text_blobs.push(s.clone());
                raw_lines.push(format!("Software: {s}"));
            }
        }
        0x0132 => {
            if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                dt_mod = normalize_exif_datetime(&s);
                if report.date_taken.is_empty() {
                    report.date_taken = dt_mod.clone();
                }
                raw_lines.push(format!("DateTime: {s}"));
            }
        }
        0x013B => {
            if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                report.artist_copyright = s.clone();
                raw_lines.push(format!("Artist: {s}"));
            }
        }
        0x8298 => {
            if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                if report.artist_copyright.is_empty() {
                    report.artist_copyright = s.clone();
                } else {
                    report.artist_copyright = format!("{} | {}", report.artist_copyright, s);
                }
                raw_lines.push(format!("Copyright: {s}"));
            }
        }
        0x010E => {
            if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                text_blobs.push(s.clone());
                raw_lines.push(format!("ImageDescription: {s}"));
            }
        }
        0x9C9B..=0x9C9F => {
            // Windows UTF-16LE XPTitle / XPComment / XPAuthor / XPKeywords / XPSubject
            if count > 4 {
                let off = endian.u32(val_bytes) as usize;
                if off + count as usize <= full.len() {
                    let s = decode_utf16_bytes(&full[off..off + count as usize], Endian::Little);
                    if !s.is_empty() {
                        text_blobs.push(s);
                    }
                }
            }
        }
        0x8769 => {
            if let Some(off) = read_u32_val(typ, count, val_bytes, endian) {
                exif_ifd_off = Some(off as usize);
            }
        }
        0x8825 => {
            if let Some(off) = read_u32_val(typ, count, val_bytes, endian) {
                gps_ifd_off = Some(off as usize);
            }
        }
        _ => {}
    });

    let mut dt_orig = String::new();
    let mut dt_dig = String::new();
    let mut subsec_mod = String::new();
    let mut subsec_orig = String::new();
    let mut subsec_dig = String::new();
    let mut offset_mod = String::new();
    let mut offset_orig = String::new();
    let mut offset_dig = String::new();

    if let Some(off) = exif_ifd_off {
        let _ = read_ifd(tiff, off, endian, |tag, typ, count, val_bytes, full| match tag {
            0x829A => {
                if let Some((num, den)) = read_rational(full, typ, count, val_bytes, endian, 0) {
                    let s = if num > 0 && den > num {
                        format!("1/{} s", (den as f64 / num as f64).round() as u64)
                    } else if den > 0 {
                        format!("{:.2} s", num as f64 / den as f64)
                    } else {
                        String::new()
                    };
                    if !s.is_empty() {
                        report.shutter_speed = s.clone();
                        raw_lines.push(format!("ExposureTime: {s}"));
                    }
                }
            }
            0x829D => {
                if let Some((num, den)) = read_rational(full, typ, count, val_bytes, endian, 0) {
                    if den > 0 {
                        let f = num as f64 / den as f64;
                        let s = format!("f/{f:.1}");
                        report.aperture = s.clone();
                        raw_lines.push(format!("FNumber: {s}"));
                    }
                }
            }
            0x8822 => {
                if let Some(v) = read_u16_val(typ, count, val_bytes, endian) {
                    report.exposure_mode = match v {
                        1 => "Manual",
                        2 => "Program AE",
                        3 => "Aperture Priority",
                        4 => "Shutter Priority",
                        5 => "Creative Program",
                        6 => "Action Program",
                        7 => "Portrait Mode",
                        8 => "Landscape Mode",
                        _ => "Auto",
                    }
                    .to_string();
                }
            }
            0x8827 => {
                if let Some(iso) = read_u16_val(typ, count, val_bytes, endian) {
                    let s = format!("{iso}");
                    report.iso_speed = s.clone();
                    raw_lines.push(format!("ISOSensitivity: {s}"));
                }
            }
            0x9003 => {
                if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                    dt_orig = normalize_exif_datetime(&s);
                    report.date_taken = dt_orig.clone();
                    raw_lines.push(format!("DateTimeOriginal: {s}"));
                }
            }
            0x9004 => {
                if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                    dt_dig = normalize_exif_datetime(&s);
                }
            }
            0x9010 => {
                if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                    offset_mod = s;
                }
            }
            0x9011 => {
                if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                    offset_orig = s;
                }
            }
            0x9012 => {
                if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                    offset_dig = s;
                }
            }
            0x9204 => {
                if let Some((num, den)) = read_srational(full, typ, count, val_bytes, endian, 0) {
                    if den != 0 {
                        let ev = num as f64 / den as f64;
                        report.exposure_bias = format!("{ev:+.2} EV");
                    }
                }
            }
            0x9209 => {
                if let Some(v) = read_u16_val(typ, count, val_bytes, endian) {
                    let fired = (v & 1) == 1;
                    let mode_bits = (v >> 3) & 0x03;
                    let mode_prefix = match mode_bits {
                        1 => "Compulsory, ",
                        2 => "Off, ",
                        3 => "Auto, ",
                        _ => "Unknown, ",
                    };
                    let s = format!(
                        "{mode_prefix}{}",
                        if fired { "Fired" } else { "Did not fire" }
                    );
                    report.flash = s.clone();
                    raw_lines.push(format!("Flash: {s}"));
                }
            }
            0x920A => {
                if let Some((num, den)) = read_rational(full, typ, count, val_bytes, endian, 0) {
                    if den > 0 {
                        let mm = num as f64 / den as f64;
                        let s = format!("{mm:.2} mm");
                        report.focal_length = s.clone();
                        raw_lines.push(format!("FocalLength: {s}"));
                    }
                }
            }
            0x9286 => {
                if count > 8 {
                    let off = endian.u32(val_bytes) as usize;
                    if off + count as usize <= full.len() {
                        let slice = &full[off..off + count as usize];
                        let s = decode_user_comment(slice, endian);
                        if !s.is_empty() {
                            text_blobs.push(s);
                        }
                    }
                }
            }
            0x9290 => {
                if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                    subsec_mod = s;
                }
            }
            0x9291 => {
                if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                    subsec_orig = s;
                }
            }
            0x9292 => {
                if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                    subsec_dig = s;
                }
            }
            0xA403 => {
                if let Some(v) = read_u16_val(typ, count, val_bytes, endian) {
                    report.white_balance = if v == 0 { "Auto" } else { "Manual" }.to_string();
                }
            }
            0xA405 => {
                if let Some(v) = read_u16_val(typ, count, val_bytes, endian) {
                    if v > 0 {
                        report.focal_length_35mm = format!("{v} mm");
                    }
                }
            }
            0xA433 | 0xA434 => {
                if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                    if tag == 0xA434 || report.lens.is_empty() {
                        report.lens = s.clone();
                    } else if !report.lens.contains(&s) {
                        report.lens = format!("{s} {}", report.lens);
                    }
                    raw_lines.push(format!("Lens: {s}"));
                }
            }
            _ => {}
        });
    }

    // Assemble MediaInfo-style Recorded / Encoded / Mastered dates with subseconds & timezone
    if !dt_orig.is_empty() {
        report.recorded_date = compose_full_date(&dt_orig, &subsec_orig, &offset_orig);
        report.date_taken = report.recorded_date.clone();
    }
    if !dt_dig.is_empty() {
        report.encoded_date = compose_full_date(&dt_dig, &subsec_dig, &offset_dig);
    }
    if !dt_mod.is_empty() {
        report.mastered_date = compose_full_date(&dt_mod, &subsec_mod, &offset_mod);
    }

    if let Some(off) = gps_ifd_off {
        let mut lat_ref = String::from("N");
        let mut lon_ref = String::from("E");
        let mut lat_deg: Option<f64> = None;
        let mut lon_deg: Option<f64> = None;
        let mut alt_ref: u16 = 0;
        let mut alt_val: Option<f64> = None;

        let _ = read_ifd(tiff, off, endian, |tag, typ, count, val_bytes, full| match tag {
            0x0001 => {
                if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                    lat_ref = s;
                }
            }
            0x0002 => {
                lat_deg = read_dms_decimal(full, typ, count, val_bytes, endian);
            }
            0x0003 => {
                if let Some(s) = read_ascii(full, typ, count, val_bytes, endian) {
                    lon_ref = s;
                }
            }
            0x0004 => {
                lon_deg = read_dms_decimal(full, typ, count, val_bytes, endian);
            }
            0x0005 => {
                alt_ref = val_bytes[0] as u16;
            }
            0x0006 => {
                if let Some((num, den)) = read_rational(full, typ, count, val_bytes, endian, 0) {
                    if den > 0 {
                        alt_val = Some(num as f64 / den as f64);
                    }
                }
            }
            _ => {}
        });

        if let (Some(mut lat), Some(mut lon)) = (lat_deg, lon_deg) {
            if lat_ref.eq_ignore_ascii_case("S") {
                lat = -lat.abs();
            }
            if lon_ref.eq_ignore_ascii_case("W") {
                lon = -lon.abs();
            }
            let signed_alt = alt_val.map(|a| if alt_ref == 1 { -a } else { a });
            apply_gps_coords(lat, lon, signed_alt, report);
            raw_lines.push(format!("GPS: {}", report.recorded_location));
        }
    }

    // Parse IFD1 for Exif embedded Thumbnail JPEG (0x0201 offset + 0x0202 length)
    if let Some(off1) = ifd1_off.filter(|&o| o > 0 && o < tiff.len()) {
        let mut thumb_off: Option<usize> = None;
        let mut thumb_len: Option<usize> = None;
        let _ = read_ifd(tiff, off1, endian, |tag, typ, count, val_bytes, _full| match tag {
            0x0201 => {
                thumb_off = read_u32_val(typ, count, val_bytes, endian).map(|v| v as usize);
            }
            0x0202 => {
                thumb_len = read_u32_val(typ, count, val_bytes, endian).map(|v| v as usize);
            }
            _ => {}
        });
        if let (Some(o), Some(l)) = (thumb_off, thumb_len) {
            if l > 4 && o + l <= tiff.len() && tiff[o..o + 2] == [0xFF, 0xD8] {
                return Some(&tiff[o..o + l]);
            }
        }
    }

    None
}

fn normalize_exif_datetime(s: &str) -> String {
    // Convert "YYYY:MM:DD HH:MM:SS" -> "YYYY-MM-DD HH:MM:SS"
    if s.len() >= 10 && s.as_bytes()[4] == b':' && s.as_bytes()[7] == b':' {
        let mut out = s.to_string();
        out.replace_range(4..5, "-");
        out.replace_range(7..8, "-");
        out
    } else {
        s.to_string()
    }
}

fn compose_full_date(base: &str, subsec: &str, tz: &str) -> String {
    let mut out = base.trim().to_string();
    if !subsec.trim().is_empty() {
        out.push('.');
        out.push_str(subsec.trim());
    }
    if !tz.trim().is_empty() {
        out.push_str(tz.trim());
    }
    out
}

fn read_ifd<F>(tiff: &[u8], offset: usize, endian: Endian, mut on_entry: F) -> Option<usize>
where
    F: FnMut(u16, u16, u32, &[u8], &[u8]),
{
    if offset + 2 > tiff.len() {
        return None;
    }
    let count = endian.u16(&tiff[offset..offset + 2]) as usize;
    let mut pos = offset + 2;
    for _ in 0..count {
        if pos + 12 > tiff.len() {
            return None;
        }
        let tag = endian.u16(&tiff[pos..pos + 2]);
        let typ = endian.u16(&tiff[pos + 2..pos + 4]);
        let cnt = endian.u32(&tiff[pos + 4..pos + 8]);
        let val_bytes = &tiff[pos + 8..pos + 12];
        on_entry(tag, typ, cnt, val_bytes, tiff);
        pos += 12;
    }
    if pos + 4 <= tiff.len() {
        Some(endian.u32(&tiff[pos..pos + 4]) as usize)
    } else {
        None
    }
}

fn read_ascii(full: &[u8], typ: u16, count: u32, val_bytes: &[u8], endian: Endian) -> Option<String> {
    if typ != 2 || count == 0 {
        return None;
    }
    let slice = if count <= 4 {
        &val_bytes[..count as usize]
    } else {
        let off = endian.u32(val_bytes) as usize;
        if off + count as usize > full.len() {
            return None;
        }
        &full[off..off + count as usize]
    };
    let s = sanitize_display_text(&String::from_utf8_lossy(slice));
    if s.is_empty() { None } else { Some(s) }
}

fn read_u16_val(typ: u16, count: u32, val_bytes: &[u8], endian: Endian) -> Option<u16> {
    if typ == 3 && count >= 1 {
        Some(endian.u16(&val_bytes[0..2]))
    } else if typ == 4 && count >= 1 {
        Some(endian.u32(val_bytes) as u16)
    } else {
        None
    }
}

fn read_u32_val(typ: u16, count: u32, val_bytes: &[u8], endian: Endian) -> Option<u32> {
    if typ == 4 && count >= 1 {
        Some(endian.u32(val_bytes))
    } else if typ == 3 && count >= 1 {
        Some(endian.u16(&val_bytes[0..2]) as u32)
    } else {
        None
    }
}

fn read_rational(
    full: &[u8],
    typ: u16,
    count: u32,
    val_bytes: &[u8],
    endian: Endian,
    idx: usize,
) -> Option<(u32, u32)> {
    if (typ != 5 && typ != 10) || idx >= count as usize {
        return None;
    }
    let off = endian.u32(val_bytes) as usize + idx * 8;
    if off + 8 > full.len() {
        return None;
    }
    let num = endian.u32(&full[off..off + 4]);
    let den = endian.u32(&full[off + 4..off + 8]);
    Some((num, den))
}

fn read_srational(
    full: &[u8],
    typ: u16,
    count: u32,
    val_bytes: &[u8],
    endian: Endian,
    idx: usize,
) -> Option<(i32, i32)> {
    if (typ != 10 && typ != 5) || idx >= count as usize {
        return None;
    }
    let off = endian.u32(val_bytes) as usize + idx * 8;
    if off + 8 > full.len() {
        return None;
    }
    let num = endian.i32(&full[off..off + 4]);
    let den = endian.i32(&full[off + 4..off + 8]);
    Some((num, den))
}

fn read_dms_decimal(
    full: &[u8],
    typ: u16,
    count: u32,
    val_bytes: &[u8],
    endian: Endian,
) -> Option<f64> {
    if count < 3 {
        return None;
    }
    let (d_n, d_d) = read_rational(full, typ, count, val_bytes, endian, 0)?;
    let (m_n, m_d) = read_rational(full, typ, count, val_bytes, endian, 1)?;
    let (s_n, s_d) = read_rational(full, typ, count, val_bytes, endian, 2)?;
    if d_d == 0 || m_d == 0 || s_d == 0 {
        return None;
    }
    let deg = d_n as f64 / d_d as f64;
    let min = m_n as f64 / m_d as f64;
    let sec = s_n as f64 / s_d as f64;
    Some(deg + min / 60.0 + sec / 3600.0)
}

fn extract_xmp_tag(blobs: &[String], tag: &str) -> Option<String> {
    for blob in blobs {
        for prefix in ["xmp", "tiff", "exif", "photoshop"] {
            let open = format!("<{prefix}:{tag}>");
            let close = format!("</{prefix}:{tag}>");
            if let (Some(a), Some(b)) = (blob.find(&open), blob.find(&close)) {
                let val = blob[a + open.len()..b].trim();
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
        let attr = format!("{tag}=\"");
        if let Some(a) = blob.find(&attr) {
            let rest = &blob[a + attr.len()..];
            if let Some(b) = rest.find('"') {
                let val = rest[..b].trim();
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

/// Parses C2PA JUMBF manifests (actions, claim generators, digitalSourceType, ingredients)
/// and XMP `xmpMM:History` edit events into a chronological provenance chain.
pub fn build_provenance_chain(
    raw_bytes: &[u8],
    c2pa_payloads: &[Vec<u8>],
    text_blobs: &[String],
    report: &mut ExifReport,
) {
    let has_c2pa_marker = !c2pa_payloads.is_empty()
        || find_subslice(raw_bytes, b"c2pa.actions").is_some()
        || find_subslice(raw_bytes, b"c2pa.claim").is_some()
        || raw_bytes.windows(8).any(|w| w == b"jumb\0\0\0\0" || &w[..4] == b"c2ma" || &w[..4] == b"c2cl");

    let mut steps: Vec<String> = Vec::new();

    if has_c2pa_marker {
        report.c2pa_present = true;
        let mut c2pa_strings: Vec<String> = Vec::new();
        for p in c2pa_payloads {
            c2pa_strings.extend(extract_printable_runs(p, 4));
        }
        if c2pa_strings.is_empty() {
            c2pa_strings.extend(extract_c2pa_window_runs(raw_bytes));
        }
        let joined = c2pa_strings.join("\n");
        let low = joined.to_ascii_lowercase();

        // 1. Claim Generators (tools/cameras that signed C2PA manifests)
        let known_generators = [
            "Adobe Firefly",
            "Adobe Photoshop",
            "Adobe Lightroom",
            "Adobe Premiere",
            "ChatGPT",
            "OpenAI",
            "DALL-E",
            "Sora",
            "Suno",
            "Udio",
            "ElevenLabs",
            "Stable Audio",
            "Google",
            "SynthID",
            "Microsoft Designer",
            "Bing Image Creator",
            "Runway",
            "Leica",
            "Sony",
            "Nikon",
            "Canon",
            "Truepic",
            "c2pa-rs",
        ];
        let mut found_gens = Vec::new();
        for g in known_generators {
            if low.contains(&g.to_ascii_lowercase()) && !found_gens.contains(&g) {
                found_gens.push(g);
            }
        }
        if !found_gens.is_empty() {
            steps.push(format!("• C2PA Claim Generator(s): {}", found_gens.join(" -> ")));
        } else {
            steps.push("• C2PA Manifest Container: Embedded JUMBF Content Credentials detected".to_string());
        }

        // 2. Digital Source Type (Origin)
        let source_types = [
            ("trainedalgorithmicmedia", "Trained Algorithmic Media (AI-Generated)"),
            ("compositewithtrainedalgorithmicmedia", "Composite with Trained Algorithmic Media (AI-Edited / Generative Fill)"),
            ("algorithmicmedia", "Algorithmic Media"),
            ("computationalcapture", "Computational Photography Capture"),
            ("digitalcapture", "Original Camera / Digital Capture"),
        ];
        for (needle, desc) in source_types {
            if low.contains(needle) {
                steps.push(format!("• Origin (digitalSourceType): {desc}"));
            }
        }

        // 3. C2PA Action History (`c2pa.*`)
        let c2pa_actions = [
            ("c2pa.created", "Created asset (c2pa.created)"),
            ("c2pa.opened", "Opened existing parent ingredient (c2pa.opened)"),
            ("c2pa.placed", "Placed / composited layer or ingredient (c2pa.placed)"),
            ("c2pa.edited", "Edited content (c2pa.edited)"),
            ("c2pa.cropped", "Cropped frame/canvas (c2pa.cropped)"),
            ("c2pa.resized", "Resized dimensions (c2pa.resized)"),
            ("c2pa.color_adjustments", "Adjusted tone/color grading (c2pa.color_adjustments)"),
            ("c2pa.filtered", "Applied visual/audio filter (c2pa.filtered)"),
            ("c2pa.drawing", "Applied brush/generative drawing (c2pa.drawing)"),
            ("c2pa.converted", "Converted container/format (c2pa.converted)"),
            ("c2pa.transcoded", "Transcoded video/audio stream (c2pa.transcoded)"),
            ("c2pa.trimmed", "Trimmed timeline range (c2pa.trimmed)"),
            ("c2pa.watermarked", "Embedded watermark (c2pa.watermarked)"),
            ("c2pa.published", "Published final asset (c2pa.published)"),
        ];
        let mut idx = 1usize;
        for (act_key, act_label) in c2pa_actions {
            if low.contains(act_key) {
                steps.push(format!("  {idx}. {act_label}"));
                idx += 1;
            }
        }
    }

    // 4. Also append XMP `xmpMM:History` (`stEvt:action` / `stEvt:softwareAgent` / `stEvt:when`)
    let xmp_steps = parse_xmp_history(text_blobs);
    if !xmp_steps.is_empty() {
        if !steps.is_empty() {
            steps.push("• XMP Document Edit History:".to_string());
        }
        steps.extend(xmp_steps);
    }

    if report.c2pa_present {
        report.c2pa_status = "Verified Structure — C2PA Content Credentials Present".to_string();
        report.provenance_chain = steps.join("\n");
    } else if !steps.is_empty() {
        report.c2pa_status = "XMP Edit History Present (No C2PA Manifest)".to_string();
        report.provenance_chain = steps.join("\n");
    } else {
        report.c2pa_status = "No C2PA Content Credentials or XMP Edit History found".to_string();
        report.provenance_chain = "-".to_string();
    }
}

fn parse_xmp_history(blobs: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for blob in blobs {
        if !blob.contains("stEvt:") {
            continue;
        }
        for (i, part) in blob.split("<rdf:li").skip(1).enumerate() {
            let end = part.find("</rdf:li>").or_else(|| part.find("/>")).unwrap_or(part.len());
            let item = &part[..end];
            let action = extract_attr_or_elem(item, "stEvt:action");
            let agent = extract_attr_or_elem(item, "stEvt:softwareAgent");
            let when = extract_attr_or_elem(item, "stEvt:when");
            if action.is_some() || agent.is_some() {
                let mut line = format!("  {}. {}", i + 1, action.unwrap_or_else(|| "modified".to_string()));
                if let Some(ag) = agent {
                    line.push_str(&format!(" via {ag}"));
                }
                if let Some(wh) = when {
                    line.push_str(&format!(" ({wh})"));
                }
                out.push(line);
            }
        }
    }
    out
}

fn extract_attr_or_elem(fragment: &str, name: &str) -> Option<String> {
    let attr = format!("{name}=\"");
    if let Some(a) = fragment.find(&attr) {
        let rest = &fragment[a + attr.len()..];
        if let Some(b) = rest.find('"') {
            let v = rest[..b].trim();
            if !v.is_empty() {
                return Some(v.to_string());
            }
        }
    }
    let open = format!("<{name}>");
    let close = format!("</{name}>");
    if let (Some(a), Some(b)) = (fragment.find(&open), fragment.find(&close)) {
        let v = fragment[a + open.len()..b].trim();
        if !v.is_empty() {
            return Some(v.to_string());
        }
    }
    None
}

fn extract_printable_runs(buf: &[u8], min_len: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for &b in buf {
        if (0x20..=0x7E).contains(&b) {
            cur.push(b as char);
        } else {
            if cur.len() >= min_len {
                out.push(std::mem::take(&mut cur));
            } else {
                cur.clear();
            }
        }
    }
    if cur.len() >= min_len {
        out.push(cur);
    }
    out
}

fn extract_c2pa_window_runs(raw_bytes: &[u8]) -> Vec<String> {
    if let Some(pos) = find_subslice(raw_bytes, b"c2pa") {
        let start = pos.saturating_sub(256);
        let end = (pos + 32_768).min(raw_bytes.len());
        extract_printable_runs(&raw_bytes[start..end], 4)
    } else {
        Vec::new()
    }
}

fn detect_ai_metadata(
    raw_bytes: &[u8],
    c2pa_payloads: &[Vec<u8>],
    text_blobs: &[String],
    software_app: &str,
    report: &mut ExifReport,
) {
    let mut combined = text_blobs.join("\n");
    if !software_app.is_empty() {
        combined.push('\n');
        combined.push_str(software_app);
    }
    for p in c2pa_payloads {
        for s in extract_printable_runs(p, 4) {
            combined.push('\n');
            combined.push_str(&s);
        }
    }
    for s in extract_c2pa_window_runs(raw_bytes) {
        combined.push('\n');
        combined.push_str(&s);
    }

    let low = combined.to_lowercase();

    // Image + Video AI generators & AI editors
    let signatures: &[(&str, &str)] = &[
        ("parameters:", "Stable Diffusion (Automatic1111 / Forge)"),
        ("cfg scale:", "Stable Diffusion (Automatic1111 / Forge)"),
        ("negative prompt:", "Stable Diffusion"),
        ("checkpointloadersimple", "ComfyUI"),
        ("\"class_type\":", "ComfyUI"),
        ("ksampler", "ComfyUI"),
        ("midjourney", "Midjourney"),
        ("--niji", "Midjourney (Niji)"),
        ("dall-e", "OpenAI DALL-E"),
        ("dall·e", "OpenAI DALL-E"),
        ("chatgpt", "OpenAI ChatGPT / GPT-Image"),
        ("sora", "OpenAI Sora (AI Video)"),
        ("adobe firefly", "Adobe Firefly"),
        ("generative fill", "Adobe Photoshop (Generative Fill)"),
        ("generative expand", "Adobe Photoshop (Generative Expand)"),
        ("made with google ai", "Google AI / Imagen / Veo / Gemini"),
        ("synthid", "Google DeepMind SynthID"),
        ("google veo", "Google Veo (AI Video)"),
        ("runway", "Runway Gen-2 / Gen-3 (AI Video)"),
        ("pika.art", "Pika Labs (AI Video)"),
        ("kling", "Kling AI (AI Video)"),
        ("luma dream machine", "Luma Dream Machine (AI Video)"),
        ("minimax", "MiniMax / Hailuo AI (AI Video)"),
        ("hailuo", "Hailuo AI (AI Video)"),
        ("elevenlabs", "ElevenLabs AI Audio/Video"),
        ("suno", "Suno AI Music"),
        ("udio", "Udio AI Music"),
        ("stable audio", "Stability AI (Stable Audio)"),
        ("musicgen", "Meta MusicGen / AudioCraft"),
        ("audiocraft", "Meta AudioCraft"),
        ("rvc", "RVC (AI Voice Conversion)"),
        ("so-vits-svc", "So-VITS-SVC (AI Voice Conversion)"),
        ("mubert", "Mubert AI Audio"),
        ("aiva", "AIVA AI Music"),
        ("boomy", "Boomy AI Music"),
        ("riffusion", "Riffusion AI Audio"),
        ("lyria", "Google DeepMind Lyria (AI Music)"),
        ("heygen", "HeyGen AI Video"),
        ("topaz video ai", "Topaz Video AI"),
        ("topaz photo ai", "Topaz Photo AI"),
        ("topaz gigapixel", "Topaz Gigapixel AI"),
        ("novelai", "NovelAI"),
        ("invokeai", "InvokeAI"),
        ("fooocus", "Fooocus"),
        ("black forest labs", "Black Forest Labs (FLUX)"),
        ("bing image creator", "Microsoft Bing Image Creator"),
        ("microsoft designer", "Microsoft Designer"),
        ("leonardo.ai", "Leonardo.Ai"),
        ("ideogram", "Ideogram"),
        ("trainedalgorithmicmedia", "C2PA / IPTC Trained Algorithmic Media"),
        ("compositewithtrainedalgorithmicmedia", "C2PA / IPTC AI Composite"),
    ];

    let mut matched_apps: Vec<&str> = Vec::new();
    let mut matched_keys: Vec<&str> = Vec::new();
    for (needle, app_name) in signatures {
        if low.contains(needle) {
            if !matched_apps.contains(app_name) {
                matched_apps.push(app_name);
            }
            if !matched_keys.contains(needle) {
                matched_keys.push(needle);
            }
        }
    }

    if !matched_apps.is_empty() {
        report.ai_detected = true;
        report.ai_status = "Detected (AI Generated / Edited)".to_string();
        report.ai_app_name = matched_apps.join(", ");
        report.ai_evidence = format!("Matched metadata signature(s): {}", matched_keys.join(", "));
    } else if report.c2pa_present {
        report.ai_detected = false;
        report.ai_status = "C2PA Content Credentials Present (No AI marker)".to_string();
        report.ai_app_name = "-".to_string();
        report.ai_evidence = "C2PA provenance manifest found without algorithmic-media flags.".to_string();
    } else {
        report.ai_detected = false;
        report.ai_status = "Not Detected (No AI signature in metadata)".to_string();
        report.ai_app_name = "-".to_string();
        report.ai_evidence = "No known AI generator or AI editor markers found.".to_string();
    }
}

fn sanitize_display_text(s: &str) -> String {
    s.chars()
        .filter(|&c| c != '\0' && c != '\u{FFFD}' && (!c.is_control() || c == '\n' || c == '\t'))
        .collect::<String>()
        .trim()
        .to_string()
}

fn sanitize_report(r: &mut ExifReport) {
    r.file_name = sanitize_display_text(&r.file_name);
    r.file_path = sanitize_display_text(&r.file_path);
    r.container_format = sanitize_display_text(&r.container_format);
    r.hdr_info = sanitize_display_text(&r.hdr_info);
    r.recorded_date = sanitize_display_text(&r.recorded_date);
    r.encoded_date = sanitize_display_text(&r.encoded_date);
    r.mastered_date = sanitize_display_text(&r.mastered_date);
    r.recorded_location = sanitize_display_text(&r.recorded_location);
    r.writing_app = sanitize_display_text(&r.writing_app);
    r.writing_hardware = sanitize_display_text(&r.writing_hardware);
    r.camera_make = sanitize_display_text(&r.camera_make);
    r.camera_model = sanitize_display_text(&r.camera_model);
    r.lens = sanitize_display_text(&r.lens);
    r.exposure_mode = sanitize_display_text(&r.exposure_mode);
    r.exposure_bias = sanitize_display_text(&r.exposure_bias);
    r.focal_length_35mm = sanitize_display_text(&r.focal_length_35mm);
    r.software_app = sanitize_display_text(&r.software_app);
    r.artist_copyright = sanitize_display_text(&r.artist_copyright);
    r.date_taken = sanitize_display_text(&r.date_taken);
    r.ai_app_name = sanitize_display_text(&r.ai_app_name);
    r.ai_evidence = sanitize_display_text(&r.ai_evidence);
    r.c2pa_status = sanitize_display_text(&r.c2pa_status);
    r.provenance_chain = sanitize_display_text(&r.provenance_chain);
    r.streams_report = sanitize_display_text(&r.streams_report);
}

fn decode_utf16_bytes(bytes: &[u8], endian: Endian) -> String {
    let (use_le, payload) = if bytes.starts_with(&[0xFF, 0xFE]) {
        (true, &bytes[2..])
    } else if bytes.starts_with(&[0xFE, 0xFF]) {
        (false, &bytes[2..])
    } else {
        (matches!(endian, Endian::Little), bytes)
    };
    let units: Vec<u16> = payload
        .chunks_exact(2)
        .map(|c| {
            if use_le {
                u16::from_le_bytes([c[0], c[1]])
            } else {
                u16::from_be_bytes([c[0], c[1]])
            }
        })
        .take_while(|&u| u != 0)
        .collect();
    sanitize_display_text(&String::from_utf16_lossy(&units))
}

fn decode_user_comment(slice: &[u8], endian: Endian) -> String {
    if slice.starts_with(b"UNICODE\0") {
        decode_utf16_bytes(&slice[8..], endian)
    } else if slice.starts_with(b"ASCII\0\0\0") || slice.starts_with(b"JIS\0\0\0\0\0") {
        sanitize_display_text(&String::from_utf8_lossy(&slice[8..]))
    } else {
        sanitize_display_text(&String::from_utf8_lossy(slice))
    }
}

fn fill_defaults(r: &mut ExifReport) {
    let dash = |s: &mut String| {
        if s.trim().is_empty() {
            *s = "-".to_string();
        }
    };
    dash(&mut r.container_format);
    dash(&mut r.hdr_info);
    dash(&mut r.recorded_date);
    dash(&mut r.encoded_date);
    dash(&mut r.mastered_date);
    dash(&mut r.recorded_location);
    dash(&mut r.writing_app);
    dash(&mut r.writing_hardware);
    dash(&mut r.camera_make);
    dash(&mut r.camera_model);
    dash(&mut r.lens);
    dash(&mut r.iso_speed);
    dash(&mut r.aperture);
    dash(&mut r.shutter_speed);
    dash(&mut r.exposure_mode);
    dash(&mut r.exposure_bias);
    dash(&mut r.focal_length);
    dash(&mut r.focal_length_35mm);
    dash(&mut r.flash);
    dash(&mut r.white_balance);
    dash(&mut r.date_taken);
    dash(&mut r.software_app);
    dash(&mut r.artist_copyright);
    dash(&mut r.gps_coordinates);
    dash(&mut r.gps_altitude);
    dash(&mut r.c2pa_status);
    dash(&mut r.provenance_chain);
    dash(&mut r.streams_report);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_synthetic_jpeg_exif_and_gps() {
        let mut tiff = Vec::new();
        tiff.extend_from_slice(b"II\x2A\x00");
        tiff.extend_from_slice(&8u32.to_le_bytes());

        tiff.extend_from_slice(&3u16.to_le_bytes());
        tiff.extend_from_slice(&0x010Fu16.to_le_bytes());
        tiff.extend_from_slice(&2u16.to_le_bytes());
        tiff.extend_from_slice(&8u32.to_le_bytes());
        tiff.extend_from_slice(&50u32.to_le_bytes());
        tiff.extend_from_slice(&0x0131u16.to_le_bytes());
        tiff.extend_from_slice(&2u16.to_le_bytes());
        tiff.extend_from_slice(&12u32.to_le_bytes());
        tiff.extend_from_slice(&58u32.to_le_bytes());
        tiff.extend_from_slice(&0x8825u16.to_le_bytes());
        tiff.extend_from_slice(&4u16.to_le_bytes());
        tiff.extend_from_slice(&1u32.to_le_bytes());
        tiff.extend_from_slice(&70u32.to_le_bytes());
        tiff.extend_from_slice(&0u32.to_le_bytes());

        tiff.extend_from_slice(b"NusaCam\0");
        tiff.extend_from_slice(b"PhotoStudio\0");

        tiff.extend_from_slice(&4u16.to_le_bytes());
        tiff.extend_from_slice(&0x0001u16.to_le_bytes());
        tiff.extend_from_slice(&2u16.to_le_bytes());
        tiff.extend_from_slice(&2u32.to_le_bytes());
        tiff.extend_from_slice(b"S\0\0\0");
        tiff.extend_from_slice(&0x0002u16.to_le_bytes());
        tiff.extend_from_slice(&5u16.to_le_bytes());
        tiff.extend_from_slice(&3u32.to_le_bytes());
        tiff.extend_from_slice(&124u32.to_le_bytes());
        tiff.extend_from_slice(&0x0003u16.to_le_bytes());
        tiff.extend_from_slice(&2u16.to_le_bytes());
        tiff.extend_from_slice(&2u32.to_le_bytes());
        tiff.extend_from_slice(b"E\0\0\0");
        tiff.extend_from_slice(&0x0004u16.to_le_bytes());
        tiff.extend_from_slice(&5u16.to_le_bytes());
        tiff.extend_from_slice(&3u32.to_le_bytes());
        tiff.extend_from_slice(&148u32.to_le_bytes());
        tiff.extend_from_slice(&0u32.to_le_bytes());

        for (n, d) in [(6u32, 1u32), (30, 1), (0, 1)] {
            tiff.extend_from_slice(&n.to_le_bytes());
            tiff.extend_from_slice(&d.to_le_bytes());
        }
        for (n, d) in [(106u32, 1u32), (30, 1), (0, 1)] {
            tiff.extend_from_slice(&n.to_le_bytes());
            tiff.extend_from_slice(&d.to_le_bytes());
        }

        let mut report = ExifReport::default();
        let mut blobs = Vec::new();
        let mut raw = Vec::new();
        let _ = parse_tiff_exif(&tiff, &mut report, &mut blobs, &mut raw);

        assert_eq!(report.camera_make, "NusaCam");
        assert_eq!(report.software_app, "PhotoStudio");
        assert!(report.has_gps);
        assert_eq!(report.gps_coordinates, "-6.500000, 106.500000");
        assert_eq!(
            report.google_maps_url,
            "https://www.google.com/maps?q=-6.500000,106.500000"
        );
        assert!(report.recorded_location.contains("6°30'00.000000\"S"));
    }

    #[test]
    fn detects_ai_and_c2pa_provenance_chain() {
        let mut report = ExifReport::default();
        let c2pa_payload =
            b"jumb c2pa.claim Adobe Firefly trainedAlgorithmicMedia c2pa.created c2pa.edited c2pa.color_adjustments"
                .to_vec();
        let blobs = vec![
            "parameters: a serene mountain lake\nNegative prompt: blur\nSteps: 30, Sampler: Euler a, CFG scale: 7".to_string(),
        ];
        build_provenance_chain(&[], &[c2pa_payload.clone()], &blobs, &mut report);
        assert!(report.c2pa_present);
        assert!(report.provenance_chain.contains("Adobe Firefly"));
        assert!(report.provenance_chain.contains("c2pa.created"));
        assert!(report.provenance_chain.contains("c2pa.edited"));

        detect_ai_metadata(&[], &[c2pa_payload], &blobs, "", &mut report);
        assert!(report.ai_detected);
        assert!(report.ai_app_name.contains("Stable Diffusion"));
        assert!(report.ai_app_name.contains("Adobe Firefly"));
    }

    #[test]
    fn detects_ultrahdr_gainmap_in_jpeg_bytes() {
        // Minimal JPEG with XMP APP1 containing hdrgm:Version
        let xmp_header = b"http://ns.adobe.com/xap/1.0/\0";
        let xmp_body = b"<x:xmpmeta><rdf:Description hdrgm:Version=\"1.0\" Item:Semantic=\"GainMap\"/></x:xmpmeta>";
        let seg_len = (2 + xmp_header.len() + xmp_body.len()) as u16;
        let mut jpg = vec![0xFF, 0xD8, 0xFF, 0xE1];
        jpg.extend_from_slice(&seg_len.to_be_bytes());
        jpg.extend_from_slice(xmp_header);
        jpg.extend_from_slice(xmp_body);
        jpg.extend_from_slice(&[0xFF, 0xD9]);

        assert!(detect_hdr_in_bytes(&jpg).is_some());
    }
}
