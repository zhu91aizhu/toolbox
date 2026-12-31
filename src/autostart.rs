//! 开机自启：维护 HKCU 下 Run 键里的一个字符串值。

/// 注册表值名
pub const VALUE_NAME: &str = "mzxtoolbox";

#[cfg(windows)]
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

#[cfg(windows)]
fn hidden_reg() -> std::process::Command {
    use std::os::windows::process::CommandExt;

    // CREATE_NO_WINDOW：避免弹出控制台黑框
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let mut command = std::process::Command::new("reg");
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

/// 当前 exe 的启动命令行（带引号，路径含空格也安全）
#[cfg(windows)]
fn command_line() -> String {
    std::env::current_exe()
        .map(|path| format!("\"{}\"", path.display()))
        .unwrap_or_default()
}

#[cfg(windows)]
pub fn is_enabled() -> bool {
    hidden_reg()
        .args(["query", RUN_KEY, "/v", VALUE_NAME])
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

#[cfg(windows)]
pub fn set_enabled(enabled: bool) -> Result<(), String> {
    let status = if enabled {
        hidden_reg()
            .args([
                "add",
                RUN_KEY,
                "/v",
                VALUE_NAME,
                "/t",
                "REG_SZ",
                "/d",
                &command_line(),
                "/f",
            ])
            .status()
    } else {
        hidden_reg()
            .args(["delete", RUN_KEY, "/v", VALUE_NAME, "/f"])
            .status()
    };

    match status {
        Ok(status) if status.success() => Ok(()),
        Ok(_) => Err("写入注册表失败，可能被安全软件拦截".to_string()),
        Err(err) => Err(format!("调用 reg 失败: {err}")),
    }
}

#[cfg(not(windows))]
pub fn is_enabled() -> bool {
    false
}

#[cfg(not(windows))]
pub fn set_enabled(_enabled: bool) -> Result<(), String> {
    Err("仅 Windows 支持开机自启".to_string())
}
