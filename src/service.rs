use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(not(windows))]
use std::process::Command;

use crate::model::{CategoryStat, Overview, PortableTool, Stats, ToolInput};
use crate::store::{self, AppState, now_ms};
use crate::winmeta;

fn new_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("tool-{nanos}")
}

fn file_size_mb(path: &Path) -> f64 {
    fs::metadata(path)
        .map(|m| (m.len() as f64) / 1_048_576.0)
        .unwrap_or(0.0)
}

/// 程序所在目录（便携基准目录）
pub fn app_base_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn tools_dir() -> PathBuf {
    app_base_dir().join("tools")
}

/// 存储路径：位于程序 tools/ 目录下的转为相对路径（tools/...），其余保持原样
pub fn to_stored_path(exe_path: &str) -> String {
    let norm = |s: &str| s.replace('/', "\\");
    let base = norm(&tools_dir().to_string_lossy());
    let p = norm(exe_path);
    let cut = base.len();
    if p.len() > cut + 1
        && p.as_bytes()[cut] == b'\\'
        && p.is_char_boundary(cut)
        && p[..cut].eq_ignore_ascii_case(&base)
    {
        return format!("tools/{}", p[cut + 1..].replace('\\', "/"));
    }
    exe_path.to_string()
}

/// 还原存储路径为绝对路径：相对路径基于程序目录解析
pub fn resolve_tool_path(stored: &str) -> PathBuf {
    let p = Path::new(stored);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        app_base_dir().join(p)
    }
}

/// 图标缓存目录（与 tools.json 同级）
pub fn icons_dir() -> PathBuf {
    store::resolve_data_file()
        .parent()
        .map(|dir| dir.join("icons"))
        .unwrap_or_else(|| PathBuf::from("icons"))
}

/// 位于程序目录内时存相对路径，便于整目录迁移
fn to_base_relative(path: &Path) -> String {
    match path.strip_prefix(app_base_dir()) {
        Ok(rel) => rel.to_string_lossy().replace('\\', "/"),
        Err(_) => path.to_string_lossy().to_string(),
    }
}

/// 提取 exe 图标并写入缓存目录，返回可持久化的路径
fn cache_icon(exe: &Path, id: &str) -> Option<String> {
    let icon = winmeta::inspect(exe)?.icon?;
    let dir = icons_dir();
    fs::create_dir_all(&dir).ok()?;
    let file = dir.join(format!("{id}.ico"));
    fs::write(&file, icon).ok()?;
    Some(to_base_relative(&file))
}

fn normalize_input(mut input: ToolInput) -> Result<ToolInput, String> {
    input.name = input.name.trim().to_string();
    input.alias = input.alias.trim().to_string();
    input.exe_path = input.exe_path.trim().to_string();
    input.args = input.args.trim().to_string();
    input.working_dir = input.working_dir.trim().to_string();
    input.category = input.category.trim().to_string();
    input.version = input.version.trim().to_string();
    input.description = input.description.trim().to_string();
    input.icon = input.icon.trim().to_string();
    input.tags = input
        .tags
        .iter()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();
    // 空模板直接丢弃，只填了部分字段的模板补上默认名称
    input.profiles = input
        .profiles
        .into_iter()
        .filter_map(|mut profile| {
            profile.name = profile.name.trim().to_string();
            profile.args = profile.args.trim().to_string();
            profile.working_dir = profile.working_dir.trim().to_string();
            if profile.name.is_empty() && profile.args.is_empty() && profile.working_dir.is_empty()
            {
                return None;
            }
            if profile.name.is_empty() {
                profile.name = "未命名模板".to_string();
            }
            Some(profile)
        })
        .collect();

    if input.name.is_empty() {
        return Err("工具名称不能为空".into());
    }
    if input.exe_path.is_empty() {
        return Err("可执行文件路径不能为空".into());
    }
    let resolved = resolve_tool_path(&input.exe_path);
    if !resolved.is_file() {
        return Err("可执行文件不存在，请检查路径".into());
    }
    if !input.working_dir.is_empty() && !Path::new(&input.working_dir).is_dir() {
        return Err("工作目录不存在，请重新选择".into());
    }
    // tools 目录下的程序存相对路径，便于整目录迁移
    input.exe_path = to_stored_path(&resolved.to_string_lossy());
    if input.category.is_empty() {
        input.category = "未分类".to_string();
    }
    if input.icon.is_empty() {
        input.icon = "📦".to_string();
    }
    Ok(input)
}

fn decorate(tool: &mut PortableTool) {
    tool.exists = resolve_tool_path(&tool.exe_path).is_file();
}

fn decorate_all(tools: &mut [PortableTool]) {
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    if tools.is_empty() {
        return;
    }

    // 并行检查文件存在性并设置总超时：
    // 网络盘/已拔出的 U 盘等慢速路径可能让 is_file() 阻塞数十秒，
    // 超时未返回的条目保留存储中的原值，避免拖慢启动与刷新。
    let timeout = Duration::from_millis(600);
    let (job_tx, job_rx) = mpsc::channel::<(usize, PathBuf)>();
    let (res_tx, res_rx) = mpsc::channel::<(usize, bool)>();
    let job_rx = Arc::new(Mutex::new(job_rx));

    for (idx, tool) in tools.iter().enumerate() {
        let _ = job_tx.send((idx, resolve_tool_path(&tool.exe_path)));
    }
    drop(job_tx);

    // 限制并发线程数：工具很多时避免线程爆炸，慢速路径最多泄漏少量线程
    let workers = tools.len().clamp(1, 16);
    for _ in 0..workers {
        let job_rx = Arc::clone(&job_rx);
        let res_tx = res_tx.clone();
        std::thread::spawn(move || {
            loop {
                let job = job_rx.lock().ok().and_then(|rx| rx.recv().ok());
                let Some((idx, path)) = job else { break };
                let _ = res_tx.send((idx, path.is_file()));
            }
        });
    }
    drop(res_tx);

    let deadline = Instant::now() + timeout;
    let mut results = HashMap::new();
    while results.len() < tools.len() {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        match res_rx.recv_timeout(remaining) {
            Ok((idx, exists)) => {
                results.insert(idx, exists);
            }
            Err(_) => break,
        }
    }

    for (idx, tool) in tools.iter_mut().enumerate() {
        if let Some(exists) = results.get(&idx) {
            tool.exists = *exists;
        }
    }
}

/// 把检查结果缓存回内存，后续统计直接复用，避免重复磁盘检查
fn cache_exists(state: &AppState, all: &[PortableTool]) {
    let Ok(mut tools) = state.tools.lock() else {
        return;
    };
    let map: HashMap<&str, bool> = all.iter().map(|t| (t.id.as_str(), t.exists)).collect();
    for tool in tools.iter_mut() {
        if let Some(exists) = map.get(tool.id.as_str()) {
            tool.exists = *exists;
        }
    }
}

fn compute_stats(all: &[PortableTool]) -> Stats {
    let mut category_map: HashMap<String, CategoryStat> = HashMap::new();
    for tool in all {
        let entry = category_map
            .entry(tool.category.clone())
            .or_insert_with(|| CategoryStat {
                category: tool.category.clone(),
                count: 0,
                size_mb: 0.0,
                launches: 0,
            });
        entry.count += 1;
        entry.size_mb += tool.size_mb;
        entry.launches += tool.launch_count;
    }
    let mut category_stats: Vec<CategoryStat> = category_map.into_values().collect();
    category_stats.sort_by(|a, b| b.count.cmp(&a.count).then(b.launches.cmp(&a.launches)));

    let mut top_tools: Vec<PortableTool> =
        all.iter().filter(|t| t.launch_count > 0).cloned().collect();
    top_tools.sort_by(|a, b| b.launch_count.cmp(&a.launch_count));
    top_tools.truncate(6);

    let mut recent_tools: Vec<PortableTool> = all
        .iter()
        .filter(|t| t.last_launched_at.is_some())
        .cloned()
        .collect();
    recent_tools.sort_by(|a, b| b.last_launched_at.cmp(&a.last_launched_at));
    recent_tools.truncate(6);

    Stats {
        total_tools: all.len(),
        total_launches: all.iter().map(|t| t.launch_count).sum(),
        favorite_count: all.iter().filter(|t| t.favorite).count(),
        total_size_mb: all.iter().map(|t| t.size_mb).sum(),
        missing_count: all.iter().filter(|t| !t.exists).count(),
        category_stats,
        top_tools,
        recent_tools,
    }
}

/// 一次启动的附加选项：选哪套模板、额外参数、是否强制管理员
#[derive(Debug, Clone, Default)]
pub struct LaunchSpec {
    /// 使用的启动模板下标（None 表示工具默认参数）
    pub profile: Option<usize>,
    /// 追加到命令行的参数，如拖到卡片上的文件路径
    pub extra_args: Vec<String>,
    /// 本次以管理员身份启动
    pub force_admin: bool,
}

/// 参数里含空格时用引号包裹，避免被拆成多个参数
fn quote_arg(arg: &str) -> String {
    if arg.is_empty() || arg.contains([' ', '\t']) {
        format!("\"{arg}\"")
    } else {
        arg.to_string()
    }
}

/// 启动工具：elevated 时以管理员权限运行（ShellExecuteW "runas"，触发 UAC 提示）
#[cfg(windows)]
fn spawn_detached(exe: &Path, elevated: bool, args: &str, working_dir: &str) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;

    #[allow(non_snake_case)]
    unsafe extern "system" {
        fn ShellExecuteW(
            hwnd: *mut std::ffi::c_void,
            lp_operation: *const u16,
            lp_file: *const u16,
            lp_parameters: *const u16,
            lp_directory: *const u16,
            n_show_cmd: i32,
        ) -> *mut std::ffi::c_void;
    }
    const SW_SHOWNORMAL: i32 = 1;

    fn wide(s: &std::ffi::OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    let verb: Vec<u16> = if elevated {
        "runas\0".encode_utf16().collect()
    } else {
        "open\0".encode_utf16().collect()
    };
    let file = wide(exe.as_os_str());
    let params = if args.trim().is_empty() {
        Vec::new()
    } else {
        wide(std::ffi::OsStr::new(args))
    };
    // 未指定工作目录时沿用可执行文件所在目录
    let dir = if working_dir.trim().is_empty() {
        exe.parent()
            .map(|p| wide(p.as_os_str()))
            .unwrap_or_default()
    } else {
        wide(std::ffi::OsStr::new(working_dir))
    };
    let params_ptr = if params.is_empty() {
        std::ptr::null()
    } else {
        params.as_ptr()
    };
    let dir_ptr = if dir.is_empty() {
        std::ptr::null()
    } else {
        dir.as_ptr()
    };

    let ret = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            params_ptr,
            dir_ptr,
            SW_SHOWNORMAL,
        )
    };
    if (ret as isize) <= 32 {
        Err(match (ret as isize, elevated) {
            (2 | 3, _) => "启动失败：可执行文件不存在".into(),
            (5, true) => "已取消管理员授权或权限不足".into(),
            (5, false) => "启动失败：权限不足".into(),
            (code, _) => format!("启动失败（错误码 {code}）"),
        })
    } else {
        Ok(())
    }
}

/// 按空格切分启动参数，支持用引号包裹带空格的参数
#[cfg_attr(windows, allow(dead_code))]
fn split_args(args: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    for ch in args.chars() {
        match (quote, ch) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => current.push(c),
            (None, '"' | '\'') => quote = Some(ch),
            (None, c) if c.is_whitespace() => {
                if !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                }
            }
            (None, c) => current.push(c),
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

#[cfg(not(windows))]
fn spawn_detached(
    exe: &Path,
    _elevated: bool,
    args: &str,
    working_dir: &str,
) -> Result<(), String> {
    let mut cmd = Command::new(exe);
    cmd.args(split_args(args));
    if !working_dir.trim().is_empty() {
        cmd.current_dir(working_dir);
    } else if let Some(dir) = exe.parent() {
        cmd.current_dir(dir);
    }
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("启动失败: {e}"))
}

/// 在系统文件管理器中定位文件
#[cfg(windows)]
fn reveal_in_file_manager(path: &Path) -> Result<(), String> {
    std::process::Command::new("explorer")
        .arg(format!("/select,{}", path.display()))
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("打开位置失败: {e}"))
}

#[cfg(not(windows))]
fn reveal_in_file_manager(path: &Path) -> Result<(), String> {
    let target = path.parent().unwrap_or(path);
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(opener)
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("打开位置失败: {e}"))
}

/// 在系统文件管理器中打开数据目录
pub fn open_data_dir() -> Result<(), String> {
    let dir = store::resolve_data_file()
        .parent()
        .map(|dir| dir.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));

    #[cfg(windows)]
    let mut command = std::process::Command::new("explorer");
    #[cfg(not(windows))]
    let mut command = std::process::Command::new(if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    });

    command
        .arg(&dir)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("打开数据目录失败: {e}"))
}

impl AppState {
    fn lock_tools(&self) -> Result<std::sync::MutexGuard<'_, Vec<PortableTool>>, String> {
        self.tools.lock().map_err(|_| "数据锁获取失败".to_string())
    }

    pub fn list_tools(&self) -> Result<Vec<PortableTool>, String> {
        let mut result = {
            let tools = self.lock_tools()?;
            tools.clone()
        };
        result.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        decorate_all(&mut result);
        cache_exists(self, &result);
        Ok(result)
    }

    pub fn add_tool(&self, input: ToolInput) -> Result<PortableTool, String> {
        let input = normalize_input(input)?;
        let now = now_ms();
        let size_mb = file_size_mb(&resolve_tool_path(&input.exe_path));
        let mut tool = PortableTool {
            id: new_id(),
            name: input.name,
            alias: input.alias,
            exe_path: input.exe_path,
            args: input.args,
            working_dir: input.working_dir,
            profiles: input.profiles,
            icon: input.icon,
            icon_file: None,
            category: input.category,
            version: input.version,
            description: input.description,
            size_mb,
            tags: input.tags,
            favorite: input.favorite,
            run_as_admin: input.run_as_admin,
            created_at: now,
            updated_at: now,
            last_launched_at: None,
            launch_count: 0,
            exists: true,
        };
        let resolved = resolve_tool_path(&tool.exe_path);
        tool.exists = resolved.is_file();
        tool.icon_file = cache_icon(&resolved, &tool.id);

        let mut tools = self.lock_tools()?;
        tools.push(tool.clone());
        self.persist(&tools)?;
        Ok(tool)
    }

    pub fn update_tool(&self, id: &str, input: ToolInput) -> Result<PortableTool, String> {
        let input = normalize_input(input)?;
        let mut tools = self.lock_tools()?;
        let tool = tools
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| "未找到该工具".to_string())?;

        let old_exe_path = tool.exe_path.clone();
        tool.name = input.name;
        tool.alias = input.alias;
        tool.exe_path = input.exe_path;
        tool.args = input.args;
        tool.working_dir = input.working_dir;
        tool.profiles = input.profiles;
        tool.icon = input.icon;
        tool.category = input.category;
        tool.version = input.version;
        tool.description = input.description;
        tool.size_mb = file_size_mb(&resolve_tool_path(&tool.exe_path));
        tool.tags = input.tags;
        tool.favorite = input.favorite;
        tool.run_as_admin = input.run_as_admin;
        tool.updated_at = now_ms();
        decorate(tool);

        // 可执行文件换了、或图标缓存丢了，就重新提取
        let icon_missing = tool
            .icon_file
            .as_deref()
            .map(|stored| !resolve_tool_path(stored).is_file())
            .unwrap_or(true);
        if icon_missing || old_exe_path != tool.exe_path {
            let resolved = resolve_tool_path(&tool.exe_path);
            let next_icon = cache_icon(&resolved, &tool.id);
            if next_icon.is_some() {
                tool.icon_file = next_icon;
            }
        }

        let result = tool.clone();
        self.persist(&tools)?;
        Ok(result)
    }

    /// 失效路径重新定位：更新路径、体积与图标
    pub fn relocate_tool(&self, id: &str, new_path: &str) -> Result<PortableTool, String> {
        let resolved = resolve_tool_path(new_path.trim());
        if !resolved.is_file() {
            return Err("所选文件不存在".into());
        }
        let mut tools = self.lock_tools()?;
        let tool = tools
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| "未找到该工具".to_string())?;
        tool.exe_path = to_stored_path(&resolved.to_string_lossy());
        tool.size_mb = file_size_mb(&resolved);
        tool.exists = true;
        tool.updated_at = now_ms();
        if let Some(icon) = cache_icon(&resolved, &tool.id) {
            tool.icon_file = Some(icon);
        }
        let result = tool.clone();
        self.persist(&tools)?;
        Ok(result)
    }

    pub fn delete_tool(&self, id: &str) -> Result<(), String> {
        let mut tools = self.lock_tools()?;
        let removed_icon = tools
            .iter()
            .find(|t| t.id == id)
            .and_then(|t| t.icon_file.clone());
        let before = tools.len();
        tools.retain(|t| t.id != id);
        if tools.len() == before {
            return Err("未找到该工具".into());
        }
        if let Some(stored) = removed_icon {
            let _ = fs::remove_file(resolve_tool_path(&stored));
        }
        self.persist(&tools)
    }

    pub fn toggle_favorite(&self, id: &str) -> Result<PortableTool, String> {
        let mut tools = self.lock_tools()?;
        let tool = tools
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| "未找到该工具".to_string())?;
        tool.favorite = !tool.favorite;
        tool.updated_at = now_ms();
        decorate(tool);
        let result = tool.clone();
        self.persist(&tools)?;
        Ok(result)
    }

    /// 按启动模板启动：profile 指定模板下标，extra_args 追加命令行参数（如拖入的文件）
    pub fn launch_tool(&self, id: &str, spec: LaunchSpec) -> Result<PortableTool, String> {
        let mut tools = self.lock_tools()?;
        let tool = tools
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| "未找到该工具".to_string())?;

        let exe = resolve_tool_path(&tool.exe_path);
        if !exe.is_file() {
            return Err("可执行文件不存在，可能已被移动或删除".into());
        }

        let profile = spec.profile.and_then(|index| tool.profiles.get(index));
        let base_args = profile
            .map(|profile| profile.args.as_str())
            .filter(|args| !args.trim().is_empty())
            .unwrap_or(tool.args.as_str());
        let working_dir = profile
            .map(|profile| profile.working_dir.as_str())
            .filter(|dir| !dir.trim().is_empty())
            .unwrap_or(tool.working_dir.as_str());

        let mut args = base_args.trim().to_string();
        for extra in &spec.extra_args {
            if !args.is_empty() {
                args.push(' ');
            }
            args.push_str(&quote_arg(extra));
        }

        spawn_detached(
            &exe,
            tool.run_as_admin || spec.force_admin,
            &args,
            working_dir,
        )?;

        tool.launch_count += 1;
        tool.last_launched_at = Some(now_ms());
        tool.updated_at = now_ms();
        let result = tool.clone();
        self.persist(&tools)?;
        Ok(result)
    }

    pub fn reveal_tool(&self, id: &str) -> Result<(), String> {
        let tools = self.lock_tools()?;
        let tool = tools
            .iter()
            .find(|t| t.id == id)
            .ok_or_else(|| "未找到该工具".to_string())?;
        let abs = resolve_tool_path(&tool.exe_path);
        reveal_in_file_manager(&abs)
    }

    /// 批量设置收藏状态，返回实际改动数量
    pub fn set_favorite_many(&self, ids: &[String], favorite: bool) -> Result<usize, String> {
        let mut tools = self.lock_tools()?;
        let now = now_ms();
        let mut changed = 0;
        for tool in tools.iter_mut() {
            if ids.iter().any(|id| id == &tool.id) && tool.favorite != favorite {
                tool.favorite = favorite;
                tool.updated_at = now;
                changed += 1;
            }
        }
        if changed > 0 {
            self.persist(&tools)?;
        }
        Ok(changed)
    }

    /// 批量改分类
    pub fn set_category_many(&self, ids: &[String], category: &str) -> Result<usize, String> {
        let category = category.trim();
        let category = if category.is_empty() {
            "未分类"
        } else {
            category
        };
        let mut tools = self.lock_tools()?;
        let now = now_ms();
        let mut changed = 0;
        for tool in tools.iter_mut() {
            if ids.iter().any(|id| id == &tool.id) && tool.category != category {
                tool.category = category.to_string();
                tool.updated_at = now;
                changed += 1;
            }
        }
        if changed > 0 {
            self.persist(&tools)?;
        }
        Ok(changed)
    }

    /// 批量加标签（已存在的标签会跳过）
    pub fn add_tags_many(&self, ids: &[String], tags: &[String]) -> Result<usize, String> {
        let mut tools = self.lock_tools()?;
        let now = now_ms();
        let mut changed = 0;
        for tool in tools.iter_mut() {
            if !ids.iter().any(|id| id == &tool.id) {
                continue;
            }
            let mut touched = false;
            for tag in tags {
                if !tool.tags.iter().any(|existing| existing == tag) {
                    tool.tags.push(tag.clone());
                    touched = true;
                }
            }
            if touched {
                tool.updated_at = now;
                changed += 1;
            }
        }
        if changed > 0 {
            self.persist(&tools)?;
        }
        Ok(changed)
    }

    /// 批量移除标签
    pub fn remove_tags_many(&self, ids: &[String], tags: &[String]) -> Result<usize, String> {
        let mut tools = self.lock_tools()?;
        let now = now_ms();
        let mut changed = 0;
        for tool in tools.iter_mut() {
            if !ids.iter().any(|id| id == &tool.id) {
                continue;
            }
            let before = tool.tags.len();
            tool.tags
                .retain(|existing| !tags.iter().any(|tag| tag == existing));
            if tool.tags.len() != before {
                tool.updated_at = now;
                changed += 1;
            }
        }
        if changed > 0 {
            self.persist(&tools)?;
        }
        Ok(changed)
    }

    /// 批量删除记录（同时清理图标缓存），返回删除数量
    pub fn delete_many(&self, ids: &[String]) -> Result<usize, String> {
        let mut tools = self.lock_tools()?;
        let removed_icons: Vec<String> = tools
            .iter()
            .filter(|tool| ids.iter().any(|id| id == &tool.id))
            .filter_map(|tool| tool.icon_file.clone())
            .collect();
        let before = tools.len();
        tools.retain(|tool| !ids.iter().any(|id| id == &tool.id));
        let removed = before - tools.len();
        if removed == 0 {
            return Ok(0);
        }
        for stored in removed_icons {
            let _ = fs::remove_file(resolve_tool_path(&stored));
        }
        self.persist(&tools)?;
        Ok(removed)
    }

    /// 分类重命名：把分类 from 下的工具全部改到 to
    pub fn rename_category(&self, from: &str, to: &str) -> Result<usize, String> {
        let to = to.trim();
        if to.is_empty() {
            return Err("分类名称不能为空".into());
        }
        let mut tools = self.lock_tools()?;
        let now = now_ms();
        let mut changed = 0;
        for tool in tools.iter_mut() {
            if tool.category == from {
                tool.category = to.to_string();
                tool.updated_at = now;
                changed += 1;
            }
        }
        if changed > 0 {
            self.persist(&tools)?;
        }
        Ok(changed)
    }

    /// 删除分类：其中的工具移动到「未分类」
    pub fn delete_category(&self, name: &str) -> Result<usize, String> {
        let mut tools = self.lock_tools()?;
        let now = now_ms();
        let mut changed = 0;
        for tool in tools.iter_mut() {
            if tool.category == name {
                tool.category = "未分类".to_string();
                tool.updated_at = now;
                changed += 1;
            }
        }
        if changed > 0 {
            self.persist(&tools)?;
        }
        Ok(changed)
    }

    /// 整组启动：逐个拉起并统计成功/失败，最后只落盘一次
    /// 返回（成功启动的工具名列表，失败信息列表）
    pub fn launch_many(&self, ids: &[String]) -> Result<(Vec<String>, Vec<String>), String> {
        let mut tools = self.lock_tools()?;
        let now = now_ms();
        let mut launched: Vec<String> = Vec::new();
        let mut errors: Vec<String> = Vec::new();
        for tool in tools.iter_mut() {
            if !ids.iter().any(|id| id == &tool.id) {
                continue;
            }
            let exe = resolve_tool_path(&tool.exe_path);
            if !exe.is_file() {
                errors.push(format!("{}：可执行文件不存在", tool.name));
                continue;
            }
            match spawn_detached(
                &exe,
                tool.run_as_admin,
                tool.args.trim(),
                tool.working_dir.trim(),
            ) {
                Ok(()) => {
                    tool.launch_count += 1;
                    tool.last_launched_at = Some(now);
                    tool.updated_at = now;
                    launched.push(tool.name.clone());
                }
                Err(err) => errors.push(format!("{}：{err}", tool.name)),
            }
        }
        if !launched.is_empty() {
            self.persist(&tools)?;
        }
        Ok((launched, errors))
    }

    /// 一次性返回工具列表与统计，只做一次文件存在性检查，是启动/刷新的主入口
    pub fn load_overview(&self) -> Result<Overview, String> {
        let mut all = {
            let tools = self.lock_tools()?;
            tools.clone()
        };
        decorate_all(&mut all);
        cache_exists(self, &all);

        let mut sorted = all.clone();
        sorted.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        let stats = compute_stats(&all);
        Ok(Overview {
            tools: sorted,
            stats,
        })
    }

    /// exists 直接复用内存缓存，不做重复磁盘检查
    pub fn get_stats(&self) -> Result<Stats, String> {
        let all = {
            let tools = self.lock_tools()?;
            tools.clone()
        };
        Ok(compute_stats(&all))
    }

    pub fn export_data(&self, path: &str) -> Result<usize, String> {
        let tools = self.lock_tools()?;
        let json = store::serialize_tools(&tools)?;
        fs::write(path, json).map_err(|e| format!("导出失败: {e}"))?;
        Ok(tools.len())
    }

    /// 导出指定 id 的工具（用于「导出选中」）
    pub fn export_selected(&self, ids: &[String], path: &str) -> Result<usize, String> {
        let tools = self.lock_tools()?;
        let selected: Vec<PortableTool> = tools
            .iter()
            .filter(|tool| ids.iter().any(|id| id == &tool.id))
            .cloned()
            .collect();
        if selected.is_empty() {
            return Err("没有可导出的工具".into());
        }
        let json = store::serialize_tools(&selected)?;
        fs::write(path, json).map_err(|e| format!("导出失败: {e}"))?;
        Ok(selected.len())
    }

    /// 导出为 CSV（Excel 可直接打开）
    pub fn export_csv(&self, path: &str) -> Result<usize, String> {
        let tools = self.lock_tools()?;
        let mut out = String::new();
        out.push_str(
            "名称,别名,分类,可执行文件路径,版本,体积MB,标签,启动次数,最近启动,收藏,管理员\n",
        );
        for tool in tools.iter() {
            let last = tool
                .last_launched_at
                .map(|ms| crate::format::date_time(Some(ms)))
                .unwrap_or_default();
            out.push_str(&csv_line(&[
                &tool.name,
                &tool.alias,
                &tool.category,
                &tool.exe_path,
                &tool.version,
                &format!("{:.2}", tool.size_mb),
                &tool.tags.join("|"),
                &tool.launch_count.to_string(),
                &last,
                if tool.favorite { "是" } else { "否" },
                if tool.run_as_admin { "是" } else { "否" },
            ]));
        }
        fs::write(path, out).map_err(|e| format!("导出失败: {e}"))?;
        Ok(tools.len())
    }

    pub fn import_data(&self, path: &str) -> Result<usize, String> {
        let content = fs::read_to_string(path).map_err(|e| format!("读取文件失败: {e}"))?;
        let imported = store::parse_tools(&content)?;

        let mut tools = self.lock_tools()?;
        let existing: std::collections::HashSet<String> =
            tools.iter().map(|t| t.id.clone()).collect();
        let mut added = 0usize;
        for mut tool in imported {
            if existing.contains(&tool.id) {
                continue;
            }
            tool.exe_path = to_stored_path(&tool.exe_path);
            tool.exists = resolve_tool_path(&tool.exe_path).is_file();
            tools.push(tool);
            added += 1;
        }
        self.persist(&tools)?;
        Ok(added)
    }

    /// 覆盖导入：清空现有数据后写入导入内容（导入前会自动快照，可反悔）
    pub fn import_data_replace(&self, path: &str) -> Result<usize, String> {
        let content = fs::read_to_string(path).map_err(|e| format!("读取文件失败: {e}"))?;
        let mut imported = store::parse_tools(&content)?;

        let mut tools = self.lock_tools()?;
        for tool in imported.iter_mut() {
            tool.exe_path = to_stored_path(&tool.exe_path);
            tool.exists = resolve_tool_path(&tool.exe_path).is_file();
        }
        let count = imported.len();
        *tools = imported;
        self.persist(&tools)?;
        Ok(count)
    }
}

/// CSV 单元格转义：含逗号/引号/换行时用双引号包裹
fn csv_line(fields: &[&str]) -> String {
    let mut line = String::new();
    for (idx, field) in fields.iter().enumerate() {
        if idx > 0 {
            line.push(',');
        }
        if field.contains([',', '"', '\n', '\r']) {
            line.push('"');
            line.push_str(&field.replace('"', "\"\""));
            line.push('"');
        } else {
            line.push_str(field);
        }
    }
    line.push('\n');
    line
}

/// 按可执行文件路径（忽略大小写）分组，返回数量 > 1 的重复组
pub fn duplicate_groups(tools: &[PortableTool]) -> Vec<Vec<PortableTool>> {
    let mut map: HashMap<String, Vec<PortableTool>> = HashMap::new();
    for tool in tools {
        let key = resolve_tool_path(&tool.exe_path)
            .to_string_lossy()
            .to_lowercase();
        map.entry(key).or_default().push(tool.clone());
    }
    let mut groups: Vec<Vec<PortableTool>> = map
        .into_values()
        .filter(|group| group.len() > 1)
        .collect();
    groups.sort_by(|a, b| b.len().cmp(&a.len()));
    groups
}
