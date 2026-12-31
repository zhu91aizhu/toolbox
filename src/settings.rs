//! 应用级设置：全局快捷键、关闭到托盘、开机自启。

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use gpui::{App, Global};
use serde::{Deserialize, Serialize};

use crate::autostart;
use crate::store;

/// 可选的热键预设（避免手写按键捕获）
pub struct HotkeyPreset {
    pub id: &'static str,
    pub label: &'static str,
    /// global-hotkey 能解析的写法
    pub spec: &'static str,
}

static HOTKEY_PRESETS: [HotkeyPreset; 4] = [
    HotkeyPreset {
        id: "alt-space",
        label: "Alt + Space",
        spec: "alt+space",
    },
    HotkeyPreset {
        id: "ctrl-alt-t",
        label: "Ctrl + Alt + T",
        spec: "ctrl+alt+t",
    },
    HotkeyPreset {
        id: "ctrl-shift-space",
        label: "Ctrl + Shift + Space",
        spec: "ctrl+shift+space",
    },
    HotkeyPreset {
        id: "alt-q",
        label: "Alt + Q",
        spec: "alt+q",
    },
];

pub fn presets() -> &'static [HotkeyPreset] {
    &HOTKEY_PRESETS
}

pub fn preset(id: &str) -> &'static HotkeyPreset {
    HOTKEY_PRESETS
        .iter()
        .find(|preset| preset.id == id)
        .unwrap_or(&HOTKEY_PRESETS[0])
}

/// 自定义集合：把一组工具存成命名集合，便于整组筛选与一键启动
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolCollection {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub tool_ids: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    /// 热键预设 id
    pub hotkey: String,
    /// 关闭主窗口时保留进程（托盘常驻）
    pub close_to_tray: bool,
    /// 登录时自动启动
    pub autostart: bool,
    /// 自定义集合
    pub collections: Vec<ToolCollection>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            hotkey: HOTKEY_PRESETS[0].id.to_string(),
            close_to_tray: true,
            autostart: false,
            collections: Vec::new(),
        }
    }
}

/// 与 data/tools.json 同级的 settings.json
pub fn file() -> PathBuf {
    store::resolve_data_file().with_file_name("settings.json")
}

pub fn load() -> AppSettings {
    fs::read_to_string(file())
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
        .unwrap_or_default()
}

fn save(settings: &AppSettings) -> Result<(), String> {
    let path = file();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("创建数据目录失败: {e}"))?;
    }
    let json =
        serde_json::to_string_pretty(settings).map_err(|e| format!("序列化设置失败: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("写入设置失败: {e}"))
}

/// 设置在各模块间共享：设置页、托盘勾选状态、事件循环
pub struct SharedSettings {
    settings: Arc<Mutex<AppSettings>>,
    autostart: Arc<AtomicBool>,
}

impl Global for SharedSettings {}

/// 安装全局设置，返回托盘线程读取的「开机自启」标志
pub fn install(cx: &mut App, settings: AppSettings) -> Arc<AtomicBool> {
    let flag = Arc::new(AtomicBool::new(settings.autostart));
    cx.set_global(SharedSettings {
        settings: Arc::new(Mutex::new(settings)),
        autostart: flag.clone(),
    });
    flag
}

pub fn snapshot(cx: &App) -> AppSettings {
    cx.try_global::<SharedSettings>()
        .and_then(|shared| shared.settings.lock().ok().map(|guard| guard.clone()))
        .unwrap_or_default()
}

/// 修改设置、落盘，并同步开机自启的注册表项
pub fn update(cx: &App, mutate: impl FnOnce(&mut AppSettings)) -> Result<AppSettings, String> {
    let Some(shared) = cx.try_global::<SharedSettings>() else {
        return Err("设置尚未初始化".to_string());
    };
    let (previous, next) = {
        let mut guard = shared
            .settings
            .lock()
            .map_err(|_| "设置状态不可用".to_string())?;
        let previous = guard.clone();
        mutate(&mut guard);
        (previous, guard.clone())
    };

    // 先改注册表，失败就整体回滚，避免界面显示与实际不一致
    if autostart::is_enabled() != next.autostart {
        if let Err(err) = autostart::set_enabled(next.autostart) {
            if let Ok(mut guard) = shared.settings.lock() {
                *guard = previous;
            }
            return Err(err);
        }
    }

    save(&next)?;
    shared.autostart.store(next.autostart, Ordering::Relaxed);
    Ok(next)
}
