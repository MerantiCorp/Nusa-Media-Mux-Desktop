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
//! 2. On Windows targets (`CARGO_CFG_TARGET_OS == "windows"`), compiles the Win32 resource
//!    script (`assets/nmx.rc` -> `assets/nmx-icon.ico`) into a COFF object (`nmx_res.o`)
//!    using `windres` and links it into `NusaMediaMux.exe` so the executable carries the app icon.

use std::env;
use std::path::PathBuf;
use std::process::Command;

/// Candidate `windres` executables searched in order when building on Windows.
///
/// **Developer Note:** Adjust the first path below to match the `w64devkit` or
/// `MinGW-w64` installation directory on your machine (or ensure `windres` /
/// `x86_64-w64-mingw32-windres` is available in your system `PATH`).
const WINDRES_CANDIDATES: &[&str] = &[
    r"D:\ProgramData\Applications\w64devkit\bin\windres.exe",
    "windres",
    "x86_64-w64-mingw32-windres",
];

/// Cargo build entrypoint: compiles Slint UI files and embeds the Windows `.exe` icon.
fn main() {
    slint_build::compile("ui/appwindow.slint").unwrap();

    println!("cargo:rerun-if-changed=assets/nmx-icon.svg");
    println!("cargo:rerun-if-changed=assets/nmx-icon.ico");
    println!("cargo:rerun-if-changed=assets/nmx.rc");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_windows_icon();
    }
}

/// Compiles `assets/nmx.rc` into a COFF resource object via `windres` and instructs
/// Cargo/rustc to link it into the final Windows executable.
fn embed_windows_icon() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let res_path = out_dir.join("nmx_res.o");

    for bin in WINDRES_CANDIDATES {
        if let Ok(status) = Command::new(bin)
            .args([
                "-i",
                "assets/nmx.rc",
                "-O",
                "coff",
                "-o",
                &res_path.to_string_lossy(),
            ])
            .status()
        {
            if status.success() {
                println!("cargo:rustc-link-arg={}", res_path.display());
                break;
            }
        }
    }
}
