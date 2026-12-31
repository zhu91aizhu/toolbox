use serde::{Deserialize, Serialize};

/// 一套启动模板：同一个工具可预置多组「参数 + 工作目录」
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchProfile {
    /// 模板名称，如「安全模式」「带配置启动」
    pub name: String,
    /// 启动参数（原样传给可执行文件，可为空）
    #[serde(default)]
    pub args: String,
    /// 工作目录（为空时沿用工具自身的工作目录）
    #[serde(default)]
    pub working_dir: String,
}

/// 便携工具记录
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortableTool {
    pub id: String,
    pub name: String,
    /// 别名，便于用更短的词搜索与展示
    #[serde(default)]
    pub alias: String,
    pub exe_path: String,
    /// 启动参数（原样传给可执行文件，可为空）
    #[serde(default)]
    pub args: String,
    /// 工作目录（为空时使用可执行文件所在目录）
    #[serde(default)]
    pub working_dir: String,
    /// 多套启动模板，启动时可选其中一套
    #[serde(default)]
    pub profiles: Vec<LaunchProfile>,
    pub icon: String,
    /// 从 exe 提取出的图标文件路径（相对程序目录或绝对路径），为空时回退到 emoji
    #[serde(default)]
    pub icon_file: Option<String>,
    pub category: String,
    pub version: String,
    pub description: String,
    pub size_mb: f64,
    pub tags: Vec<String>,
    pub favorite: bool,
    /// 以管理员权限启动（UAC）
    #[serde(default)]
    pub run_as_admin: bool,
    pub created_at: u64,
    pub updated_at: u64,
    pub last_launched_at: Option<u64>,
    pub launch_count: u64,
    /// 可执行文件当前是否存在（序列化时动态计算，导入时忽略）
    #[serde(default)]
    pub exists: bool,
}

/// 表单提交的数据
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolInput {
    pub name: String,
    #[serde(default)]
    pub alias: String,
    pub exe_path: String,
    #[serde(default)]
    pub args: String,
    #[serde(default)]
    pub working_dir: String,
    #[serde(default)]
    pub profiles: Vec<LaunchProfile>,
    pub icon: String,
    pub category: String,
    pub version: String,
    pub description: String,
    pub tags: Vec<String>,
    pub favorite: bool,
    #[serde(default)]
    pub run_as_admin: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryStat {
    pub category: String,
    pub count: usize,
    pub size_mb: f64,
    pub launches: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub total_tools: usize,
    pub total_launches: u64,
    pub favorite_count: usize,
    pub total_size_mb: f64,
    pub missing_count: usize,
    pub category_stats: Vec<CategoryStat>,
    pub top_tools: Vec<PortableTool>,
    pub recent_tools: Vec<PortableTool>,
}

/// 导出/持久化文件的外层结构
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataFile {
    pub app: String,
    pub version: u32,
    #[serde(default)]
    pub exported_at: u64,
    pub tools: Vec<PortableTool>,
}

/// 启动/刷新时一次性返回的工具列表与统计
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub tools: Vec<PortableTool>,
    pub stats: Stats,
}
