/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! Application identity, version, and licensing metadata for Nusa Media Mux.
//!
//! Centralizes static constants shared between the Rust backend, Slint About
//! dialog (`ui/about.slint`), MCP server handshake, and OS configuration folders.

/// Human-readable application title displayed in window headers and About dialog.
pub const APP_NAME: &str = "Nusa Media Mux";
/// Semantic version sourced from `Cargo.toml` at compile time.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Release/build date string shown in the About dialog.
pub const BUILD_DATE: &str = "2026-12-23";
/// Organization / developer name displayed in the About dialog.
pub const DEVELOPER: &str = "PT. Meranti Corporation, Arstend";
/// Software license identifier displayed in the About dialog.
pub const LICENSE_NAME: &str = "PolyForm Noncommercial License 1.0.0";
/// Relative source path to the SVG application icon (for developer reference).
#[allow(dead_code)]
pub const APP_ICON_PATH: &str = "assets/nmx-icon.svg";
/// Embedded SVG icon bytes compiled directly into the executable binary.
pub const APP_ICON_SVG: &[u8] = include_bytes!("../assets/nmx-icon.svg");

/// Metadata block retained in `.rodata` of Linux/FreeBSD ELF binaries (even when `strip = true`)
/// so tools like `strings` can inspect application name, company, description, version, and license.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
#[used]
#[allow(dead_code)]
pub static ELF_METADATA: &str = concat!(
    "Name=Nusa Media Mux\0",
    "Version=", env!("CARGO_PKG_VERSION"), "\0",
    "Company=PT. Meranti Corporation\0",
    "Description=Nusa Media Mux - Cross-platform Media Converter & Audio Separator\0",
    "Copyright=Copyright (c) 2026 PT. Meranti Corporation & Arstend\0",
    "License=PolyForm Noncommercial License 1.0.0\0",
);

/// Decodes the embedded SVG icon bytes into a [`slint::Image`] with no runtime file dependency.
pub fn load_app_icon() -> slint::Image {
    slint::Image::load_from_svg_data(APP_ICON_SVG).unwrap_or_default()
}
