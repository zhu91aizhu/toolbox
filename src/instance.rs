//! 单实例控制：命名互斥体判定是否已有实例，并把已运行的窗口唤到前台。

pub const MAIN_WINDOW_TITLE: &str = "mzxtoolbox · 便携工具箱";

/// 已有实例在运行时把它的主窗口切到前台，并返回 true 表示本进程应退出
#[cfg(windows)]
pub fn focus_existing() -> bool {
    use std::ffi::c_void;

    #[allow(non_snake_case)]
    unsafe extern "system" {
        fn CreateMutexW(
            attributes: *const c_void,
            initial_owner: i32,
            name: *const u16,
        ) -> *mut c_void;
        fn GetLastError() -> u32;
        fn FindWindowW(class_name: *const u16, window_name: *const u16) -> *mut c_void;
        fn ShowWindow(window: *mut c_void, command: i32) -> i32;
        fn SetForegroundWindow(window: *mut c_void) -> i32;
    }

    const ERROR_ALREADY_EXISTS: u32 = 183;
    const SW_RESTORE: i32 = 9;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let name = wide(r"Local\mzxtoolbox-single-instance");
    // 互斥体句柄故意不释放：进程退出时由系统回收
    let mutex = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    if mutex.is_null() || unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
        return false;
    }

    let title = wide(MAIN_WINDOW_TITLE);
    let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
    if !hwnd.is_null() {
        unsafe {
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
        }
    }
    true
}

#[cfg(not(windows))]
pub fn focus_existing() -> bool {
    false
}
