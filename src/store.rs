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

/// 自动备份目录（与 tools.json 同级）
pub fn backups_dir() -> PathBuf {
    resolve_data_file()
        .parent()
        .map(|dir| dir.join("backups"))
        .unwrap_or_else(|| PathBuf::from("backups"))
}

/// 备份保留份数
pub const BACKUP_LIMIT: usize = 10;
/// 两次自动备份的最小间隔，避免频繁启动刷掉有价值的历史快照
const BACKUP_MIN_INTERVAL_MS: u64 = 5 * 60 * 1000;

/// 一份自动备份
pub struct BackupEntry {
    pub name: String,
    pub path: String,
    pub stamp_ms: u64,
    pub size_kb: f64,
}

fn backup_stamp(name: &str) -> Option<u64> {
    name.strip_prefix("tools-")?
        .strip_suffix(".json")?
        .parse()
        .ok()
}

/// 列出全部备份，按时间从新到旧
pub fn list_backups() -> Vec<BackupEntry> {
    let Ok(entries) = fs::read_dir(backups_dir()) else {
        return Vec::new();
    };
    let mut list: Vec<BackupEntry> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            let stamp_ms = backup_stamp(&name)?;
            let size_kb = entry.metadata().map(|m| m.len() as f64 / 1024.0).unwrap_or(0.0);
            Some(BackupEntry {
                name,
                path: entry.path().to_string_lossy().to_string(),
                stamp_ms,
                size_kb,
            })
        })
        .collect();
    list.sort_by(|a, b| b.stamp_ms.cmp(&a.stamp_ms));
    list
}

fn prune_backups() {
    for entry in list_backups().iter().skip(BACKUP_LIMIT) {
        let _ = fs::remove_file(&entry.path);
    }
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
        self.persist_inner(tools, false)
    }

    fn persist_inner(&self, tools: &[PortableTool], force_backup: bool) -> Result<(), String> {
        if let Some(parent) = self.data_file.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("创建数据目录失败: {e}"))?;
        }
        let json = serialize_tools(tools)?;
        self.snapshot(force_backup);
        fs::write(&self.data_file, json).map_err(|e| format!("写入数据文件失败: {e}"))
    }

    /// 覆盖写入前把现有数据文件快照到 backups/，失败时静默跳过，不影响主流程
    fn snapshot(&self, force: bool) {
        if !self.data_file.is_file() {
            return;
        }
        if !force {
            let newest = list_backups().first().map(|b| b.stamp_ms).unwrap_or(0);
            if newest > 0 && now_ms().saturating_sub(newest) < BACKUP_MIN_INTERVAL_MS {
                return;
            }
        }
        let dir = backups_dir();
        if fs::create_dir_all(&dir).is_err() {
            return;
        }
        let target = dir.join(format!("tools-{:013}.json", now_ms()));
        if fs::copy(&self.data_file, target).is_ok() {
            prune_backups();
        }
    }

    /// 用备份文件覆盖当前数据；覆盖前会强制快照当前数据，便于反悔
    pub fn restore_backup(&self, path: &str) -> Result<usize, String> {
        let content = fs::read_to_string(path).map_err(|e| format!("读取备份失败: {e}"))?;
        let restored = parse_tools(&content)?;
        let mut tools = self.tools.lock().map_err(|_| "数据锁获取失败".to_string())?;
        *tools = restored;
        let count = tools.len();
        self.persist_inner(&tools, true)?;
        Ok(count)
    }

    pub fn data_file_path(&self) -> String {
        self.data_file.to_string_lossy().to_string()
    }
}
