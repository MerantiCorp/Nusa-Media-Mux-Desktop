/*
 * Nusa Media Mux — Desktop Media Transcoder, YouTube Downloader, EXIF Inspector,
 * and Karaoke Vocal/Instrument Stem Separator.
 * by PT. Meranti Corporation
 * https://github.com/MerantiCorp/Nusa-Media-Nux-Desktop/
 * 
 * PolyForm Noncommercial License 1.0.0
 * https://polyformproject.org/licenses/noncommercial/1.0.0
 */

//! System tray icon and context menu integration (Windows Win32 implementation).
//!
//! Spawns a lightweight hidden message-only window on a background thread to
//! display the tray icon, handle left-click restore, and render a right-click
//! context menu (`Open`, `Enable MCP Server`, `Exit`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;

/// Events emitted by the system tray icon/menu to the main UI event loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystrayEvent {
    /// Left-click on tray icon or "Open" menu item: restore and focus main window.
    Open,
    /// "Enable MCP Server" menu item clicked: toggle `enable_mcp_server` setting.
    ToggleMcp,
    /// "Exit" menu item clicked: gracefully terminate the application.
    Exit,
}

/// Handle used by the main thread to shut down the background tray message loop.
pub struct SystrayHandle {
    #[cfg(target_os = "windows")]
    hwnd: std::sync::Arc<std::sync::atomic::AtomicIsize>,
}

impl SystrayHandle {
    /// Posts `WM_CLOSE` to the hidden tray window so the tray thread exits cleanly.
    pub fn shutdown(&self) {
        #[cfg(target_os = "windows")]
        {
            let raw = self.hwnd.load(Ordering::SeqCst);
            if raw != 0 {
                const WM_CLOSE: u32 = 0x0010;
                unsafe {
                    win32::PostMessageW(raw as *mut core::ffi::c_void, WM_CLOSE, 0, 0);
                }
            }
        }
    }
}

/// Starts the system tray icon thread and returns `(event_receiver, handle)`.
///
/// On non-Windows targets this is a no-op stub returning an idle channel.
pub fn start_systray(mcp_enabled: Arc<AtomicBool>) -> (Receiver<SystrayEvent>, SystrayHandle) {
    let (tx, rx) = mpsc::channel();
    #[cfg(target_os = "windows")]
    {
        let hwnd_atom = Arc::new(std::sync::atomic::AtomicIsize::new(0));
        let hwnd_c = Arc::clone(&hwnd_atom);
        thread::spawn(move || {
            win32::run_tray_loop(tx, mcp_enabled, hwnd_c);
        });
        (rx, SystrayHandle { hwnd: hwnd_atom })
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (tx, mcp_enabled);
        (rx, SystrayHandle {})
    }
}

#[cfg(target_os = "windows")]
mod win32 {
    use super::*;
    use core::ffi::c_void;
    use std::ptr::{null, null_mut};
    use std::sync::atomic::AtomicIsize;

    type Hwnd = *mut c_void;
    type Hinstance = *mut c_void;
    type Hicon = *mut c_void;
    type Hmenu = *mut c_void;
    type Hbrush = *mut c_void;
    type Hcursor = *mut c_void;

    const WM_DESTROY: u32 = 0x0002;
    const WM_CLOSE: u32 = 0x0010;
    const WM_LBUTTONUP: u32 = 0x0202;
    const WM_RBUTTONUP: u32 = 0x0205;
    const WM_APP: u32 = 0x8000;
    const WM_TRAYICON: u32 = WM_APP + 1;

    const NIM_ADD: u32 = 0x0000_0000;
    const NIM_DELETE: u32 = 0x0000_0002;
    const NIF_MESSAGE: u32 = 0x0000_0001;
    const NIF_ICON: u32 = 0x0000_0002;
    const NIF_TIP: u32 = 0x0000_0004;

    const MF_STRING: u32 = 0x0000_0000;
    const MF_SEPARATOR: u32 = 0x0000_0800;
    const MF_UNCHECKED: u32 = 0x0000_0000;
    const MF_CHECKED: u32 = 0x0000_0008;

    const TPM_RIGHTBUTTON: u32 = 0x0002;
    const TPM_RETURNCMD: u32 = 0x0100;

    const CMD_OPEN: usize = 1001;
    const CMD_TOGGLE_MCP: usize = 1002;
    const CMD_EXIT: usize = 1003;

    const IDI_APPLICATION: *const u16 = 32512 as *const u16;

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct Msg {
        hwnd: Hwnd,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt: Point,
    }

    #[repr(C)]
    struct WndClassW {
        style: u32,
        lpfn_wnd_proc: unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: Hinstance,
        h_icon: Hicon,
        h_cursor: Hcursor,
        hbr_background: Hbrush,
        lpsz_menu_name: *const u16,
        lpsz_class_name: *const u16,
    }

    #[repr(C)]
    struct NotifyIconDataW {
        cb_size: u32,
        h_wnd: Hwnd,
        u_id: u32,
        u_flags: u32,
        u_callback_message: u32,
        h_icon: Hicon,
        sz_tip: [u16; 128],
        dw_state: u32,
        dw_state_mask: u32,
        sz_info: [u16; 256],
        u_timeout_or_version: u32,
        sz_info_title: [u16; 64],
        dw_info_flags: u32,
        guid_item: [u8; 16],
        h_balloon_icon: Hicon,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn RegisterClassW(lp_wnd_class: *const WndClassW) -> u16;
        fn CreateWindowExW(
            dw_ex_style: u32,
            lp_class_name: *const u16,
            lp_window_name: *const u16,
            dw_style: u32,
            x: i32,
            y: i32,
            n_width: i32,
            n_height: i32,
            h_wnd_parent: Hwnd,
            h_menu: Hmenu,
            h_instance: Hinstance,
            lp_param: *mut c_void,
        ) -> Hwnd;
        fn DestroyWindow(h_wnd: Hwnd) -> i32;
        fn DefWindowProcW(h_wnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn GetMessageW(lp_msg: *mut Msg, h_wnd: Hwnd, min: u32, max: u32) -> i32;
        fn TranslateMessage(lp_msg: *const Msg) -> i32;
        fn DispatchMessageW(lp_msg: *const Msg) -> isize;
        pub fn PostMessageW(h_wnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> i32;
        fn PostQuitMessage(exit_code: i32);
        fn LoadIconW(h_instance: Hinstance, lp_icon_name: *const u16) -> Hicon;
        fn CreatePopupMenu() -> Hmenu;
        fn AppendMenuW(h_menu: Hmenu, u_flags: u32, u_id_new_item: usize, lp_new_item: *const u16) -> i32;
        fn TrackPopupMenu(
            h_menu: Hmenu,
            u_flags: u32,
            x: i32,
            y: i32,
            n_reserved: i32,
            h_wnd: Hwnd,
            prc_rect: *const c_void,
        ) -> i32;
        fn DestroyMenu(h_menu: Hmenu) -> i32;
        fn SetForegroundWindow(h_wnd: Hwnd) -> i32;
        fn GetCursorPos(lp_point: *mut Point) -> i32;
        fn SetWindowLongPtrW(h_wnd: Hwnd, n_index: i32, dw_new_long: isize) -> isize;
        fn GetWindowLongPtrW(h_wnd: Hwnd, n_index: i32) -> isize;
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn Shell_NotifyIconW(dw_message: u32, lp_data: *const NotifyIconDataW) -> i32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(lp_module_name: *const u16) -> Hinstance;
    }

    const GWLP_USERDATA: i32 = -21;

    struct TrayCtx {
        tx: Sender<SystrayEvent>,
        mcp_enabled: Arc<AtomicBool>,
    }

    /// Encodes a Rust `&str` as a null-terminated UTF-16 buffer for Win32 APIs.
    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Win32 window procedure handling tray icon clicks, popup menu, and shutdown.
    unsafe extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize {
        if msg == WM_TRAYICON {
            let ev = (lparam as u32) & 0xFFFF;
            let ctx_ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const TrayCtx;
            if !ctx_ptr.is_null() {
                let ctx = unsafe { &*ctx_ptr };
                if ev == WM_LBUTTONUP {
                    let _ = ctx.tx.send(SystrayEvent::Open);
                } else if ev == WM_RBUTTONUP {
                    unsafe {
                        let menu = CreatePopupMenu();
                        if !menu.is_null() {
                            let open_w = to_wide("Open");
                            let mcp_w = to_wide("Enable MCP Server");
                            let exit_w = to_wide("Exit");
                            let mcp_flag = if ctx.mcp_enabled.load(Ordering::SeqCst) {
                                MF_STRING | MF_CHECKED
                            } else {
                                MF_STRING | MF_UNCHECKED
                            };
                            AppendMenuW(menu, MF_STRING, CMD_OPEN, open_w.as_ptr());
                            AppendMenuW(menu, mcp_flag, CMD_TOGGLE_MCP, mcp_w.as_ptr());
                            AppendMenuW(menu, MF_SEPARATOR, 0, null());
                            AppendMenuW(menu, MF_STRING, CMD_EXIT, exit_w.as_ptr());

                            let mut pt = Point { x: 0, y: 0 };
                            GetCursorPos(&mut pt);
                            SetForegroundWindow(hwnd);
                            let cmd = TrackPopupMenu(
                                menu,
                                TPM_RETURNCMD | TPM_RIGHTBUTTON,
                                pt.x,
                                pt.y,
                                0,
                                hwnd,
                                null(),
                            ) as usize;
                            DestroyMenu(menu);
                            match cmd {
                                CMD_OPEN => {
                                    let _ = ctx.tx.send(SystrayEvent::Open);
                                }
                                CMD_TOGGLE_MCP => {
                                    let _ = ctx.tx.send(SystrayEvent::ToggleMcp);
                                }
                                CMD_EXIT => {
                                    let _ = ctx.tx.send(SystrayEvent::Exit);
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
            return 0;
        }
        if msg == WM_CLOSE {
            unsafe {
                DestroyWindow(hwnd);
            }
            return 0;
        }
        if msg == WM_DESTROY {
            unsafe {
                PostQuitMessage(0);
            }
            return 0;
        }
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }

    /// Registers the tray window class, adds the `Shell_NotifyIconW` icon, and runs the Win32 message loop.
    pub fn run_tray_loop(
        tx: Sender<SystrayEvent>,
        mcp_enabled: Arc<AtomicBool>,
        hwnd_out: Arc<AtomicIsize>,
    ) {
        unsafe {
            let hinst = GetModuleHandleW(null());
            let class_name = to_wide("NusaMediaMuxTrayClass");
            let wc = WndClassW {
                style: 0,
                lpfn_wnd_proc: wnd_proc,
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: hinst,
                h_icon: null_mut(),
                h_cursor: null_mut(),
                hbr_background: null_mut(),
                lpsz_menu_name: null(),
                lpsz_class_name: class_name.as_ptr(),
            };
            RegisterClassW(&wc);

            let win_name = to_wide("NusaMediaMuxTray");
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                win_name.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                hinst,
                null_mut(),
            );
            if hwnd.is_null() {
                return;
            }
            hwnd_out.store(hwnd as isize, Ordering::SeqCst);

            let ctx = Box::new(TrayCtx { tx, mcp_enabled });
            let ctx_ptr = Box::into_raw(ctx);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, ctx_ptr as isize);

            let mut nid: NotifyIconDataW = std::mem::zeroed();
            nid.cb_size = std::mem::size_of::<NotifyIconDataW>() as u32;
            nid.h_wnd = hwnd;
            nid.u_id = 1;
            nid.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            nid.u_callback_message = WM_TRAYICON;
            nid.h_icon = LoadIconW(null_mut(), IDI_APPLICATION);
            let tip = "Nusa Media Mux";
            for (i, ch) in tip.encode_utf16().take(127).enumerate() {
                nid.sz_tip[i] = ch;
            }
            Shell_NotifyIconW(NIM_ADD, &nid);

            let mut msg: Msg = std::mem::zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            Shell_NotifyIconW(NIM_DELETE, &nid);
            hwnd_out.store(0, Ordering::SeqCst);
            drop(Box::from_raw(ctx_ptr));
        }
    }
}
