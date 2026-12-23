# Changelog

All notable changes to **Nusa Media Mux (NMX)** are documented in this file.

## [v0.2.0b] - 2026-12-23 (Beta)

### Added
- **Multi-Platform GitHub Actions Workflow (`.github/workflows/build-apple.yml`)**: Expanded workflow matrix to build release binaries for **macOS** (`x86_64`, `aarch64`), **Windows** (`x86_64`, `aarch64` MSVC), **Linux** (`x86_64`, `aarch64`), and **FreeBSD** (`x86_64`, `aarch64` via `vmactions/freebsd-vm@v1`).
- **VCD (`.DAT`) M2F2 MPEG Extraction & UI (`src/output_vcd.rs`, `ui/output_vcd.slint`, `ui/appwindow.slint`, `src/windows.rs`, `src/render.rs`, `src/main.rs`)**:
  - Added **VCD files** option (`add.vcd-files`) to both the toolbar **Add Sources** dropdown and **File -> Add Sources** submenu to pick `.DAT` files and open `OutputVcdWindow`.
  - Implemented IsoBuster / VCDGear-style binary M2F2 MPEG frame extraction (`extract_m2f2_mpeg`): strips the 44-byte `RIFF CDXA` header when present, reads 2352-byte Mode 2 Form 2 sectors, extracts the 2324-byte MPEG payload at offset 24, and skips empty/non-MPEG sectors.
  - Added **Repair Timestamps** (`en`) / **Perbaikan Stempel Waktu** (`id`) checkbox (`output.repair-timestamps`) below the FPS row in `output_vcd.slint` (and removed Karaoke & Vocal Separation from VCD output).
  - Extraction routing: Video + MPG without **Repair Timestamps** extracts directly in Rust without FFmpeg; Video + MPG with **Repair Timestamps** extracts to `.mpg.tmp` and remuxes via FFmpeg (`-fflags +genpts -c copy`, status `Remuxing`); non-MPG Video or Audio extracts to `.mpg.tmp` and converts via FFmpeg (status `Converting`), always deleting `.tmp` afterward.
  - Added **Bad Sector Detected** modal dialog with **Retry** (green), **Ignore** (yellow), **Ignore All** (yellow, persists for the current session), and **Cancel** (red, marks item `Cancelled` and removes `.tmp`), plus `Extracting` / `Remuxing` / `Converting` / `Cancelled` queue statuses.
  - Added `LogSource::Vcd` (`"VCD"`) to `LogStore` and `ui/logviewer.slint` filter dropdown so extraction, bad-sector events, and `.tmp` cleanup are logged in Log Viewer and echoed to the terminal when `enable_debugging=true`.
- **Linux / WSL2 File, Folder & Clipboard Pickers (`src/settings.rs`)**: Added `linux_dialog` (`zenity`, `kdialog`, `yad`, and `python3` `tkinter` fallback for file/folder dialogs; `wl-paste`, `xclip`, and `xsel` for clipboard reading) so Browse and Paste work natively on Linux and WSL2.
- **YouTube Video Codec Selection (`src/output_youtube.rs`)**: Wired the **Video Encoder** option (`H.264 (x264)`, `VP9`, `AV1`, `H.265 (HEVC)`, `Passthrough / Copy`) in `build_ytdlp_download_args` so `yt-dlp` selects the requested codec (e.g., `bv*[vcodec^=avc1]+ba[ext=m4a]/b[vcodec^=avc1]` for H.264, `-S vcodec:vp9` for VP9, `-S vcodec:av01` for AV1) instead of defaulting to AV1.
- **Application Exit Logging (`src/main.rs`)**: Added `LogSource::System` log entries in `cleanup_on_exit` (`window close`, `File -> Exit`, `Systray -> Exit`) and after `ui.run()` so application shutdown is visible when `enable_debugging=true`.

### Fixed
- **CPU-Only / Unsupported GPU Startup Fallback (`src/main.rs`)**: Updated `run_gui()` to automatically fall back to Slint's software renderer (`SLINT_BACKEND=winit-software` via `BackendSelector`) if default OpenGL initialization fails, supporting both GPU-accelerated and CPU-only devices without manual environment variables.
- **Full Destination Storage Crash Prevention (`src/render.rs`)**: Added `available_disk_bytes()` / `check_destination_storage()` pre-flight checks before starting FFmpeg or YT-DLP, removed panicking `.unwrap()` calls on worker `Mutex` locks, and ensured failed YouTube merges/downloads report **`Fail`** instead of crashing the application when destination storage reaches 0 bytes.
- **YouTube 4K Resolution Preservation on Codec Fallback (`src/output_youtube.rs`)**: Updated HEVC, AV1, and VP9 format fallbacks to use `bv*+ba/b` instead of `/b` so videos without a native HEVC stream (such as 4K YouTube videos) stay at their original 4K resolution rather than dropping to 480p SD.
- **Linux/macOS FFmpeg & YT-DLP File Picker Filter (`src/settings.rs`, `src/main.rs`)**: Updated `on_browse_ffmpeg`, `on_browse_ytdlp`, `on_prompt_browse_ffmpeg`, and `on_prompt_browse_ytdlp` to use `All Files (*)|*` on non-Windows platforms so extensionless `ffmpeg` and `yt-dlp` binaries can be selected, while keeping `.exe` filters on Windows.
- **MPG/VOB 4:3 Letterbox Padding for DVD / SVCD / VCD (`src/output_video.rs`)**: Added an anamorphic-aware `-vf` filter (`scale=<cw>:<ch>:force_original_aspect_ratio=decrease,pad=<cw>:<ch>:(ow-iw)/2:(oh-ih)/2:black,scale=<tw>:<th>,setdar=4/3`) for `DVD-NTSC` / `DVD-PAL` when **Aspect Ratio** is `4:3` and for all `SVCD-NTSC` / `SVCD-PAL` / `VCD-NTSC` / `VCD-PAL` encodes so non-4:3 sources get black letterbox/pillarbox bars instead of being stretched.
- **Build & Test Cleanup (`src/logviewer.rs`, `src/settings.rs`, `src/windows.rs`, `src/hardware_profile.rs`)**: Resolved leftover Git merge conflict markers and aligned commented `models_for_engine` assertions in `hardware_profile::tests`.

## [v0.1.2b] - 2026-12-17 (Beta)

### Fixed
- **Queue Edit State (`src/windows.rs`)**: Fixed a bug where closing an output/edit window (`OutputPhotoWindow`, `OutputAudioWindow`, `OutputVideoWindow`, `OutputYouTubeWindow`) via the system close (`X`) button without clicking **Cancel** left `editing_id` populated, causing the next added queue item to overwrite the previously edited entry. Added `on_close_requested` handlers to clear `editing_id` and `active_output_window`, and ensured non-edit opens always reset `editing_id`.
- **Windows 10 Compatibility & Renderer Fallback (`Cargo.toml`)**: Enabled Slint's `renderer-software` feature alongside the default `femtovg` OpenGL renderer so Windows 10 systems without full OpenGL 2.1+/3.0 driver support automatically fall back to software rendering instead of crashing silently after tray initialization.
- **Windows Debug Console & Output Redirection (`src/logviewer.rs`)**:
  - Updated `win_console::sync_console` to detect redirected `stdout` (`> startup_log.txt 2>&1` or pipes) and preserve the redirected handle instead of spawning a separate console window that produced 0-byte log files.
  - Updated console attachment to call `AttachConsole(ATTACH_PARENT_PROCESS)` first so debug logs appear in the active CMD/PowerShell terminal when launched from a shell, only falling back to `AllocConsole()` when launched without a parent console.
- **Crash & Startup Error Diagnostics (`src/main.rs`)**:
  - Added a global panic hook (`install_panic_hook`) and explicit `run_gui()` error handling that records fatal errors and panics to `%APPDATA%\NusaMediaMux\crash.log`, prints them to the attached console/`stderr`, shuts down the system tray icon cleanly on exit, and displays a native Win32 error dialog (`MessageBoxW`) instead of closing silently.
- **Instant Native File Dialogs Without Console Flash (`src/settings.rs`)**:
  - Replaced PowerShell WinForms file-picker spawning in `pick_file` and `pick_save_file` with native Win32 `GetOpenFileNameW` / `GetSaveFileNameW` (`comdlg32`), eliminating the empty terminal window and startup delay when clicking **Add Sources -> Photo / Audio / Video** in production builds with `enable_debugging=false`.
  - Added `CREATE_NO_WINDOW` (`0x08000000`) to `run_powershell_dialog` for folder/clipboard helpers.
- **Default `settings.ini` Initialization & `[VocalRemover]` Boolean Format (`src/settings.rs`)**:
  - Added `ensure_default_settings_file()` on startup to create the OS-standard `settings.ini` (e.g. `%APPDATA%\NusaMediaMux\settings.ini` on Windows) with default values if it does not yet exist.
  - Updated `format_ini` so `[VocalRemover] enable` is saved as `true` / `false` instead of `1` / `0`.
- **YouTube `yt-dlp` `--ffmpeg-location` Path Resolution (`src/settings.rs`, `src/output_youtube.rs`)**:
  - When `ytdlp_mode=system` and `ffmpeg_mode=system`, `resolve_ffmpeg_location_for_ytdlp` now locates the `ffmpeg` executable from `PATH` and passes its full path to `--ffmpeg-location` so `yt-dlp` can reliably find `ffmpeg` during downloads/merges.

## [v0.1.1] - 2026-12-14 (Beta)

### Added
- Initial pre-release of **Nusa Media Mux (NMX)** for Windows (`x86_64`) featuring FFmpeg Photo/Audio/Video transcoding, YT-DLP YouTube downloading, `audio-separator` vocal/instrument stem separation & Karaoke L/R muxing, EXIF/GPS/AI-content inspector, JSON localization (`en`, `id`), system tray integration, and MCP server (`--mcp`).
