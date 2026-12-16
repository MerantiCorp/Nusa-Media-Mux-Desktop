# Changelog

All notable changes to **Nusa Media Mux (NMX)** are documented in this file.

## [v0.1.2b] - 2026-12-17 (Beta)

### Fixed
- **Queue Edit State (`src/windows.rs`)**: Fixed a bug where closing an output/edit window (`OutputPhotoWindow`, `OutputAudioWindow`, `OutputVideoWindow`, `OutputYouTubeWindow`) via the system close (`X`) button without clicking **Cancel** left `editing_id` populated, causing the next added queue item to overwrite the previously edited entry. Added `on_close_requested` handlers to clear `editing_id` and `active_output_window`, and ensured non-edit opens always reset `editing_id`.
- **Windows 10 Compatibility & Renderer Fallback (`Cargo.toml`)**: Enabled Slint's `renderer-software` feature alongside the default `femtovg` OpenGL renderer so Windows 10 systems without full OpenGL 2.1+/3.0 driver support automatically fall back to software rendering instead of crashing silently after tray initialization.
- **Windows Debug Console & Output Redirection (`src/logviewer.rs`)**:
  - Updated `win_console::sync_console` to detect redirected `stdout` (`> startup_log.txt 2>&1` or pipes) and preserve the redirected handle instead of spawning a separate console window that produced 0-byte log files.
  - Updated console attachment to call `AttachConsole(ATTACH_PARENT_PROCESS)` first so debug logs appear in the active CMD/PowerShell terminal when launched from a shell, only falling back to `AllocConsole()` when launched without a parent console.
- **Crash & Startup Error Diagnostics (`src/main.rs`)**:
  - Added a global panic hook (`install_panic_hook`) and explicit `run_gui()` error handling that records fatal errors and panics to `%APPDATA%\NusaMediaMux\crash.log`, prints them to the attached console/`stderr`, shuts down the system tray icon cleanly on exit, and displays a native Win32 error dialog (`MessageBoxW`) instead of closing silently.

## [v0.1.1] - 2026-12-14 (Beta)

### Added
- Initial pre-release of **Nusa Media Mux (NMX)** for Windows (`x86_64`) featuring FFmpeg Photo/Audio/Video transcoding, YT-DLP YouTube downloading, `audio-separator` vocal/instrument stem separation & Karaoke L/R muxing, EXIF/GPS/AI-content inspector, JSON localization (`en`, `id`), system tray integration, and MCP server (`--mcp`).
