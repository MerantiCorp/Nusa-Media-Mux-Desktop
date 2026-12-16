/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! Thread-safe activity log store, Windows debug console management, and Log Viewer UI binding.
//!
//! Captures timestamped output from FFmpeg, YT-DLP, Audio Separation, and system events,
//! optionally echoing them to an attached debug console when `enable_debugging` is active.

use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use chrono::Local;
use slint::ComponentHandle;

use crate::{settings, LogViewerWindow};

/// Identifies which subsystem produced a log line.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LogSource {
    FFmpeg,
    YtDlp,
    Separation,
    System,
}

impl LogSource {
    /// Returns the human-readable tag used in log prefixes and filter dropdowns.
    pub fn tag(self) -> &'static str {
        match self {
            LogSource::FFmpeg => "FFmpeg",
            LogSource::YtDlp => "YT-DLP",
            LogSource::Separation => "Separation",
            LogSource::System => "System",
        }
    }
}

/// A single timestamped log line stored in [`LogStore`].
#[derive(Clone)]
pub struct LogEntry {
    pub source: LogSource,
    pub line: String,
}

/// Shared, thread-safe log buffer that drives [`LogViewerWindow`] and optional debug console output.
#[derive(Clone)]
pub struct LogStore {
    entries: Arc<Mutex<Vec<LogEntry>>>,
    window: Arc<Mutex<Option<slint::Weak<LogViewerWindow>>>>,
    is_open: Arc<AtomicBool>,
    refresh_queued: Arc<AtomicBool>,
    console_echo: Arc<AtomicBool>,
}

static OWNED_CONSOLE: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "windows")]
mod win_console {
    use core::ffi::c_void;
<<<<<<< HEAD
    use std::io::Write as _;
=======
>>>>>>> d9bbb4b (Initial commit)
    use std::ptr::null_mut;

    const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    const CP_UTF8: u32 = 65001;
<<<<<<< HEAD
    const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
    const FILE_TYPE_DISK: u32 = 0x0001;
    const FILE_TYPE_PIPE: u32 = 0x0003;
=======
>>>>>>> d9bbb4b (Initial commit)

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetConsoleWindow() -> *mut c_void;
<<<<<<< HEAD
        fn AttachConsole(dw_process_id: u32) -> i32;
=======
>>>>>>> d9bbb4b (Initial commit)
        fn AllocConsole() -> i32;
        fn FreeConsole() -> i32;
        fn SetConsoleOutputCP(w_code_page_id: u32) -> i32;
        fn SetConsoleCP(w_code_page_id: u32) -> i32;
        fn SetConsoleTitleW(lp_console_title: *const u16) -> i32;
        fn GetStdHandle(n_std_handle: u32) -> *mut c_void;
<<<<<<< HEAD
        fn GetFileType(h_file: *mut c_void) -> u32;
=======
>>>>>>> d9bbb4b (Initial commit)
        fn GetConsoleMode(h_console_handle: *mut c_void, lp_mode: *mut u32) -> i32;
        fn WriteConsoleW(
            h_console_output: *mut c_void,
            lp_buffer: *const u16,
            n_number_of_chars_to_write: u32,
            lp_number_of_chars_written: *mut u32,
            lp_reserved: *mut c_void,
        ) -> i32;
    }

<<<<<<< HEAD
    fn has_redirected_stdout() -> bool {
        unsafe {
            let h = GetStdHandle(STD_OUTPUT_HANDLE);
            if h.is_null() || h == (-1isize as *mut c_void) {
                return false;
            }
            let ft = GetFileType(h);
            ft == FILE_TYPE_DISK || ft == FILE_TYPE_PIPE
        }
    }

    pub fn attach_parent_if_needed() {
        unsafe {
            if !has_redirected_stdout() && GetConsoleWindow().is_null() {
                let _ = AttachConsole(ATTACH_PARENT_PROCESS);
            }
        }
    }

    pub fn sync_console(enable: bool, owned: &std::sync::atomic::AtomicBool) {
        unsafe {
            if enable {
                // If stdout is redirected to a file/pipe (e.g. `> startup_log.txt 2>&1`),
                // keep the redirected handle instead of spawning a separate console window.
                if has_redirected_stdout() {
                    return;
                }
                if GetConsoleWindow().is_null() {
                    // Prefer attaching to the caller's existing terminal (cmd/PowerShell)
                    // before allocating a brand new console window.
                    if AttachConsole(ATTACH_PARENT_PROCESS) == 0 && AllocConsole() != 0 {
                        owned.store(true, std::sync::atomic::Ordering::SeqCst);
                        let title: Vec<u16> = "Nusa Media Mux — Debug Console"
                            .encode_utf16()
                            .chain(std::iter::once(0))
                            .collect();
                        SetConsoleTitleW(title.as_ptr());
                    }
                }
                SetConsoleOutputCP(CP_UTF8);
                SetConsoleCP(CP_UTF8);
=======
    pub fn sync_console(enable: bool, owned: &std::sync::atomic::AtomicBool) {
        unsafe {
            if enable {
                if GetConsoleWindow().is_null() && AllocConsole() != 0 {
                    owned.store(true, std::sync::atomic::Ordering::SeqCst);
                }
                SetConsoleOutputCP(CP_UTF8);
                SetConsoleCP(CP_UTF8);
                let title: Vec<u16> = "Nusa Media Mux — Debug Console"
                    .encode_utf16()
                    .chain(std::iter::once(0))
                    .collect();
                SetConsoleTitleW(title.as_ptr());
>>>>>>> d9bbb4b (Initial commit)
            } else if owned.swap(false, std::sync::atomic::Ordering::SeqCst) {
                FreeConsole();
            }
        }
    }

    pub fn write_line(line: &str) {
<<<<<<< HEAD
        if has_redirected_stdout() {
            println!("{line}");
            let _ = std::io::stdout().flush();
            return;
        }
=======
>>>>>>> d9bbb4b (Initial commit)
        unsafe {
            let handle = GetStdHandle(STD_OUTPUT_HANDLE);
            let mut mode: u32 = 0;
            if !handle.is_null() && GetConsoleMode(handle, &mut mode) != 0 {
                let mut wide: Vec<u16> = line.encode_utf16().collect();
                wide.push(b'\n' as u16);
                let mut written: u32 = 0;
                if WriteConsoleW(
                    handle,
                    wide.as_ptr(),
                    wide.len() as u32,
                    &mut written,
                    null_mut(),
                ) != 0
                {
                    return;
                }
            }
        }
        println!("{line}");
<<<<<<< HEAD
        let _ = std::io::stdout().flush();
    }
}

/// Attaches to the parent terminal (if any and stdout is not redirected) so fatal
/// startup errors or panics are visible in the caller's console.
pub fn attach_parent_console_for_error() {
    #[cfg(target_os = "windows")]
    win_console::attach_parent_if_needed();
}

=======
    }
}

>>>>>>> d9bbb4b (Initial commit)
/// Allocates or frees the Windows debug console window based on `enable_debugging`.
pub fn sync_debug_console(enabled: bool) {
    #[cfg(target_os = "windows")]
    win_console::sync_console(enabled, &OWNED_CONSOLE);
    #[cfg(not(target_os = "windows"))]
    let _ = enabled;
}

impl LogStore {
    /// Creates an empty [`LogStore`] with console echo disabled.
    pub fn new() -> Self {
        Self {
            entries: Arc::new(Mutex::new(Vec::new())),
            window: Arc::new(Mutex::new(None)),
            is_open: Arc::new(AtomicBool::new(false)),
            refresh_queued: Arc::new(AtomicBool::new(false)),
            console_echo: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Enables or disables mirroring new log lines to stdout / the debug console.
    pub fn set_console_echo(&self, enabled: bool) {
        if self.console_echo.swap(enabled, Ordering::SeqCst) != enabled {
            sync_debug_console(enabled);
        }
    }

    /// Appends a timestamped log entry, echoes it if debugging is active, and schedules a UI refresh.
    pub fn append(&self, source: LogSource, message: impl AsRef<str>) {
        let msg = message.as_ref().trim_end();
        if msg.is_empty() {
            return;
        }
        let ts = Local::now().format("%Y-%m-%d %H:%M:%S");
        let formatted = format!("[{ts}] [{}] {}", source.tag(), msg);
        if self.console_echo.load(Ordering::Relaxed) {
            #[cfg(target_os = "windows")]
            win_console::write_line(&formatted);
            #[cfg(not(target_os = "windows"))]
            println!("{formatted}");
        }
        {
            let mut guard = self.entries.lock().unwrap();
            guard.push(LogEntry {
                source,
                line: formatted,
            });
            if guard.len() > 2000 {
                let drain_count = guard.len() - 2000;
                guard.drain(0..drain_count);
            }
        }
        self.refresh_open_window();
    }

    /// Clears all stored log entries and refreshes the open Log Viewer window.
    pub fn clear(&self) {
        self.entries.lock().unwrap().clear();
        self.refresh_open_window_force();
    }

    /// Formats stored log entries matching `filter` (`"All"`, `"FFmpeg"`, `"YT-DLP"`, `"Separation"`).
    pub fn formatted(&self, filter: &str) -> String {
        let guard = self.entries.lock().unwrap();
        let filtered: Vec<&str> = guard
            .iter()
            .filter(|e| filter == "All" || e.source.tag() == filter)
            .map(|e| e.line.as_str())
            .collect();

        if filtered.is_empty() {
            "No logs recorded for this filter.".to_string()
        } else {
            filtered.join("\n")
        }
    }

    /// Coalesces UI refresh requests onto the Slint event loop when the Log Viewer is open.
    fn refresh_open_window(&self) {
        if !self.is_open.load(Ordering::Relaxed) {
            return;
        }
        if self.refresh_queued.swap(true, Ordering::SeqCst) {
            return;
        }
        let weak_opt = self.window.lock().unwrap().clone();
        if let Some(weak) = weak_opt {
            let store = self.clone();
            let _ = slint::invoke_from_event_loop(move || {
                store.refresh_queued.store(false, Ordering::SeqCst);
                if let Some(win) = weak.upgrade() {
                    let filter = win.get_filter_source().to_string();
                    win.set_log_text(store.formatted(&filter).into());
                } else {
                    store.is_open.store(false, Ordering::Relaxed);
                }
            });
        } else {
            self.refresh_queued.store(false, Ordering::SeqCst);
        }
    }

    /// Immediately schedules a full refresh of the Log Viewer text on the Slint event loop.
    fn refresh_open_window_force(&self) {
        let weak_opt = self.window.lock().unwrap().clone();
        if let Some(weak) = weak_opt {
            let store = self.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = weak.upgrade() {
                    let filter = win.get_filter_source().to_string();
                    win.set_log_text(store.formatted(&filter).into());
                }
            });
        }
    }

    /// Instantiates and shows [`LogViewerWindow`], wiring Filter, Save Log, Clear, and Close callbacks.
    pub fn open_window(&self) -> Option<LogViewerWindow> {
        let win = LogViewerWindow::new().ok()?;
        let filter = win.get_filter_source().to_string();
        win.set_log_text(self.formatted(&filter).into());

        *self.window.lock().unwrap() = Some(win.as_weak());
        self.is_open.store(true, Ordering::SeqCst);

        {
            let store = self.clone();
            let win_weak = win.as_weak();
            win.on_filter_changed(move |new_filter| {
                if let Some(win) = win_weak.upgrade() {
                    win.set_log_text(store.formatted(new_filter.as_str()).into());
                }
            });
        }

        {
            let store = self.clone();
            win.on_clear_logs(move || {
                store.clear();
            });
        }

        {
            let store = self.clone();
            let win_weak = win.as_weak();
            win.on_save_logs(move || {
                let filter = win_weak
                    .upgrade()
                    .map(|w| w.get_filter_source().to_string())
                    .unwrap_or_else(|| "All".to_string());
                let logs_dir = settings::config_app_dir().join("logs");
                if fs::create_dir_all(&logs_dir).is_ok() {
                    let ts = Local::now().format("%Y%m%d_%H%M%S");
                    let file_path = logs_dir.join(format!("{ts}.log"));
                    let content = store.formatted(&filter);
                    if fs::write(&file_path, content).is_ok() {
                        store.append(
                            LogSource::System,
                            format!("Saved log to {}", file_path.display()),
                        );
                    }
                }
            });
        }

        {
            let store = self.clone();
            let win_weak = win.as_weak();
            win.on_close_window(move || {
                store.is_open.store(false, Ordering::SeqCst);
                *store.window.lock().unwrap() = None;
                if let Some(win) = win_weak.upgrade() {
                    let _ = win.hide();
                }
            });
        }

        let _ = win.show();
        Some(win)
    }
}
