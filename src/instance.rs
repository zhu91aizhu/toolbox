//! 单实例控制：命名事件判定是否已有实例，并通知已运行的实例把窗口唤到前台。

pub const MAIN_WINDOW_TITLE: &str = "mzxtoolbox · 便携工具箱";

/// 命名事件名
#[cfg(windows)]
const EVENT_NAME: &str = r"Local\mzxtoolbox-activate";

#[cfg(windows)]
mod native {
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicIsize, Ordering};

    /// 第一实例创建的事件句柄（故意不释放，进程退出时由系统回收）
    static EVENT: AtomicIsize = AtomicIsize::new(0);

    #[allow(non_snake_case)]
    unsafe extern "system" {
        fn CreateEventW(
            attributes: *const c_void,
            manual_reset: i32,
            initial_state: i32,
            name: *const u16,
        ) -> *mut c_void;
        fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> *mut c_void;
        fn SetEvent(event: *mut c_void) -> i32;
        fn WaitForSingleObject(handle: *mut c_void, milliseconds: u32) -> u32;
        fn CloseHandle(handle: *mut c_void) -> i32;
        fn GetLastError() -> u32;
        fn SetLastError(error: u32);
    }

    const ERROR_ALREADY_EXISTS: u32 = 183;
    /// EVENT_MODIFY_STATE
    const EVENT_MODIFY_STATE: u32 = 0x0002;
    const WAIT_OBJECT_0: u32 = 0;
    const WAIT_TIMEOUT: u32 = 258;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// 抢占单实例事件；已有实例时返回 false
    pub(super) fn acquire() -> bool {
        let name = wide(super::EVENT_NAME);
        unsafe { SetLastError(0) };
        let handle = unsafe { CreateEventW(std::ptr::null(), 0, 0, name.as_ptr()) };
        if handle.is_null() {
            // 事件创建失败，退化为允许多开
            return true;
        }
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            unsafe { CloseHandle(handle) };
            return false;
        }
        EVENT.store(handle as isize, Ordering::SeqCst);
        true
    }

    /// 通知已运行的实例把窗口切到前台
    pub(super) fn signal() {
        let name = wide(super::EVENT_NAME);
        let handle = unsafe { OpenEventW(EVENT_MODIFY_STATE, 0, name.as_ptr()) };
        if handle.is_null() {
            return;
        }
        unsafe {
            SetEvent(handle);
            CloseHandle(handle);
        }
    }

    /// 自动重置事件：被 SetEvent 过就会在这里被消费一次
    pub(super) fn requested() -> bool {
        let handle = EVENT.load(Ordering::SeqCst) as *mut c_void;
        if handle.is_null() {
            return false;
        }
        match unsafe { WaitForSingleObject(handle, 0) } {
            WAIT_OBJECT_0 => true,
            WAIT_TIMEOUT => false,
            _ => false,
        }
    }
}

/// 已有实例在运行则返回 true，本进程应直接退出
#[cfg(windows)]
pub fn already_running() -> bool {
    !native::acquire()
}

#[cfg(not(windows))]
pub fn already_running() -> bool {
    false
}

#[cfg(windows)]
pub fn signal_existing() {
    native::signal();
}

#[cfg(not(windows))]
pub fn signal_existing() {}

/// 本实例是否被要求唤起窗口（每个请求只返回一次 true）
#[cfg(windows)]
pub fn activation_requested() -> bool {
    native::requested()
}

#[cfg(not(windows))]
pub fn activation_requested() -> bool {
    false
}
