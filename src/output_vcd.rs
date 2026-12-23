/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! VCD (`.DAT`) M2F2 MPEG frame extraction (IsoBuster / VCDGear style),
//! bad-sector recovery decisions (`Retry`, `Ignore`, `Ignore All`, `Cancel`),
//! and optional FFmpeg remux (`Repair Timestamps`) / conversion argument building.

use std::fs::{self, File};
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::logviewer::{LogSource, LogStore};
use crate::output_video;
use crate::OutputEncodingConfig;

/// Standard RIFF CDXA header length at the start of Windows/VCD `.DAT` files.
pub const RIFF_CDXA_HEADER_LEN: u64 = 44;
/// Raw CD-ROM XA sector size in bytes.
pub const SECTOR_SIZE: usize = 2352;
/// Byte offset of the MPEG payload within a Mode 2 Form 2 sector.
pub const M2F2_PAYLOAD_OFFSET: usize = 24;
/// Length of the MPEG payload within a Mode 2 Form 2 sector.
pub const M2F2_PAYLOAD_LEN: usize = 2324;
/// CD-ROM XA sync pattern (12 bytes at the start of every 2352-byte sector).
const CD_SYNC: [u8; 12] = [
    0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00,
];

/// User decision returned from the "Bad Sector Detected" dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadSectorAction {
    Retry,
    Ignore,
    IgnoreAll,
    Cancel,
}

/// Statistics returned after an M2F2 MPEG extraction pass.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExtractStats {
    pub total_sectors: u64,
    pub extracted_sectors: u64,
    pub skipped_sectors: u64,
    pub bad_sectors: u64,
}

/// Failure reason returned by [`extract_m2f2_mpeg`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtractError {
    Cancelled,
    Io(String),
}

/// Builds a default [`OutputEncodingConfig`] for VCD `.DAT` extraction (`mpg`, passthrough).
pub fn default_vcd_config(source_path: &str, default_hw: &str) -> OutputEncodingConfig {
    let mut cfg = output_video::default_video_config(source_path, default_hw);
    cfg.media_kind = "Video".into();
    cfg.output_format = "mpg".into();
    cfg.video_encoder = "Passthrough / Copy".into();
    cfg.audio_encoder = "Passthrough / Copy".into();
    cfg.hw_accel = "None (Software only)".into();
    cfg.color_space = "Auto (Follow Source)".into();
    cfg.repair_timestamps = false;
    cfg.stem_vocal_instrument = false;
    cfg.karaoke_lr_channel = false;
    cfg
}

/// Determines whether FFmpeg needs to run after extracting M2F2 MPEG frames from `.DAT`.
///
/// - Video + MPG + `!repair_timestamps`: pure Rust extraction (no FFmpeg needed).
/// - Video + MPG + `repair_timestamps`: extract to `.tmp`, then FFmpeg remux (`"Remuxing"`).
/// - Video + non-MPG or Audio: extract to `.tmp`, then FFmpeg convert/remux (`"Converting"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VcdPostStep {
    None,
    Remux,
    Convert,
}

pub fn post_extraction_step(cfg: &OutputEncodingConfig) -> VcdPostStep {
    if cfg.media_kind == "Audio" {
        VcdPostStep::Convert
    } else if cfg.output_format.eq_ignore_ascii_case("mpg") {
        if cfg.repair_timestamps {
            VcdPostStep::Remux
        } else {
            VcdPostStep::None
        }
    } else {
        VcdPostStep::Convert
    }
}

/// Computes the temporary `.mpg.tmp` path corresponding to `source_path` / `dest_path`.
///
/// Example: `C:\out\AVSEQ01.mpg` -> `C:\out\AVSEQ01.mpg.tmp`,
/// `C:\out\AVSEQ01.mp4` -> `C:\out\AVSEQ01.mpg.tmp`.
pub fn temp_mpg_path_for(dest_path: &str) -> PathBuf {
    let dest = Path::new(dest_path);
    let parent = dest.parent().unwrap_or_else(|| Path::new("."));
    let stem = dest
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("vcd_extract");
    parent.join(format!("{stem}.mpg.tmp"))
}

/// Removes a temporary `.tmp` file if it exists, logging the cleanup.
pub fn remove_temp_file(tmp_path: &Path, log_store: &LogStore) {
    if tmp_path.exists() {
        match fs::remove_file(tmp_path) {
            Ok(_) => log_store.append(
                LogSource::Vcd,
                format!("Deleted temporary file: {}", tmp_path.display()),
            ),
            Err(e) => log_store.append(
                LogSource::Vcd,
                format!(
                    "Failed to delete temporary file {}: {e}",
                    tmp_path.display()
                ),
            ),
        }
    }
}

/// Builds FFmpeg CLI arguments for `"Repair Timestamps"` remux (`-c copy`).
pub fn build_vcd_remux_args(tmp_mpg: &str, output: &str) -> Vec<String> {
    vec![
        "-y".to_string(),
        "-fflags".to_string(),
        "+genpts".to_string(),
        "-i".to_string(),
        tmp_mpg.to_string(),
        "-c".to_string(),
        "copy".to_string(),
        output.to_string(),
    ]
}

/// Checks whether the first 12 bytes start with `RIFF` and bytes 8..12 equal `CDXA`.
pub fn has_riff_cdxa_header(header: &[u8]) -> bool {
    header.len() >= 12 && &header[0..4] == b"RIFF" && &header[8..12] == b"CDXA"
}

/// Returns `Some(&sector[24..2348])` if `sector` is a valid non-empty Mode 2 Form 2 MPEG sector.
pub fn filter_m2f2_payload(sector: &[u8]) -> Option<&[u8]> {
    if sector.len() < SECTOR_SIZE {
        return None;
    }
    if sector[0..12] != CD_SYNC {
        return None;
    }
    // Mode byte at offset 15 must be 0x02 (CD-ROM XA Mode 2)
    if sector[15] != 0x02 {
        return None;
    }
    // Subheader submode byte at offset 18: bit 5 (0x20) marks Form 2 (2324-byte user payload)
    if (sector[18] & 0x20) == 0 {
        return None;
    }
    let payload = &sector[M2F2_PAYLOAD_OFFSET..M2F2_PAYLOAD_OFFSET + M2F2_PAYLOAD_LEN];
    // Skip empty (all-zero) sectors
    if payload.iter().all(|&b| b == 0) {
        return None;
    }
    // Skip non-MPEG control/empty Form 2 sectors that have neither Video/Audio submode flags
    // nor any MPEG-1/2 start code prefix (0x00 0x00 0x01).
    let submode_av = (sector[18] & 0x06) != 0;
    if !submode_av && !payload.windows(3).any(|w| w == [0x00, 0x00, 0x01]) {
        return None;
    }
    Some(payload)
}

/// Extracts M2F2 MPEG frames from a VCD `.DAT` file to `output_path`.
///
/// Behavior matches IsoBuster / VCDGear *"Extract but filter only M2F2 MPEG frames"*:
/// strips the optional 44-byte RIFF CDXA header, reads 2352-byte sectors sequentially,
/// extracts the 2324-byte MPEG payload at offset 24, and skips empty/non-MPEG sectors.
#[allow(clippy::too_many_arguments)]
pub fn extract_m2f2_mpeg<FProg, FBad>(
    source_path: &Path,
    output_path: &Path,
    stop_flag: &AtomicBool,
    ignore_all: &AtomicBool,
    log_store: &LogStore,
    mut on_progress: FProg,
    mut on_bad_sector: FBad,
) -> Result<ExtractStats, ExtractError>
where
    FProg: FnMut(f32),
    FBad: FnMut(u64, u64, &str) -> BadSectorAction,
{
    log_store.append(
        LogSource::Vcd,
        format!(
            "Starting M2F2 MPEG extraction: {} -> {}",
            source_path.display(),
            output_path.display()
        ),
    );

    let mut input = File::open(source_path).map_err(|e| {
        ExtractError::Io(format!(
            "Failed to open VCD source '{}': {e}",
            source_path.display()
        ))
    })?;

    let file_len = input
        .metadata()
        .map_err(|e| ExtractError::Io(format!("Failed to stat VCD source: {e}")))?
        .len();

    let mut header = [0u8; RIFF_CDXA_HEADER_LEN as usize];
    let mut header_read = 0usize;
    while header_read < header.len() {
        match input.read(&mut header[header_read..]) {
            Ok(0) => break,
            Ok(n) => header_read += n,
            Err(e) => {
                return Err(ExtractError::Io(format!(
                    "Failed to read VCD header from '{}': {e}",
                    source_path.display()
                )));
            }
        }
    }

    let start_offset = if header_read >= 44 && has_riff_cdxa_header(&header) {
        log_store.append(
            LogSource::Vcd,
            "Detected 44-byte RIFF CDXA header; stripping header before filtering M2F2 sectors.",
        );
        RIFF_CDXA_HEADER_LEN
    } else {
        0
    };

    let data_len = file_len.saturating_sub(start_offset);
    let total_sectors = data_len / (SECTOR_SIZE as u64);
    let mut stats = ExtractStats {
        total_sectors,
        ..Default::default()
    };

    if let Some(parent) = output_path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }
    let out_file = File::create(output_path).map_err(|e| {
        ExtractError::Io(format!(
            "Failed to create output file '{}': {e}",
            output_path.display()
        ))
    })?;
    let mut writer = BufWriter::with_capacity(256 * 1024, out_file);

    let mut sector_buf = [0u8; SECTOR_SIZE];
    let mut sector_idx: u64 = 0;
    let mut last_progress = Instant::now() - Duration::from_secs(1);

    while sector_idx < total_sectors {
        if stop_flag.load(Ordering::SeqCst) {
            drop(writer);
            return Err(ExtractError::Cancelled);
        }

        let byte_offset = start_offset + sector_idx * (SECTOR_SIZE as u64);
        if let Err(e) = input.seek(SeekFrom::Start(byte_offset)) {
            let err_msg = format!("Seek error at sector {sector_idx} (offset {byte_offset}): {e}");
            log_store.append(LogSource::Vcd, &err_msg);
            if ignore_all.load(Ordering::SeqCst) {
                stats.bad_sectors += 1;
                stats.skipped_sectors += 1;
                sector_idx += 1;
                continue;
            }
            match on_bad_sector(sector_idx, byte_offset, &err_msg) {
                BadSectorAction::Retry => {
                    log_store.append(
                        LogSource::Vcd,
                        format!("Retrying sector {sector_idx} (offset {byte_offset})."),
                    );
                    continue;
                }
                BadSectorAction::Ignore => {
                    stats.bad_sectors += 1;
                    stats.skipped_sectors += 1;
                    log_store.append(
                        LogSource::Vcd,
                        format!("Ignored bad sector {sector_idx} (offset {byte_offset})."),
                    );
                    sector_idx += 1;
                    continue;
                }
                BadSectorAction::IgnoreAll => {
                    ignore_all.store(true, Ordering::SeqCst);
                    stats.bad_sectors += 1;
                    stats.skipped_sectors += 1;
                    log_store.append(
                        LogSource::Vcd,
                        format!(
                            "Ignore All enabled; skipping bad sector {sector_idx} and subsequent bad sectors for this session."
                        ),
                    );
                    sector_idx += 1;
                    continue;
                }
                BadSectorAction::Cancel => {
                    log_store.append(
                        LogSource::Vcd,
                        format!("Extraction cancelled at bad sector {sector_idx}."),
                    );
                    drop(writer);
                    return Err(ExtractError::Cancelled);
                }
            }
        }

        let mut read_total = 0usize;
        let mut read_err: Option<std::io::Error> = None;
        while read_total < SECTOR_SIZE {
            match input.read(&mut sector_buf[read_total..]) {
                Ok(0) => break,
                Ok(n) => read_total += n,
                Err(e) => {
                    read_err = Some(e);
                    break;
                }
            }
        }

        if let Some(e) = read_err {
            let err_msg =
                format!("Read error at sector {sector_idx} (byte offset {byte_offset}): {e}");
            log_store.append(LogSource::Vcd, &err_msg);
            if ignore_all.load(Ordering::SeqCst) {
                stats.bad_sectors += 1;
                stats.skipped_sectors += 1;
                sector_idx += 1;
                continue;
            }
            match on_bad_sector(sector_idx, byte_offset, &err_msg) {
                BadSectorAction::Retry => {
                    log_store.append(
                        LogSource::Vcd,
                        format!("Retrying sector {sector_idx} (byte offset {byte_offset})."),
                    );
                    continue;
                }
                BadSectorAction::Ignore => {
                    stats.bad_sectors += 1;
                    stats.skipped_sectors += 1;
                    log_store.append(
                        LogSource::Vcd,
                        format!("Ignored bad sector {sector_idx} (byte offset {byte_offset})."),
                    );
                    sector_idx += 1;
                    continue;
                }
                BadSectorAction::IgnoreAll => {
                    ignore_all.store(true, Ordering::SeqCst);
                    stats.bad_sectors += 1;
                    stats.skipped_sectors += 1;
                    log_store.append(
                        LogSource::Vcd,
                        format!(
                            "Ignore All enabled; skipping bad sector {sector_idx} and subsequent bad sectors for this session."
                        ),
                    );
                    sector_idx += 1;
                    continue;
                }
                BadSectorAction::Cancel => {
                    log_store.append(
                        LogSource::Vcd,
                        format!("Extraction cancelled at bad sector {sector_idx}."),
                    );
                    drop(writer);
                    return Err(ExtractError::Cancelled);
                }
            }
        }

        if read_total < SECTOR_SIZE {
            break;
        }

        if let Some(payload) = filter_m2f2_payload(&sector_buf) {
            writer.write_all(payload).map_err(|e| {
                ExtractError::Io(format!(
                    "Failed to write extracted MPEG data to '{}': {e}",
                    output_path.display()
                ))
            })?;
            stats.extracted_sectors += 1;
        } else {
            stats.skipped_sectors += 1;
        }

        sector_idx += 1;
        if total_sectors > 0 && last_progress.elapsed() >= Duration::from_millis(120) {
            last_progress = Instant::now();
            let pct = (sector_idx as f32 / total_sectors as f32).clamp(0.0, 0.99);
            on_progress(pct);
        }
    }

    writer.flush().map_err(|e| {
        ExtractError::Io(format!(
            "Failed to flush output file '{}': {e}",
            output_path.display()
        ))
    })?;

    log_store.append(
        LogSource::Vcd,
        format!(
            "M2F2 extraction finished: {} extracted, {} skipped, {} bad sector(s) out of {} total sector(s).",
            stats.extracted_sectors, stats.skipped_sectors, stats.bad_sectors, stats.total_sectors
        ),
    );
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_riff_header() -> Vec<u8> {
        let mut h = vec![0u8; 44];
        h[0..4].copy_from_slice(b"RIFF");
        h[8..12].copy_from_slice(b"CDXA");
        h
    }

    fn make_m2f2_sector(submode: u8, payload_fill: u8, include_mpeg_start: bool) -> Vec<u8> {
        let mut s = vec![0u8; SECTOR_SIZE];
        s[0..12].copy_from_slice(&CD_SYNC);
        s[15] = 0x02; // Mode 2
        s[18] = submode;
        s[24..24 + M2F2_PAYLOAD_LEN].fill(payload_fill);
        if include_mpeg_start {
            s[24] = 0x00;
            s[25] = 0x00;
            s[26] = 0x01;
            s[27] = 0xBA;
        }
        s
    }

    #[test]
    fn extracts_only_m2f2_mpeg_frames_and_strips_riff_header() {
        let dir = std::env::temp_dir().join(format!("nmx_vcd_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("AVSEQ01.DAT");
        let dst = dir.join("AVSEQ01.mpg");

        let mut dat = make_riff_header();
        // Sector 0: valid M2F2 Video sector (submode 0x62 = Form2 + Video)
        dat.extend_from_slice(&make_m2f2_sector(0x62, 0xAA, true));
        // Sector 1: empty all-zero M2F2 sector (must skip)
        dat.extend_from_slice(&make_m2f2_sector(0x20, 0x00, false));
        // Sector 2: Form 1 non-M2F2 sector (must skip)
        dat.extend_from_slice(&make_m2f2_sector(0x08, 0xBB, true));
        // Sector 3: valid M2F2 Audio sector (submode 0x64 = Form2 + Audio)
        dat.extend_from_slice(&make_m2f2_sector(0x64, 0xCC, false));
        fs::write(&src, &dat).unwrap();

        let stop = AtomicBool::new(false);
        let ignore_all = AtomicBool::new(false);
        let log = LogStore::new();
        let stats = extract_m2f2_mpeg(
            &src,
            &dst,
            &stop,
            &ignore_all,
            &log,
            |_| {},
            |_, _, _| BadSectorAction::Cancel,
        )
        .unwrap();

        assert_eq!(stats.total_sectors, 4);
        assert_eq!(stats.extracted_sectors, 2);
        assert_eq!(stats.skipped_sectors, 2);
        assert_eq!(stats.bad_sectors, 0);

        let out_bytes = fs::read(&dst).unwrap();
        assert_eq!(out_bytes.len(), 2 * M2F2_PAYLOAD_LEN);
        assert_eq!(&out_bytes[0..4], &[0x00, 0x00, 0x01, 0xBA]);
        assert_eq!(out_bytes[M2F2_PAYLOAD_LEN], 0xCC);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn post_step_and_temp_path_match_rules() {
        let mut cfg = default_vcd_config("AVSEQ01.DAT", "None (Software only)");
        assert_eq!(post_extraction_step(&cfg), VcdPostStep::None);

        cfg.repair_timestamps = true;
        assert_eq!(post_extraction_step(&cfg), VcdPostStep::Remux);

        cfg.repair_timestamps = false;
        cfg.output_format = "mp4".into();
        assert_eq!(post_extraction_step(&cfg), VcdPostStep::Convert);

        cfg.media_kind = "Audio".into();
        cfg.output_format = "mp3".into();
        assert_eq!(post_extraction_step(&cfg), VcdPostStep::Convert);

        assert_eq!(
            temp_mpg_path_for("D:\\out\\AVSEQ01.mp4"),
            PathBuf::from("D:\\out\\AVSEQ01.mpg.tmp")
        );
        assert_eq!(
            temp_mpg_path_for("D:\\out\\AVSEQ01.mpg"),
            PathBuf::from("D:\\out\\AVSEQ01.mpg.tmp")
        );
    }
}
