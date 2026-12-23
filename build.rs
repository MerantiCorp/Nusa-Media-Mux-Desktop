/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! Cargo build script for **Nusa Media Mux (NMX)**.
//!
//! Responsibilities:
//! 1. Compiles the declarative Slint UI entrypoint (`ui/appwindow.slint`) into Rust code.
//! 2. On Windows targets (`CARGO_CFG_TARGET_OS == "windows"`), uses `winresource` to embed
//!    the application icon (`assets/nmx-icon.ico`) and PE version/properties metadata from
//!    `Cargo.toml` (`[package.metadata.winresource]`: CompanyName, ProductName, FileDescription,
//!    LegalCopyright, OriginalFilename, Version) directly into `NusaMediaMux.exe`.
//! 3. On Linux / FreeBSD targets, emits a `cargo:rerun-if-changed` watch for
//!    `assets/NusaMediaMux.desktop` (metadata for desktop environments alongside the embedded
//!    metadata strings compiled into the ELF binary from `src/config.rs`).

use std::env;
use std::path::Path;

/// Candidate `windres` / `ar` executables for MinGW-w64 (`x86_64-pc-windows-gnu`).
const WINDRES_CANDIDATES: &[&str] = &[
    r"D:\ProgramData\Applications\w64devkit\bin\windres.exe",
    "windres",
    "x86_64-w64-mingw32-windres",
];

const AR_CANDIDATES: &[&str] = &[
    r"D:\ProgramData\Applications\w64devkit\bin\ar.exe",
    "ar",
    "x86_64-w64-mingw32-ar",
];

/// Cargo build entrypoint.
fn main() {
    slint_build::compile("ui/appwindow.slint").unwrap();

    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=assets/nmx-icon.svg");
    println!("cargo:rerun-if-changed=assets/nmx-icon.ico");
    println!("cargo:rerun-if-changed=assets/nmx.rc");
    println!("cargo:rerun-if-changed=assets/NusaMediaMux.desktop");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "windows" {
        embed_windows_resources();
    }
}

/// Embeds the Windows icon and PE VersionInfo metadata (`CompanyName`, `ProductName`,
/// `FileDescription`, `LegalCopyright`, `OriginalFilename`, `InternalName`, version)
/// into `NusaMediaMux.exe` using `winresource`.
fn embed_windows_resources() {
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/nmx-icon.ico");
    res.set("InternalName", "NusaMediaMux");

    // On MinGW-w64 builds, point winresource at the local w64devkit toolchain if present.
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        for bin in WINDRES_CANDIDATES {
            if Path::new(bin).is_file() {
                res.set_windres_path(bin);
                break;
            }
        }
        for bin in AR_CANDIDATES {
            if Path::new(bin).is_file() {
                res.set_ar_path(bin);
                break;
            }
        }
    }

    if let Err(e) = res.compile() {
        println!("cargo:warning=Failed to embed Windows resources via winresource: {e}");
    }
}
