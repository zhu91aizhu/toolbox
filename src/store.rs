use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use crate::model::{DataFile, PortableTool};

pub const APP_NAME: &str = "mzxtoolbox";
pub const DATA_VERSION: u32 = 1;

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub struct AppState {
    pub tools: Mutex<Vec<PortableTool>>,
    pub data_file: PathBuf,
}

/// 兼容两种格式：外层 { app, version, tools } 或裸数组 [ ... ]
pub fn parse_tools(content: &str) -> Result<Vec<PortableTool>, String> {
    if let Ok(file) = serde_json::from_str::<DataFile>(content) {
        return Ok(file.tools);
    }
    serde_json::from_str::<Vec<PortableTool>>(content).map_err(|e| format!("数据格式无效: {e}"))
}

pub fn serialize_tools(tools: &[PortableTool]) -> Result<String, String> {
    let file = DataFile {
        app: APP_NAME.to_string(),
        version: DATA_VERSION,
        exported_at: now_ms(),
        tools: tools.to_vec(),
    };
    serde_json::to_string_pretty(&file).map_err(|e| format!("序列化失败: {e}"))
}

/// 用户配置目录（便携目录不可写时的回退位置）
fn config_file() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join(APP_NAME).join("tools.json");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home)
            .join(".config")
            .join(APP_NAME)
            .join("tools.json");
    }
    PathBuf::from("tools.json")
}

/// 便携模式：优先使用 exe 同目录下的 data/，不可写时回退到用户配置目录
pub fn resolve_data_file() -> PathBuf {
    let fallback = config_file();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let portable_dir = dir.join("data");
            if fs::create_dir_all(&portable_dir).is_ok() {
                let portable_file = portable_dir.join("tools.json");
                if !portable_file.exists() && fallback.exists() {
                    let _ = fs::copy(&fallback, &portable_file);
                }
                return portable_file;
            }
        }
    }
    fallback
}

impl AppState {
    pub fn load() -> Self {
        let data_file = resolve_data_file();
        let tools = fs::read_to_string(&data_file)
            .ok()
            .and_then(|s| parse_tools(&s).ok())
            .unwrap_or_default();
        Self {
            tools: Mutex::new(tools),
            data_file,
        }
    }

    pub fn persist(&self, tools: &[PortableTool]) -> Result<(), String> {
        if let Some(parent) = self.data_file.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("创建数据目录失败: {e}"))?;
        }
        let json = serialize_tools(tools)?;
        fs::write(&self.data_file, json).map_err(|e| format!("写入数据文件失败: {e}"))
    }

    pub fn data_file_path(&self) -> String {
        self.data_file.to_string_lossy().to_string()
    }
}
