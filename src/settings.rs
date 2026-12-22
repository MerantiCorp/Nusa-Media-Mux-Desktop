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
use std::path::{Path, PathBuf};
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

/// Searches `PATH` for the `ffmpeg` executable and returns its full path if found.
pub fn find_ffmpeg_in_path() -> Option<PathBuf> {
    let path_os = std::env::var_os("PATH")?;
    #[cfg(target_os = "windows")]
    let exe_names = ["ffmpeg.exe", "ffmpeg.cmd", "ffmpeg.bat"];
    #[cfg(not(target_os = "windows"))]
    let exe_names = ["ffmpeg"];

    for dir in std::env::split_paths(&path_os) {
        for name in exe_names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Resolves the `--ffmpeg-location` value for `yt-dlp`.
///
/// When `ytdlp_mode` is `system` and `ffmpeg_mode` is `system`, locates `ffmpeg`
/// from `PATH` so `yt-dlp` receives an explicit path rather than a bare command name.
pub fn resolve_ffmpeg_location_for_ytdlp(cfg: &AppSettingsConfig) -> String {
    let ytdlp_is_system = cfg.ytdlp_mode == "System" || cfg.ytdlp_mode.eq_ignore_ascii_case("system");
    let ffmpeg_is_system = cfg.ffmpeg_mode == "System" || cfg.ffmpeg_mode.eq_ignore_ascii_case("system");
    if ytdlp_is_system && ffmpeg_is_system {
        if let Some(found) = find_ffmpeg_in_path() {
            return found.to_string_lossy().into_owned();
        }
    }
    resolve_ffmpeg_bin(cfg)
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
        cfg.enable_vocal_remover,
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

const DEFAULT_SETTINGS_INI: &str = "\
[App]\n\
language=en\n\
\n\
[Output]\n\
output_same_as_source=true\n\
custom_output_dir=\n\
\n\
[Prefixes]\n\
karaoke_lr_prefix=_(Karaoke_LR)\n\
vocal_stem_prefix=_(Vocals)\n\
instrumental_stem_prefix=_(Instrumental)\n\
default_prefix=\n\
\n\
[Tools]\n\
ffmpeg_mode=system\n\
ffmpeg_path=\n\
ytdlp_mode=system\n\
ytdlp_path=\n\
ytdlp_cookies_from=none\n\
ytdlp_browser_profile=\n\
\n\
[VocalRemover]\n\
enable=false\n\
vocal_remover_engine=\n\
separation_machine=local\n\
separation_model=\n\
separation_segment_size=\n\
audio_separator_path=\n\
separation_server_host=\n\
separation_server_port=\n\
separation_server_token=\n\
\n\
[MCP]\n\
Enable_MCP_Server=false\n\
\n\
[Debug]\n\
enable_debugging=false\n";

/// Ensures `settings.ini` exists at `path`, writing the default template if missing.
fn ensure_default_settings_file_at(path: &Path) {
    if path.exists() {
        return;
    }
    if let Some(parent) = path.parent() {
        if fs::create_dir_all(parent).is_err() {
            return;
        }
    }
    let _ = fs::write(path, DEFAULT_SETTINGS_INI);
}

/// Checks whether `settings.ini` exists in the OS-standard config directory and creates it with defaults if missing.
pub fn ensure_default_settings_file() {
    ensure_default_settings_file_at(&settings_file_path());
}

/// Loads saved settings from disk, falling back to sensible defaults.
pub fn load_settings() -> AppSettingsConfig {
    ensure_default_settings_file();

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

#[cfg(all(unix, not(target_os = "macos")))]
mod linux_dialog {
    use std::path::Path;
    use std::process::Command;

    fn run_picker(cmd: &mut Command) -> Result<Option<String>, std::io::Error> {
        let out = cmd.output()?;
        if !out.status.success() {
            return Ok(None);
        }
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Ok(if s.is_empty() { None } else { Some(s) })
    }

    fn zenity_filters(filter: &str) -> Vec<String> {
        let parts: Vec<&str> = filter.split('|').collect();
        let mut args = Vec::new();
        for pair in parts.chunks_exact(2) {
            let label = pair[0].trim();
            let patterns = pair[1].trim().replace(';', " ");
            if !label.is_empty() && !patterns.is_empty() {
                args.push(format!("--file-filter={label} | {patterns}"));
            }
        }
        args
    }

    pub fn open_file(title: &str, filter: &str) -> Option<String> {
        let mut zenity = Command::new("zenity");
        zenity.args(["--file-selection", "--title", title]);
        for f in zenity_filters(filter) {
            zenity.arg(f);
        }
        if let Ok(res) = run_picker(&mut zenity) {
            return res;
        }
        if let Ok(res) = run_picker(Command::new("kdialog").args(["--getopenfilename", ".", "--title", title])) {
            return res;
        }
        if let Ok(res) = run_picker(Command::new("yad").args(["--file", "--title", title])) {
            return res;
        }
        let py = "import sys, tkinter as tk, tkinter.filedialog as fd; r=tk.Tk(); r.withdraw(); print(fd.askopenfilename(title=sys.argv[1]) or '')";
        run_picker(Command::new("python3").args(["-c", py, title])).ok().flatten()
    }

    pub fn save_file(title: &str, default_path: &str) -> Option<String> {
        let mut zenity = Command::new("zenity");
        zenity.args(["--file-selection", "--save", "--confirm-overwrite", "--title", title]);
        if !default_path.is_empty() {
            zenity.args(["--filename", default_path]);
        }
        if let Ok(res) = run_picker(&mut zenity) {
            return res;
        }
        let k_start = if default_path.is_empty() { "." } else { default_path };
        if let Ok(res) = run_picker(Command::new("kdialog").args(["--getsavefilename", k_start, "--title", title])) {
            return res;
        }
        let mut yad = Command::new("yad");
        yad.args(["--file", "--save", "--confirm-overwrite", "--title", title]);
        if !default_path.is_empty() {
            yad.args(["--filename", default_path]);
        }
        if let Ok(res) = run_picker(&mut yad) {
            return res;
        }
        let p = Path::new(default_path);
        let init_dir = p.parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
        let init_file = p.file_name().and_then(|n| n.to_str()).unwrap_or("output");
        let py = "import sys, tkinter as tk, tkinter.filedialog as fd; r=tk.Tk(); r.withdraw(); print(fd.asksaveasfilename(title=sys.argv[1], initialdir=sys.argv[2] or None, initialfile=sys.argv[3]) or '')";
        run_picker(Command::new("python3").args(["-c", py, title, &init_dir, init_file])).ok().flatten()
    }

    pub fn pick_folder(description: &str) -> Option<String> {
        if let Ok(res) = run_picker(Command::new("zenity").args(["--file-selection", "--directory", "--title", description])) {
            return res;
        }
        if let Ok(res) = run_picker(Command::new("kdialog").args(["--getexistingdirectory", ".", "--title", description])) {
            return res;
        }
        if let Ok(res) = run_picker(Command::new("yad").args(["--file", "--directory", "--title", description])) {
            return res;
        }
        let py = "import sys, tkinter as tk, tkinter.filedialog as fd; r=tk.Tk(); r.withdraw(); print(fd.askdirectory(title=sys.argv[1]) or '')";
        run_picker(Command::new("python3").args(["-c", py, description])).ok().flatten()
    }

    pub fn read_clipboard_text() -> Option<String> {
        if let Ok(res) = run_picker(Command::new("wl-paste").arg("--no-newline")) {
            if res.is_some() {
                return res;
            }
        }
        if let Ok(res) = run_picker(Command::new("xclip").args(["-o", "-selection", "clipboard"])) {
            if res.is_some() {
                return res;
            }
        }
        run_picker(Command::new("xsel").arg("-ob")).ok().flatten()
    }
}

/// Reads plain text from the OS clipboard.
pub fn read_clipboard_text() -> Option<String> {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        return linux_dialog::read_clipboard_text();
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    {
        let script = "Add-Type -AssemblyName System.Windows.Forms; \
                      $t = [System.Windows.Forms.Clipboard]::GetText(); \
                      if ($null -ne $t -and $t.Length -gt 0) { \
                          [Convert]::ToBase64String([System.Text.Encoding]::UTF8.GetBytes($t)) \
                      }";
        run_powershell_dialog(script)
    }
}

#[cfg(target_os = "windows")]
mod win_dialog {
    use core::ffi::c_void;

    #[repr(C)]
    struct OpenFileNameW {
        l_struct_size: u32,
        hwnd_owner: *mut c_void,
        h_instance: *mut c_void,
        lpstr_filter: *const u16,
        lpstr_custom_filter: *mut u16,
        n_max_custom_filter: u32,
        n_filter_index: u32,
        lpstr_file: *mut u16,
        n_max_file: u32,
        lpstr_file_title: *mut u16,
        n_max_file_title: u32,
        lpstr_initial_dir: *const u16,
        lpstr_title: *const u16,
        flags: u32,
        n_file_offset: u16,
        n_file_extension: u16,
        lpstr_def_ext: *const u16,
        l_cust_data: usize,
        lpfn_hook: *const c_void,
        lp_template_name: *const u16,
        pv_reserved: *mut c_void,
        dw_reserved: u32,
        flags_ex: u32,
    }

    #[link(name = "comdlg32")]
    unsafe extern "system" {
        fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
        fn GetSaveFileNameW(lpofn: *mut OpenFileNameW) -> i32;
    }

    const OFN_OVERWRITEPROMPT: u32 = 0x0000_0002;
    const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
    const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
    const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
    const OFN_EXPLORER: u32 = 0x0008_0000;

    fn encode_filter(filter: &str) -> Vec<u16> {
        let mut wide: Vec<u16> = filter
            .chars()
            .map(|c| if c == '|' { '\0' } else { c })
            .collect::<String>()
            .encode_utf16()
            .collect();
        wide.push(0);
        wide.push(0);
        wide
    }

    fn encode_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn open_file(title: &str, filter: &str) -> Option<String> {
        let title_w = encode_wide(title);
        let filter_w = encode_filter(filter);
        let mut file_buf = vec![0u16; 32768];
        let mut ofn = OpenFileNameW {
            l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
            hwnd_owner: std::ptr::null_mut(),
            h_instance: std::ptr::null_mut(),
            lpstr_filter: filter_w.as_ptr(),
            lpstr_custom_filter: std::ptr::null_mut(),
            n_max_custom_filter: 0,
            n_filter_index: 1,
            lpstr_file: file_buf.as_mut_ptr(),
            n_max_file: file_buf.len() as u32,
            lpstr_file_title: std::ptr::null_mut(),
            n_max_file_title: 0,
            lpstr_initial_dir: std::ptr::null(),
            lpstr_title: title_w.as_ptr(),
            flags: OFN_EXPLORER | OFN_PATHMUSTEXIST | OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR,
            n_file_offset: 0,
            n_file_extension: 0,
            lpstr_def_ext: std::ptr::null(),
            l_cust_data: 0,
            lpfn_hook: std::ptr::null(),
            lp_template_name: std::ptr::null(),
            pv_reserved: std::ptr::null_mut(),
            dw_reserved: 0,
            flags_ex: 0,
        };
        let ok = unsafe { GetOpenFileNameW(&mut ofn) };
        if ok == 0 {
            return None;
        }
        let len = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
        let selected = String::from_utf16_lossy(&file_buf[..len]);
        if selected.is_empty() { None } else { Some(selected) }
    }

    pub fn save_file(title: &str, init_dir: &str, file_name: &str, filter: &str) -> Option<String> {
        let title_w = encode_wide(title);
        let filter_w = encode_filter(filter);
        let init_dir_w = if init_dir.is_empty() { None } else { Some(encode_wide(init_dir)) };
        let mut file_buf = vec![0u16; 32768];
        for (i, unit) in file_name.encode_utf16().take(file_buf.len() - 1).enumerate() {
            file_buf[i] = unit;
        }
        let mut ofn = OpenFileNameW {
            l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
            hwnd_owner: std::ptr::null_mut(),
            h_instance: std::ptr::null_mut(),
            lpstr_filter: filter_w.as_ptr(),
            lpstr_custom_filter: std::ptr::null_mut(),
            n_max_custom_filter: 0,
            n_filter_index: 1,
            lpstr_file: file_buf.as_mut_ptr(),
            n_max_file: file_buf.len() as u32,
            lpstr_file_title: std::ptr::null_mut(),
            n_max_file_title: 0,
            lpstr_initial_dir: init_dir_w.as_ref().map_or(std::ptr::null(), |v| v.as_ptr()),
            lpstr_title: title_w.as_ptr(),
            flags: OFN_EXPLORER | OFN_PATHMUSTEXIST | OFN_OVERWRITEPROMPT | OFN_NOCHANGEDIR,
            n_file_offset: 0,
            n_file_extension: 0,
            lpstr_def_ext: std::ptr::null(),
            l_cust_data: 0,
            lpfn_hook: std::ptr::null(),
            lp_template_name: std::ptr::null(),
            pv_reserved: std::ptr::null_mut(),
            dw_reserved: 0,
            flags_ex: 0,
        };
        let ok = unsafe { GetSaveFileNameW(&mut ofn) };
        if ok == 0 {
            return None;
        }
        let len = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
        let selected = String::from_utf16_lossy(&file_buf[..len]);
        if selected.is_empty() { None } else { Some(selected) }
    }
}

/// Opens a native OS file picker dialog without spawning a console or PowerShell process.
pub fn pick_file(title: &str, filter: &str) -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        return win_dialog::open_file(title, filter);
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        return linux_dialog::open_file(title, filter);
    }
    #[cfg(target_os = "macos")]
    {
        let _ = (title, filter);
        None
    }
}

/// Opens a native OS SaveFileDialog without spawning a console or PowerShell process.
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

    #[cfg(target_os = "windows")]
    {
        return win_dialog::save_file(title, &init_dir, &file_name, filter);
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = (init_dir, file_name, filter);
        return linux_dialog::save_file(title, default_path);
    }
    #[cfg(target_os = "macos")]
    {
        let _ = (title, init_dir, file_name, filter);
        None
    }
}

/// Opens a native OS folder browser dialog without extra crate dependencies.
pub fn pick_folder(description: &str) -> Option<String> {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        return linux_dialog::pick_folder(description);
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    {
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
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-STA", "-Command", script]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    let output = cmd.output().ok()?;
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
        #[cfg(target_os = "windows")]
        let filter = "Executables (*.exe)|*.exe|All Files (*.*)|*.*";
        #[cfg(not(target_os = "windows"))]
        let filter = "All Files (*)|*";
        if let (Some(ui), Some(file)) = (
            ui_handle.upgrade(),
            pick_file("Select FFmpeg Executable", filter),
        ) {
            let mut s = ui.get_settings_config();
            s.ffmpeg_path = file.into();
            ui.set_settings_config(s);
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_browse_ytdlp(move || {
        #[cfg(target_os = "windows")]
        let filter = "Executables (*.exe)|*.exe|All Files (*.*)|*.*";
        #[cfg(not(target_os = "windows"))]
        let filter = "All Files (*)|*";
        if let (Some(ui), Some(file)) = (
            ui_handle.upgrade(),
            pick_file("Select YT-DLP Executable", filter),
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
        assert!(ini.contains("enable=true"));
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

    #[test]
    fn ensure_default_settings_file_creates_when_missing_and_preserves_existing() {
        let dir = std::env::temp_dir().join(format!("nmx_test_ini_{}", std::process::id()));
        let ini_path = dir.join("settings.ini");
        let _ = fs::remove_dir_all(&dir);

        ensure_default_settings_file_at(&ini_path);
        assert!(ini_path.is_file());
        let created = fs::read_to_string(&ini_path).expect("read created settings.ini");
        assert_eq!(created, DEFAULT_SETTINGS_INI);

        // Existing file must not be overwritten
        fs::write(&ini_path, "[App]\nlanguage=id\n").expect("write custom ini");
        ensure_default_settings_file_at(&ini_path);
        let kept = fs::read_to_string(&ini_path).expect("read existing settings.ini");
        assert_eq!(kept, "[App]\nlanguage=id\n");

        let _ = fs::remove_dir_all(&dir);
    }
}
