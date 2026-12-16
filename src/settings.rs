/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! Persistent application settings (`settings.ini`), `cookies.txt` management,
//! bundled/external tool binary resolution, and native OS file/folder pickers.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use slint::ComponentHandle;

use crate::{hardware_profile, i18n, AppSettingsConfig, AppWindow};

const APP_DIR_NAME: &str = "NusaMediaMux";
const SETTINGS_FILE: &str = "settings.ini";
const COOKIES_FILE: &str = "cookies.txt";

/// Returns the OS-standard application configuration directory.
pub fn config_app_dir() -> PathBuf {
    config_base_dir().join(APP_DIR_NAME)
}

/// Returns the OS-standard configuration file path:
/// - Windows: `%APPDATA%\NusaMediaMux\settings.ini`
/// - macOS:   `~/Library/Application Support/NusaMediaMux/settings.ini`
/// - Linux:   `$XDG_CONFIG_HOME/NusaMediaMux/settings.ini` or `~/.config/NusaMediaMux/settings.ini`
pub fn settings_file_path() -> PathBuf {
    config_app_dir().join(SETTINGS_FILE)
}

/// Returns `<config_dir>/cookies.txt`.
pub fn cookies_file_path() -> PathBuf {
    config_app_dir().join(COOKIES_FILE)
}

/// Resolves the FFmpeg executable command or path (`"ffmpeg"` when `System`, custom path when `External`).
pub fn resolve_ffmpeg_bin(cfg: &AppSettingsConfig) -> String {
    if cfg.ffmpeg_mode == "System" || cfg.ffmpeg_mode.eq_ignore_ascii_case("system") {
        "ffmpeg".to_string()
    } else {
        cfg.ffmpeg_path.trim().to_string()
    }
}

/// Maps UI tool mode label to compact INI value (`system` or `external`).
pub fn tool_mode_to_ini(val: &str) -> &'static str {
    match val.trim().to_ascii_lowercase().as_str() {
        "system" | "built-in / bundled" | "bundled" => "system",
        _ => "external",
    }
}

/// Maps compact INI tool mode (`system` / `external`) to UI label.
pub fn tool_mode_from_ini(val: &str) -> &'static str {
    match val.trim().to_ascii_lowercase().as_str() {
        "external" | "external (custom path)" => "External (Custom Path)",
        _ => "System",
    }
}

/// Maps UI vocal remover engine label to compact INI value (`mdx-net`, `mdxc`, `demucs`, `vr`).
pub fn vocal_engine_to_ini(val: &str) -> &'static str {
    let low = val.trim().to_ascii_lowercase();
    if low == "mdxc" || low.starts_with("mdxc") || low.contains("roformer") {
        "mdxc"
    } else if low == "demucs" {
        "demucs"
    } else if low == "vr" || low.starts_with("vr ") {
        "vr"
    } else {
        "mdx-net"
    }
}

/// Maps compact INI vocal remover engine (`mdx-net`, `mdxc`, `demucs`, `vr`) to UI label.
pub fn vocal_engine_from_ini(val: &str) -> &'static str {
    let low = val.trim().to_ascii_lowercase();
    if low == "mdxc" || low.starts_with("mdxc") || low.contains("roformer") {
        "MDXC / Roformer (Ultra High Quality)"
    } else if low == "demucs" {
        "Demucs"
    } else if low == "vr" || low.starts_with("vr ") {
        "VR Arch"
    } else {
        "MDX-NET (Fast)"
    }
}

/// Maps UI cookies source label to compact INI value (`none`, `file`, `chrome`, ...).
pub fn cookies_from_to_ini(val: &str) -> &'static str {
    match val.trim().to_ascii_lowercase().as_str() {
        "" | "none" => "none",
        "file" => "file",
        "brave (brave)" | "brave" => "brave",
        "google chrome (chrome)" | "chrome" => "chrome",
        "chromium (chromium)" | "chromium" => "chromium",
        "microsoft edge (edge)" | "edge" => "edge",
        "mozilla firefox (firefox)" | "firefox" => "firefox",
        "opera (opera)" | "opera" => "opera",
        "safari (safari)" | "safari" => "safari",
        "vivaldi (vivaldi)" | "vivaldi" => "vivaldi",
        "whale (whale)" | "whale" => "whale",
        _ => "none",
    }
}

/// Maps compact INI cookies source to UI label.
pub fn cookies_from_from_ini(val: &str) -> &'static str {
    match val.trim().to_ascii_lowercase().as_str() {
        "" | "none" => "None",
        "file" => "File",
        "brave (brave)" | "brave" => "Brave (brave)",
        "google chrome (chrome)" | "chrome" => "Google Chrome (chrome)",
        "chromium (chromium)" | "chromium" => "Chromium (chromium)",
        "microsoft edge (edge)" | "edge" => "Microsoft Edge (edge)",
        "mozilla firefox (firefox)" | "firefox" => "Mozilla Firefox (firefox)",
        "opera (opera)" | "opera" => "Opera (opera)",
        "safari (safari)" | "safari" => "Safari (safari)",
        "vivaldi (vivaldi)" | "vivaldi" => "Vivaldi (vivaldi)",
        "whale (whale)" | "whale" => "Whale (whale)",
        _ => "None",
    }
}

/// Maps UI separation machine (`Local` / `Remote`) to compact INI value.
pub fn separation_machine_to_ini(val: &str) -> &'static str {
    match val.trim().to_ascii_lowercase().as_str() {
        "remote" => "remote",
        _ => "local",
    }
}

/// Maps compact INI separation machine (`local` / `remote`) to UI label.
pub fn separation_machine_from_ini(val: &str) -> &'static str {
    match val.trim().to_ascii_lowercase().as_str() {
        "remote" => "Remote",
        _ => "Local",
    }
}

/// Resolves the UVR5 bundled Python executable (or falls back to a real system Python,
/// avoiding the WindowsApps Microsoft Store stub).
pub fn resolve_uvr_python(uvr_dir: &str) -> String {
    let base = PathBuf::from(uvr_dir.trim());
    let uvr_candidates = [
        base.join("python.exe"),
        base.join("venv").join("Scripts").join("python.exe"),
        base.join("python").join("python.exe"),
        base.join("env").join("python.exe"),
        base.join("conda").join("python.exe"),
    ];
    for c in uvr_candidates {
        if c.exists() {
            return c.to_string_lossy().into_owned();
        }
    }

    // Search PATH entries while skipping WindowsApps App Execution Alias stubs
    if let Some(path_os) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_os) {
            let dir_lower = dir.to_string_lossy().to_ascii_lowercase();
            if dir_lower.contains("windowsapps") {
                continue;
            }
            let exe = dir.join("python.exe");
            if exe.is_file() {
                return exe.to_string_lossy().into_owned();
            }
        }
    }

    // Check common Windows Python installation directories
    let mut roots = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        roots.push(PathBuf::from(local).join("Programs").join("Python"));
    }
    if let Some(pf) = std::env::var_os("ProgramFiles") {
        roots.push(PathBuf::from(pf));
    }
    if let Some(up) = std::env::var_os("USERPROFILE") {
        let up = PathBuf::from(up);
        roots.push(up.join("anaconda3"));
        roots.push(up.join("miniconda3"));
    }
    roots.push(PathBuf::from("C:\\"));

    for root in roots {
        let direct = root.join("python.exe");
        if direct.is_file() {
            return direct.to_string_lossy().into_owned();
        }
        if let Ok(entries) = fs::read_dir(&root) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                if name.starts_with("python") {
                    let candidate = entry.path().join("python.exe");
                    if candidate.is_file() {
                        return candidate.to_string_lossy().into_owned();
                    }
                }
            }
        }
    }

    // Fallback to Windows Python Launcher if installed
    let py_launcher = PathBuf::from("C:\\Windows\\py.exe");
    if py_launcher.is_file() {
        return py_launcher.to_string_lossy().into_owned();
    }

    "python".to_string()
}

/// Locates `scripts/uvr_headless.py` relative to the executable or working directory.
/* pub fn find_uvr_headless_script() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("scripts").join("uvr_headless.py"));
            candidates.push(dir.join("uvr_headless.py"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("scripts").join("uvr_headless.py"));
    }
    candidates.into_iter().find(|p| p.exists())
} */

/// Resolves the YT-DLP executable command or path (`"yt-dlp"` when `System`, custom path when `External`).
pub fn resolve_ytdlp_bin(cfg: &AppSettingsConfig) -> String {
    if cfg.ytdlp_mode == "System" || cfg.ytdlp_mode.eq_ignore_ascii_case("system") {
        "yt-dlp".to_string()
    } else {
        cfg.ytdlp_path.trim().to_string()
    }
}

/// Builds `--cookies` or `--cookies-from-browser` arguments for `yt-dlp`.
pub fn ytdlp_cookie_args(cfg: &AppSettingsConfig) -> Vec<String> {
    let mode = cfg.ytdlp_cookies_from.as_str();
    if mode.is_empty() || mode == "None" {
        return Vec::new();
    }
    if mode == "File" {
        return vec![
            "--cookies".to_string(),
            cookies_file_path().to_string_lossy().into_owned(),
        ];
    }
    // Extract browser token inside parentheses, e.g. "Google Chrome (chrome)" -> "chrome"
    let browser = mode
        .split('(')
        .nth(1)
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(mode)
        .trim();
    let profile = cfg.ytdlp_browser_profile.trim();
    let spec = if profile.is_empty() {
        browser.to_string()
    } else {
        format!("{browser}:{profile}")
    };
    vec!["--cookies-from-browser".to_string(), spec]
}

/// Returns the OS-specific base configuration directory (`%APPDATA%` on Windows, `~/.config` on Linux, etc.).
fn config_base_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata);
        }
        if let Some(profile) = std::env::var_os("USERPROFILE") {
            return PathBuf::from(profile).join("AppData").join("Roaming");
        }
        PathBuf::from(".")
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join("Library").join("Application Support");
        }
        PathBuf::from(".")
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            if !xdg.is_empty() {
                return PathBuf::from(xdg);
            }
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(".config");
        }
        PathBuf::from(".")
    }
}

/// Parses INI content into `AppSettingsConfig`.
/// Parses `settings.ini` contents into an existing [`AppSettingsConfig`] struct.
fn parse_ini(raw: &str, cfg: &mut AppSettingsConfig) {
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with('[')
            || trimmed.starts_with(';')
            || trimmed.starts_with('#')
        {
            continue;
        }
        let Some((key, val)) = trimmed.split_once('=') else {
            continue;
        };
        let val = val.trim();
        match key.trim() {
            "language" => cfg.language = i18n::code_to_language_label(val).into(),
            "output_same_as_source" => cfg.output_same_as_source = val == "true",
            "custom_output_dir" => cfg.custom_output_dir = val.into(),
            "karaoke_lr_prefix" => cfg.karaoke_lr_prefix = val.into(),
            "vocal_stem_prefix" => cfg.vocal_stem_prefix = val.into(),
            "instrumental_stem_prefix" => cfg.instrumental_stem_prefix = val.into(),
            "default_prefix" => cfg.default_prefix = val.into(),
            "ffmpeg_mode" => cfg.ffmpeg_mode = tool_mode_from_ini(val).into(),
            "ffmpeg_path" => cfg.ffmpeg_path = val.into(),
            "ytdlp_mode" => cfg.ytdlp_mode = tool_mode_from_ini(val).into(),
            "ytdlp_path" => cfg.ytdlp_path = val.into(),
            "ytdlp_cookies_from" => cfg.ytdlp_cookies_from = cookies_from_from_ini(val).into(),
            "ytdlp_browser_profile" => cfg.ytdlp_browser_profile = val.into(),
            "enable" => {
                cfg.enable_vocal_remover = val == "1" || val.eq_ignore_ascii_case("true");
            }
            "vocal_remover_engine" => cfg.vocal_remover_engine = vocal_engine_from_ini(val).into(),
            "separation_machine" => cfg.separation_machine = separation_machine_from_ini(val).into(),
            "separation_model" => {
                cfg.separation_model = hardware_profile::model_id_to_label(val).into();
            }
            "separation_segment_size" => {
                if let Ok(n) = val.parse::<i32>() {
                    if n > 0 {
                        cfg.separation_segment_size = n;
                    }
                }
            }
            "audio_separator_path" | "vocal_remover_path" => cfg.audio_separator_path = val.into(),
            "separation_server_host" => cfg.separation_server_host = val.into(),
            "separation_server_port" => cfg.separation_server_port = val.into(),
            "separation_server_token" => cfg.separation_server_token = val.into(),
            "Enable_MCP_Server" => cfg.enable_mcp_server = val.eq_ignore_ascii_case("true"),
            "enable_debugging" => cfg.enable_debugging = val.eq_ignore_ascii_case("true"),
            _ => {}
        }
    }
}

/// Serializes an [`AppSettingsConfig`] into the human-readable `settings.ini` format.
fn format_ini(cfg: &AppSettingsConfig) -> String {
    format!(
        "[App]\n\
         language={}\n\n\
         [Output]\n\
         output_same_as_source={}\n\
         custom_output_dir={}\n\n\
         [Prefixes]\n\
         karaoke_lr_prefix={}\n\
         vocal_stem_prefix={}\n\
         instrumental_stem_prefix={}\n\
         default_prefix={}\n\n\
         [Tools]\n\
         ffmpeg_mode={}\n\
         ffmpeg_path={}\n\
         ytdlp_mode={}\n\
         ytdlp_path={}\n\
         ytdlp_cookies_from={}\n\
         ytdlp_browser_profile={}\n\n\
         [VocalRemover]\n\
         enable={}\n\
         vocal_remover_engine={}\n\
         separation_machine={}\n\
         separation_model={}\n\
         separation_segment_size={}\n\
         audio_separator_path={}\n\
         separation_server_host={}\n\
         separation_server_port={}\n\
         separation_server_token={}\n\n\
         [MCP]\n\
         Enable_MCP_Server={}\n\n\
         [Debug]\n\
         enable_debugging={}\n",
        i18n::language_to_code(&cfg.language),
        cfg.output_same_as_source,
        cfg.custom_output_dir,
        cfg.karaoke_lr_prefix,
        cfg.vocal_stem_prefix,
        cfg.instrumental_stem_prefix,
        cfg.default_prefix,
        tool_mode_to_ini(&cfg.ffmpeg_mode),
        cfg.ffmpeg_path,
        tool_mode_to_ini(&cfg.ytdlp_mode),
        cfg.ytdlp_path,
        cookies_from_to_ini(&cfg.ytdlp_cookies_from),
        cfg.ytdlp_browser_profile,
        if cfg.enable_vocal_remover { 1 } else { 0 },
        vocal_engine_to_ini(&cfg.vocal_remover_engine),
        separation_machine_to_ini(&cfg.separation_machine),
        hardware_profile::model_label_to_id(&cfg.separation_model),
        cfg.separation_segment_size,
        cfg.audio_separator_path,
        cfg.separation_server_host,
        cfg.separation_server_port,
        cfg.separation_server_token,
        cfg.enable_mcp_server,
        cfg.enable_debugging,
    )
}

/// Loads saved settings from disk, falling back to sensible defaults.
pub fn load_settings() -> AppSettingsConfig {
    let default_lang = i18n::code_to_language_label(i18n::detect_os_language_code());
    let mut cfg = AppSettingsConfig {
        language: default_lang.into(),
        output_same_as_source: true,
        custom_output_dir: "".into(),
        karaoke_lr_prefix: "_(Karaoke_LR)".into(),
        vocal_stem_prefix: "_(Vocals)".into(),
        instrumental_stem_prefix: "_(Instrumental)".into(),
        default_prefix: "".into(),
        ffmpeg_mode: "System".into(),
        ffmpeg_path: "ffmpeg".into(),
        ytdlp_mode: "System".into(),
        ytdlp_path: "yt-dlp".into(),
        ytdlp_cookies_from: "None".into(),
        ytdlp_cookies_value: "".into(),
        ytdlp_browser_profile: "".into(),
        enable_vocal_remover: false,
        current_vram_mb: 0,
        vocal_remover_engine: "MDX-NET (Fast)".into(),
        separation_machine: "Local".into(),
        separation_mode: "GPU".into(),
        separation_model: "UVR-MDX-NET_Main_406.onnx".into(),
        separation_segment_size: 128,
        audio_separator_path: "".into(),
        separation_server_host: "".into(),
        separation_server_port: "".into(),
        separation_server_token: "".into(),
        enable_mcp_server: false,
        enable_debugging: false,
    };

    if let Ok(raw) = fs::read_to_string(settings_file_path()) {
        parse_ini(&raw, &mut cfg);
    }
    if let Ok(cookies) = fs::read_to_string(cookies_file_path()) {
        cfg.ytdlp_cookies_value = cookies.into();
    }

    cfg
}

/// Persists current settings to the OS-standard `settings.ini` file (and `cookies.txt` if set).
pub fn save_settings_to_disk(cfg: &AppSettingsConfig) -> std::io::Result<()> {
    let path = settings_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, format_ini(cfg))?;
    if cfg.ytdlp_cookies_from == "File" {
        fs::write(cookies_file_path(), cfg.ytdlp_cookies_value.as_bytes())?;
    }
    Ok(())
}

/// Reads plain text from the OS clipboard using PowerShell + UTF-8 Base64.
pub fn read_clipboard_text() -> Option<String> {
    let script = "Add-Type -AssemblyName System.Windows.Forms; \
                  $t = [System.Windows.Forms.Clipboard]::GetText(); \
                  if ($null -ne $t -and $t.Length -gt 0) { \
                      [Convert]::ToBase64String([System.Text.Encoding]::UTF8.GetBytes($t)) \
                  }";
    run_powershell_dialog(script)
}

/// Opens a native Windows file picker dialog without extra crate dependencies.
pub fn pick_file(title: &str, filter: &str) -> Option<String> {
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.OpenFileDialog; \
         $d.Title = '{}'; \
         $d.Filter = '{}'; \
         if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ \
             [Convert]::ToBase64String([System.Text.Encoding]::UTF8.GetBytes($d.FileName)) \
         }}",
        title.replace('\'', "''"),
        filter.replace('\'', "''"),
    );
    run_powershell_dialog(&script)
}

/// Opens a native Windows SaveFileDialog without extra crate dependencies.
pub fn pick_save_file(title: &str, default_path: &str, filter: &str) -> Option<String> {
    let p = std::path::Path::new(default_path);
    let init_dir = p
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .map(|d| d.to_string_lossy().into_owned())
        .unwrap_or_default();
    let file_name = p
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("output")
        .to_string();

    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.SaveFileDialog; \
         $d.Title = '{}'; \
         $d.Filter = '{}'; \
         if ('{}' -ne '') {{ $d.InitialDirectory = '{}'; }} \
         $d.FileName = '{}'; \
         if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ \
             [Convert]::ToBase64String([System.Text.Encoding]::UTF8.GetBytes($d.FileName)) \
         }}",
        title.replace('\'', "''"),
        filter.replace('\'', "''"),
        init_dir.replace('\'', "''"),
        init_dir.replace('\'', "''"),
        file_name.replace('\'', "''"),
    );
    run_powershell_dialog(&script)
}

/// Opens a native Windows folder browser dialog without extra crate dependencies.
pub fn pick_folder(description: &str) -> Option<String> {
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
         $d.Description = '{}'; \
         if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ \
             [Convert]::ToBase64String([System.Text.Encoding]::UTF8.GetBytes($d.SelectedPath)) \
         }}",
        description.replace('\'', "''"),
    );
    run_powershell_dialog(&script)
}

/// Decodes a Base64-encoded UTF-8 string returned by PowerShell UI dialogs.
fn decode_base64_utf8(input: &str) -> Option<String> {
    let cleaned: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if cleaned.is_empty() || cleaned.len() % 4 != 0 {
        return None;
    }
    let val = |b: u8| -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    let mut bytes = Vec::with_capacity((cleaned.len() / 4) * 3);
    for chunk in cleaned.chunks_exact(4) {
        let a = val(chunk[0])?;
        let b = val(chunk[1])?;
        bytes.push((a << 2) | (b >> 4));
        if chunk[2] != b'=' {
            let c = val(chunk[2])?;
            bytes.push((b << 4) | (c >> 2));
            if chunk[3] != b'=' {
                let d = val(chunk[3])?;
                bytes.push((c << 6) | d);
            }
        }
    }
    String::from_utf8(bytes).ok()
}

/// Executes a short STA PowerShell script (e.g., WinForms dialog or clipboard read) and decodes its Base64 stdout.
fn run_powershell_dialog(script: &str) -> Option<String> {
    let output = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", script])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let b64 = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if b64.is_empty() {
        return None;
    }
    decode_base64_utf8(&b64).filter(|s| !s.is_empty())
}

/// Registers all Settings page callbacks on the main Slint window.
pub fn register_settings_callbacks(ui: &AppWindow) {
    ui.set_settings_config(load_settings());

    let ui_handle = ui.as_weak();
    ui.on_browse_output_dir(move || {
        if let (Some(ui), Some(folder)) = (ui_handle.upgrade(), pick_folder("Select Output Folder")) {
            let mut s = ui.get_settings_config();
            s.custom_output_dir = folder.into();
            ui.set_settings_config(s);
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_browse_ffmpeg(move || {
        if let (Some(ui), Some(file)) = (
            ui_handle.upgrade(),
            pick_file("Select FFmpeg Executable", "Executables (*.exe)|*.exe|All Files (*.*)|*.*"),
        ) {
            let mut s = ui.get_settings_config();
            s.ffmpeg_path = file.into();
            ui.set_settings_config(s);
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_browse_ytdlp(move || {
        if let (Some(ui), Some(file)) = (
            ui_handle.upgrade(),
            pick_file("Select YT-DLP Executable", "Executables (*.exe)|*.exe|All Files (*.*)|*.*"),
        ) {
            let mut s = ui.get_settings_config();
            s.ytdlp_path = file.into();
            ui.set_settings_config(s);
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_browse_vocal_remover(move || {
        #[cfg(target_os = "windows")]
        let filter = "Audio Separator (audio-separator.exe)|audio-separator.exe|Programs & Scripts (*.exe;*.py;*.bat;*.cmd)|*.exe;*.py;*.bat;*.cmd|All Files (*.*)|*.*";
        #[cfg(not(target_os = "windows"))]
        let filter = "Audio Separator (audio-separator)|audio-separator|All Files (*)|*";
        if let (Some(ui), Some(file)) = (
            ui_handle.upgrade(),
            pick_file("Select Audio Separator Executable", filter),
        ) {
            let mut s = ui.get_settings_config();
            s.audio_separator_path = file.into();
            ui.set_settings_config(s);
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_save_settings(move || {
        if let Some(ui) = ui_handle.upgrade() {
            let s = ui.get_settings_config();
            match save_settings_to_disk(&s) {
                Ok(_) => {
                    crate::logviewer::sync_debug_console(s.enable_debugging);
                    i18n::apply_language_to_ui(&ui, &s.language);
                    let path = settings_file_path();
                    ui.set_status_text(format!("Settings saved to {}", path.display()).into());
                }
                Err(e) => ui.set_status_text(format!("Failed to save settings: {e}").into()),
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_path_ends_with_app_dir_and_ini() {
        let path = settings_file_path();
        assert_eq!(path.file_name().and_then(|n| n.to_str()), Some("settings.ini"));
        assert_eq!(
            path.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()),
            Some("NusaMediaMux")
        );
    }

    #[test]
    fn ini_roundtrip_preserves_values() {
        let original = AppSettingsConfig {
            language: "Indonesia (id)".into(),
            output_same_as_source: false,
            custom_output_dir: "D:\\Exports".into(),
            karaoke_lr_prefix: "_Karaoke_LR".into(),
            vocal_stem_prefix: "_Vocals".into(),
            instrumental_stem_prefix: "_Inst".into(),
            default_prefix: "_conv".into(),
            ffmpeg_mode: "System".into(),
            ffmpeg_path: "C:\\ffmpeg\\ffmpeg.exe".into(),
            ytdlp_mode: "External (Custom Path)".into(),
            ytdlp_path: "C:\\tools\\yt-dlp.exe".into(),
            ytdlp_cookies_from: "Google Chrome (chrome)".into(),
            ytdlp_cookies_value: "".into(),
            ytdlp_browser_profile: "Profile 1".into(),
            enable_vocal_remover: true,
            current_vram_mb: 8192,
            vocal_remover_engine: "MDXC / Roformer (Ultra High Quality)".into(),
            separation_machine: "Local".into(),
            separation_mode: "GPU".into(),
            separation_model: hardware_profile::MODEL_ULTRA_ID.into(),
            separation_segment_size: 256,
            audio_separator_path: "C:\\uvr\\audio-separator.exe".into(),
            separation_server_host: "".into(),
            separation_server_port: "".into(),
            separation_server_token: "".into(),
            enable_mcp_server: true,
            enable_debugging: false,
        };

        let ini = format_ini(&original);
        assert!(ini.starts_with("[App]\nlanguage=id\n\n[Output]"));
        assert!(ini.contains("[Output]"));
        assert!(ini.contains("[Tools]"));
        assert!(ini.contains("ffmpeg_mode=system"));
        assert!(ini.contains("ytdlp_mode=external"));
        assert!(ini.contains("ytdlp_cookies_from=chrome"));
        assert!(ini.contains("enable=1"));
        assert!(ini.contains("vocal_remover_engine=mdxc"));
        assert!(ini.contains("separation_machine=local"));
        assert!(ini.contains("separation_model=model_bs_roformer_ep_317_sdr_12.9755.ckpt"));
        assert!(ini.contains("separation_segment_size=256"));
        assert!(!ini.contains("separation_mode="));
        assert!(!ini.contains("current_vram_mb="));
        assert!(ini.contains("Enable_MCP_Server=true"));

        let mut parsed = AppSettingsConfig {
            language: "".into(),
            output_same_as_source: true,
            custom_output_dir: "".into(),
            karaoke_lr_prefix: "".into(),
            vocal_stem_prefix: "".into(),
            instrumental_stem_prefix: "".into(),
            default_prefix: "".into(),
            ffmpeg_mode: "".into(),
            ffmpeg_path: "".into(),
            ytdlp_mode: "".into(),
            ytdlp_path: "".into(),
            ytdlp_cookies_from: "None".into(),
            ytdlp_cookies_value: "".into(),
            ytdlp_browser_profile: "".into(),
            enable_vocal_remover: false,
            current_vram_mb: 0,
            vocal_remover_engine: "".into(),
            separation_machine: "".into(),
            separation_mode: "GPU".into(),
            separation_model: "".into(),
            separation_segment_size: 128,
            audio_separator_path: "".into(),
            separation_server_host: "".into(),
            separation_server_port: "".into(),
            separation_server_token: "".into(),
            enable_mcp_server: false,
            enable_debugging: false,
        };
        parse_ini(&ini, &mut parsed);

        assert_eq!(parsed.language, original.language);
        assert_eq!(parsed.output_same_as_source, original.output_same_as_source);
        assert_eq!(parsed.custom_output_dir, original.custom_output_dir);
        assert_eq!(parsed.karaoke_lr_prefix, original.karaoke_lr_prefix);
        assert_eq!(parsed.vocal_stem_prefix, original.vocal_stem_prefix);
        assert_eq!(parsed.instrumental_stem_prefix, original.instrumental_stem_prefix);
        assert_eq!(parsed.default_prefix, original.default_prefix);
        assert_eq!(parsed.ffmpeg_path, original.ffmpeg_path);
        assert_eq!(parsed.ytdlp_path, original.ytdlp_path);
        assert_eq!(parsed.enable_vocal_remover, true);
        assert_eq!(parsed.vocal_remover_engine, original.vocal_remover_engine);
        assert_eq!(parsed.separation_model, original.separation_model);
        assert_eq!(parsed.separation_segment_size, 256);
        assert_eq!(parsed.audio_separator_path, original.audio_separator_path);
        assert_eq!(parsed.enable_mcp_server, original.enable_mcp_server);
    }

    #[test]
    fn base64_utf8_preserves_asian_characters() {
        // "测试视频.mp4" encoded as UTF-8 Base64
        let b64 = "5rWL6K+V6KeG6aKRLm1wNA==";
        let decoded = decode_base64_utf8(b64).expect("valid base64");
        assert_eq!(decoded, "测试视频.mp4");
    }
}
