//! Windows 系统托盘：左键唤起主窗口，右键弹出菜单。

use std::sync::Arc;
#[cfg(windows)]
use std::sync::OnceLock;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Sender;

use crate::shell::ShellEvent;

#[cfg(windows)]
static EVENTS: OnceLock<Sender<ShellEvent>> = OnceLock::new();
#[cfg(windows)]
static AUTOSTART: OnceLock<Arc<AtomicBool>> = OnceLock::new();

/// 在独立线程建立托盘图标与消息循环；线程活着图标就在
pub fn install(events: Sender<ShellEvent>, autostart: Arc<AtomicBool>) {
    #[cfg(windows)]
    {
        EVENTS.set(events).ok();
        AUTOSTART.set(autostart).ok();
        std::thread::spawn(win::run);
    }
    #[cfg(not(windows))]
    {
        let _ = (events, autostart);
    }
}

#[cfg(windows)]
mod win {
    use std::sync::atomic::Ordering;

    use windows_sys::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Shell::{
        NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
        DispatchMessageW, GetCursorPos, GetMessageW, IDI_APPLICATION, IMAGE_ICON, LR_DEFAULTCOLOR,
        LR_SHARED, LoadImageW, MF_CHECKED, MF_SEPARATOR, MF_STRING, MSG, PostMessageW,
        PostQuitMessage, RegisterClassW, SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD,
        TPM_RIGHTBUTTON, TrackPopupMenu, TranslateMessage, WM_APP, WM_DESTROY, WM_LBUTTONDBLCLK,
        WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP, WNDCLASSW,
    };

    use super::{AUTOSTART, EVENTS};
    use crate::shell::ShellEvent;

    /// 托盘图标的回调消息
    const TRAY_CALLBACK: u32 = WM_APP + 1;
    const MENU_SHOW: usize = 1;
    const MENU_QUICK: usize = 2;
    const MENU_AUTOSTART: usize = 3;
    const MENU_QUIT: usize = 4;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn send(event: ShellEvent) {
        if let Some(tx) = EVENTS.get() {
            let _ = tx.send(event);
        }
    }

    /// 优先用 exe 内嵌图标，失败时回退到系统默认图标
    fn icon() -> HANDLE {
        unsafe {
            let module = GetModuleHandleW(std::ptr::null());
            let flags = LR_DEFAULTCOLOR | LR_SHARED;
            let embedded = LoadImageW(module, 1 as *const u16, IMAGE_ICON, 16, 16, flags);
            if !embedded.is_null() {
                return embedded;
            }
            LoadImageW(
                std::ptr::null_mut(),
                IDI_APPLICATION,
                IMAGE_ICON,
                16,
                16,
                flags,
            )
        }
    }

    /// 托盘线程主体：建隐藏窗口 + 托盘图标，然后跑消息循环
    pub(super) fn run() {
        unsafe {
            let module = GetModuleHandleW(std::ptr::null());
            let class_name = wide("mzxtoolbox_tray_window");
            let window_name = wide("mzxtoolbox");

            let class = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(wndproc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: module,
                hIcon: icon(),
                hCursor: std::ptr::null_mut(),
                hbrBackground: std::ptr::null_mut(),
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&class);

            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                window_name.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                module,
                std::ptr::null(),
            );
            if hwnd.is_null() {
                return;
            }

            let mut data: NOTIFYICONDATAW = std::mem::zeroed();
            data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            data.hWnd = hwnd;
            data.uID = 1;
            data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            data.uCallbackMessage = TRAY_CALLBACK;
            data.hIcon = icon();
            let tip = wide("mzxtoolbox · 便携工具箱");
            for (slot, ch) in data.szTip.iter_mut().zip(tip.iter()) {
                *slot = *ch;
            }
            Shell_NotifyIconW(NIM_ADD, &data);

            let mut message: MSG = std::mem::zeroed();
            while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }

            Shell_NotifyIconW(NIM_DELETE, &data);
        }
    }

    unsafe extern "system" fn wndproc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        unsafe {
            match msg {
                TRAY_CALLBACK => {
                    let action = (lparam as u32) & 0xffff;
                    match action {
                        WM_LBUTTONUP | WM_LBUTTONDBLCLK => send(ShellEvent::ShowMain),
                        WM_RBUTTONUP => show_menu(hwnd),
                        _ => {}
                    }
                    0
                }
                WM_DESTROY => {
                    PostQuitMessage(0);
                    0
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }
    }

    fn show_menu(hwnd: HWND) {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }

            let show = wide("显示主窗口");
            let quick = wide("快速启动面板");
            let autostart = wide("开机自启");
            let quit = wide("退出 mzxtoolbox");

            AppendMenuW(menu, MF_STRING, MENU_SHOW, show.as_ptr());
            AppendMenuW(menu, MF_STRING, MENU_QUICK, quick.as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());

            let checked = AUTOSTART
                .get()
                .map(|flag| flag.load(Ordering::Relaxed))
                .unwrap_or(false);
            let flags = MF_STRING | if checked { MF_CHECKED } else { 0 };
            AppendMenuW(menu, flags, MENU_AUTOSTART, autostart.as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
            AppendMenuW(menu, MF_STRING, MENU_QUIT, quit.as_ptr());

            let mut point = POINT { x: 0, y: 0 };
            GetCursorPos(&mut point);
            // 不先抢前台，点击菜单外部时菜单不会消失
            SetForegroundWindow(hwnd);
            let command = TrackPopupMenu(
                menu,
                TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
                point.x,
                point.y,
                0,
                hwnd,
                std::ptr::null(),
            );
            PostMessageW(hwnd, WM_NULL, 0, 0);
            DestroyMenu(menu);

            match command as usize {
                MENU_SHOW => send(ShellEvent::ShowMain),
                MENU_QUICK => send(ShellEvent::QuickPanel),
                MENU_AUTOSTART => send(ShellEvent::ToggleAutostart),
                MENU_QUIT => send(ShellEvent::Quit),
                _ => {}
            }
        }
    }
}
