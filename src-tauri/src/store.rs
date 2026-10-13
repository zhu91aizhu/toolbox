use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use crate::model::{DataFile, PortableTool};

pub const APP_NAME: &str = "mzxtoolbox";
pub const DATA_VERSION: u32 = 1;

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
        exported_at: crate::commands::now_ms(),
        tools: tools.to_vec(),
    };
    serde_json::to_string_pretty(&file).map_err(|e| format!("序列化失败: {e}"))
}

impl AppState {
    pub fn load(data_file: PathBuf) -> Self {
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
}
