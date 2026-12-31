use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    AppContext, ClipboardItem, Context, Div, Entity, ExternalPaths, FocusHandle, IntoElement,
    KeyDownEvent, Modifiers, ParentElement, Pixels, Point, Render, Styled, Window, div, rgba,
};

use crate::model::{LaunchProfile, PortableTool, Stats, ToolInput};
use crate::service::LaunchSpec;
use crate::settings;
use crate::store::AppState;
use crate::text_input::TextInput;
use crate::theme;
use crate::ui::{self, eid};
use crate::winmeta;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PageId {
    Dashboard,
    Tools,
    Stats,
    Diagnostics,
    Settings,
}

impl PageId {
    fn meta(self) -> (&'static str, &'static str) {
        match self {
            PageId::Dashboard => ("仪表盘", "便携软件库总览与最近动态"),
            PageId::Tools => ("工具库", "登记、检索并启动你的便携软件"),
            PageId::Stats => ("数据统计", "使用行为与数据构成分析"),
            PageId::Diagnostics => ("诊断", "重复检测、失效路径与运行环境信息"),
            PageId::Settings => ("设置", "数据备份、快捷键与系统集成"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    Created,
    Name,
    Launches,
    Recent,
    Size,
}

impl SortKey {
    pub(crate) fn label(self) -> &'static str {
        match self {
            SortKey::Created => "最近添加",
            SortKey::Name => "名称",
            SortKey::Launches => "启动次数",
            SortKey::Recent => "最近使用",
            SortKey::Size => "占用空间",
        }
    }

    pub(crate) fn all() -> [SortKey; 5] {
        [
            SortKey::Created,
            SortKey::Name,
            SortKey::Launches,
            SortKey::Recent,
            SortKey::Size,
        ]
    }
}

/// 工具库的展示方式
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Grid,
    List,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Info,
}

pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub text: String,
}

/// 添加/编辑工具的表单状态
pub struct FormState {
    pub editing_id: Option<String>,
    pub name: Entity<TextInput>,
    pub alias: Entity<TextInput>,
    pub exe_path: Entity<TextInput>,
    pub args: Entity<TextInput>,
    pub working_dir: Entity<TextInput>,
    pub category: Entity<TextInput>,
    pub version: Entity<TextInput>,
    pub tags: Entity<TextInput>,
    pub description: Entity<TextInput>,
    /// 启动模板编辑区，每行一组「名称 + 参数 + 工作目录」
    pub profiles: Vec<ProfileFormState>,
    pub icon: String,
    pub favorite: bool,
    pub run_as_admin: bool,
    pub error: Option<String>,
}

/// 表单里的一行启动模板
pub struct ProfileFormState {
    pub name: Entity<TextInput>,
    pub args: Entity<TextInput>,
    pub working_dir: Entity<TextInput>,
}

/// 卡片右键菜单（位置为窗口内坐标）
pub struct ToolMenu {
    pub tool_id: String,
    pub position: Point<Pixels>,
}

/// 确认弹窗的用途
#[derive(Clone)]
pub enum ConfirmKind {
    /// 删除工具记录
    Delete,
    /// 覆盖导入（清空现有数据）
    ReplaceImport { path: String },
}

pub struct ConfirmState {
    pub kind: ConfirmKind,
    /// 待删除的工具 id（支持批量）；覆盖导入时为空
    pub ids: Vec<String>,
    /// 弹窗里展示的对象名称
    pub label: String,
}

/// 通用输入弹窗的用途
#[derive(Clone)]
pub enum PromptKind {
    /// 重命名分类
    RenameCategory { from: String },
    /// 批量设置分类
    SetCategory,
    /// 批量添加标签
    AddTags,
    /// 批量移除标签
    RemoveTags,
    /// 把当前选中存成集合
    NewCollection,
}

/// 通用输入弹窗（重命名分类 / 改分类 / 加标签 / 新建集合共用）
pub struct PromptState {
    pub kind: PromptKind,
    pub title: String,
    pub hint: String,
    pub confirm: String,
    pub value: Entity<TextInput>,
    pub error: Option<String>,
}

/// 用 exe 内的版本信息预填表单（“浏览”与拖拽共用）
fn prefill_from_exe(form: &FormState, path: &Path, cx: &mut Context<ToolboxApp>) {
    let info = winmeta::inspect(path);
    let path_text = path.to_string_lossy().to_string();
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_default();

    let (name, version, description) = match &info {
        Some(info) => (
            info.name.clone().unwrap_or_else(|| stem.clone()),
            info.version.clone().unwrap_or_default(),
            info.description.clone().unwrap_or_default(),
        ),
        None => (stem, String::new(), String::new()),
    };

    form.exe_path
        .update(cx, |input, cx| input.set_content(path_text, cx));

    let name_empty = form.name.read(cx).content().trim().is_empty();
    let version_empty = form.version.read(cx).content().trim().is_empty();
    let description_empty = form.description.read(cx).content().trim().is_empty();

    if description_empty && !description.trim().is_empty() && description != name {
        form.description
            .update(cx, |input, cx| input.set_content(description, cx));
    }
    if name_empty && !name.trim().is_empty() {
        form.name
            .update(cx, |input, cx| input.set_content(name, cx));
    }
    if version_empty && !version.trim().is_empty() {
        form.version
            .update(cx, |input, cx| input.set_content(version, cx));
    }
}

/// 把「逗号分隔」的输入切成标签列表（中英文逗号都支持）
fn parse_tags(text: &str) -> Vec<String> {
    text.split([',', '，'])
        .map(|tag| tag.trim().to_string())
        .filter(|tag| !tag.is_empty())
        .collect()
}

/// 新建一行启动模板输入框
fn new_profile_row(
    cx: &mut Context<ToolboxApp>,
    name_text: String,
    args_text: String,
    working_dir_text: String,
) -> ProfileFormState {
    let name = cx.new(|cx| TextInput::new("模板名称（如：安全模式）", None, cx));
    let args = cx.new(|cx| TextInput::new("启动参数（可留空）", None, cx));
    let working_dir = cx.new(|cx| TextInput::new("工作目录（可留空）", None, cx));
    name.update(cx, |input, cx| input.set_content(name_text, cx));
    args.update(cx, |input, cx| input.set_content(args_text, cx));
    working_dir.update(cx, |input, cx| input.set_content(working_dir_text, cx));
    ProfileFormState {
        name,
        args,
        working_dir,
    }
}

pub struct ToolboxApp {
    pub(crate) page: PageId,
    pub(crate) tools: Vec<PortableTool>,
    pub(crate) stats: Option<Stats>,
    pub(crate) repo: Arc<AppState>,
    pub(crate) data_path: String,
    pub(crate) toasts: Vec<Toast>,
    next_toast_id: u64,
    pub(crate) form: Option<FormState>,
    pub(crate) confirm: Option<ConfirmState>,
    pub(crate) search: Entity<TextInput>,
    pub(crate) category: Option<String>,
    pub(crate) sort: SortKey,
    pub(crate) view: ViewMode,
    /// 标签筛选
    pub(crate) tag_filter: Option<String>,
    /// 仅看收藏 / 仅看失效路径
    pub(crate) only_favorite: bool,
    pub(crate) only_missing: bool,
    /// 当前应用的集合 id
    pub(crate) collection: Option<String>,
    /// 多选：待批量操作的工具 id 集合
    pub(crate) selection: BTreeSet<String>,
    /// Shift 范围选择的锚点
    selection_anchor: Option<String>,
    /// 分类管理面板是否展开
    pub(crate) category_panel: bool,
    /// 通用输入弹窗
    pub(crate) prompt: Option<PromptState>,
    /// 键盘导航下当前选中的工具 id
    pub(crate) selected_id: Option<String>,
    /// 鼠标悬停的卡片 id，拖文件到卡片上时作为启动参数
    pub(crate) hover_card: Option<String>,
    /// 卡片右键菜单
    pub(crate) menu: Option<ToolMenu>,
    /// 窗口级焦点，保证焦点不在输入框时也能收到快捷键
    focus_handle: FocusHandle,
}

impl ToolboxApp {
    pub fn new(repo: Arc<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        let (tools, stats) = match repo.load_overview() {
            Ok(overview) => (overview.tools, Some(overview.stats)),
            Err(_) => (Vec::new(), None),
        };
        let data_path = repo.data_file_path();
        let search =
            cx.new(|cx| TextInput::new("搜索名称、路径、描述或标签…", Some("🔍".into()), cx));
        cx.observe(&search, |_, _, cx| cx.notify()).detach();

        // 从托盘/快速面板唤起时可能指定了要落到的页面
        let page = crate::shell::take_pending_page(&**cx).unwrap_or(PageId::Dashboard);

        Self {
            page,
            tools,
            stats,
            repo,
            data_path,
            toasts: Vec::new(),
            next_toast_id: 1,
            form: None,
            confirm: None,
            search,
            category: None,
            sort: SortKey::Created,
            view: ViewMode::Grid,
            tag_filter: None,
            only_favorite: false,
            only_missing: false,
            collection: None,
            selection: BTreeSet::new(),
            selection_anchor: None,
            category_panel: false,
            prompt: None,
            selected_id: None,
            hover_card: None,
            menu: None,
            focus_handle,
        }
    }

    // ---------- 数据操作 ----------

    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        match self.repo.load_overview() {
            Ok(overview) => {
                self.tools = overview.tools;
                self.stats = Some(overview.stats);
            }
            Err(err) => self.toast(ToastKind::Error, format!("加载数据失败：{err}"), cx),
        }
        self.data_path = self.repo.data_file_path();
        cx.notify();
    }

    pub(crate) fn toast(
        &mut self,
        kind: ToastKind,
        text: impl Into<String>,
        cx: &mut Context<Self>,
    ) {
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        self.toasts.push(Toast {
            id,
            kind,
            text: text.into(),
        });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(3200))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.toasts.retain(|toast| toast.id != id);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn on_launch(&mut self, id: &str, cx: &mut Context<Self>) {
        self.launch_tool(id, LaunchSpec::default(), cx);
    }

    /// 按附加选项启动工具并给出反馈
    pub(crate) fn launch_tool(&mut self, id: &str, spec: LaunchSpec, cx: &mut Context<Self>) {
        let profile_index = spec.profile;
        match self.repo.launch_tool(id, spec) {
            Ok(tool) => {
                let profile_name = profile_index
                    .and_then(|index| tool.profiles.get(index))
                    .map(|profile| profile.name.clone());
                crate::settings::record_launch(&**cx, &tool.id, &tool.name, profile_name);
                self.toast(ToastKind::Success, format!("已启动 {}", tool.name), cx);
                self.refresh(cx);
            }
            Err(err) => self.toast(ToastKind::Error, err, cx),
        }
    }

    pub(crate) fn on_reveal(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Err(err) = self.repo.reveal_tool(id) {
            self.toast(ToastKind::Error, err, cx);
        }
    }

    pub(crate) fn on_toggle_favorite(&mut self, id: &str, cx: &mut Context<Self>) {
        match self.repo.toggle_favorite(id) {
            Ok(_) => self.refresh(cx),
            Err(err) => self.toast(ToastKind::Error, err, cx),
        }
    }

    pub(crate) fn request_delete(&mut self, tool: &PortableTool, cx: &mut Context<Self>) {
        self.confirm = Some(ConfirmState {
            kind: ConfirmKind::Delete,
            ids: vec![tool.id.clone()],
            label: format!("「{}」", tool.name),
        });
        cx.notify();
    }

    /// 批量删除前确认
    pub(crate) fn request_delete_selection(&mut self, cx: &mut Context<Self>) {
        let ids = self.target_ids();
        if ids.is_empty() {
            return;
        }
        let label = if ids.len() == 1 {
            let name = self
                .tools
                .iter()
                .find(|tool| tool.id == ids[0])
                .map(|tool| tool.name.clone())
                .unwrap_or_default();
            format!("「{name}」")
        } else {
            format!("选中的 {} 个工具", ids.len())
        };
        self.confirm = Some(ConfirmState {
            kind: ConfirmKind::Delete,
            ids,
            label,
        });
        cx.notify();
    }

    /// 确认弹窗的提交动作：删除或覆盖导入
    pub(crate) fn confirm_action(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.confirm.take() else {
            return;
        };
        match target.kind {
            ConfirmKind::Delete => {
                let many = target.ids.len() > 1;
                match self.repo.delete_many(&target.ids) {
                    Ok(count) => {
                        let text = if many {
                            format!("已删除 {count} 条工具记录")
                        } else {
                            format!("已删除{}", target.label)
                        };
                        self.selection.clear();
                        self.toast(ToastKind::Success, text, cx);
                        self.refresh(cx);
                    }
                    Err(err) => self.toast(ToastKind::Error, err, cx),
                }
            }
            ConfirmKind::ReplaceImport { path } => {
                match self.repo.import_data_replace(&path) {
                    Ok(count) => {
                        self.toast(
                            ToastKind::Success,
                            format!("覆盖导入完成，现有 {count} 条记录"),
                            cx,
                        );
                        self.refresh(cx);
                    }
                    Err(err) => self.toast(ToastKind::Error, err, cx),
                }
            }
        }
    }

    // ---------- 表单 ----------

    pub(crate) fn open_form(
        &mut self,
        editing: Option<PortableTool>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let form = self.build_form(editing, cx);
        let focus = form.name.read(cx).handle();
        self.form = Some(form);
        window.focus(&focus, cx);
        cx.notify();
    }

    fn build_form(&self, editing: Option<PortableTool>, cx: &mut Context<Self>) -> FormState {
        let name = cx.new(|cx| TextInput::new("如：7-Zip 便携版", None, cx));
        let alias = cx.new(|cx| TextInput::new("如：7z（可留空）", None, cx));
        let exe_path = cx.new(|cx| TextInput::new(r"D:\Portable\App\app.exe", None, cx));
        let args = cx.new(|cx| TextInput::new("如：--portable（可留空）", None, cx));
        let working_dir = cx.new(|cx| TextInput::new("留空则使用程序所在目录", None, cx));
        let category = cx.new(|cx| TextInput::new("如：压缩工具", None, cx));
        let version = cx.new(|cx| TextInput::new("如：24.08", None, cx));
        let tags = cx.new(|cx| TextInput::new("压缩, 开源, 免费", None, cx));
        let description = cx.new(|cx| TextInput::new("这个工具的用途、特点……", None, cx));

        let (editing_id, icon, favorite, run_as_admin, profiles) = match editing {
            Some(tool) => {
                name.update(cx, |input, cx| input.set_content(tool.name.clone(), cx));
                exe_path.update(cx, |input, cx| input.set_content(tool.exe_path.clone(), cx));
                args.update(cx, |input, cx| input.set_content(tool.args.clone(), cx));
                working_dir.update(cx, |input, cx| {
                    input.set_content(tool.working_dir.clone(), cx)
                });
                category.update(cx, |input, cx| input.set_content(tool.category.clone(), cx));
                version.update(cx, |input, cx| input.set_content(tool.version.clone(), cx));
                tags.update(cx, |input, cx| input.set_content(tool.tags.join(", "), cx));
                description.update(cx, |input, cx| {
                    input.set_content(tool.description.clone(), cx)
                });
                alias.update(cx, |input, cx| input.set_content(tool.alias.clone(), cx));
                let profiles = tool
                    .profiles
                    .iter()
                    .map(|profile| {
                        new_profile_row(
                            cx,
                            profile.name.clone(),
                            profile.args.clone(),
                            profile.working_dir.clone(),
                        )
                    })
                    .collect();
                (
                    Some(tool.id),
                    tool.icon,
                    tool.favorite,
                    tool.run_as_admin,
                    profiles,
                )
            }
            None => (None, "🧰".to_string(), false, false, Vec::new()),
        };

        FormState {
            editing_id,
            name,
            alias,
            exe_path,
            args,
            working_dir,
            category,
            version,
            tags,
            description,
            profiles,
            icon,
            favorite,
            run_as_admin,
            error: None,
        }
    }

    pub(crate) fn close_form(&mut self, cx: &mut Context<Self>) {
        self.form = None;
        cx.notify();
    }

    pub(crate) fn open_form_for_path(
        &mut self,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let form = self.build_form(None, cx);
        prefill_from_exe(&form, &path, cx);
        let focus = form.name.read(cx).handle();
        self.form = Some(form);
        window.focus(&focus, cx);
        cx.notify();
    }

    pub(crate) fn pick_executable(&mut self, cx: &mut Context<Self>) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("可执行文件", &["exe", "bat", "cmd", "com", "msc"])
            .pick_file()
        else {
            return;
        };
        let Some(form) = &self.form else {
            return;
        };
        prefill_from_exe(form, &path, cx);
        cx.notify();
    }

    pub(crate) fn pick_working_dir(&mut self, cx: &mut Context<Self>) {
        let Some(path) = rfd::FileDialog::new().pick_folder() else {
            return;
        };
        let Some(form) = &self.form else {
            return;
        };
        let text = path.to_string_lossy().to_string();
        form.working_dir
            .update(cx, |input, cx| input.set_content(text, cx));
        cx.notify();
    }

    /// 失效路径重新定位：选一个新文件替换旧路径
    pub(crate) fn on_relocate(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(tool) = self.tools.iter().find(|tool| tool.id == id).cloned() else {
            return;
        };
        let mut dialog =
            rfd::FileDialog::new().add_filter("可执行文件", &["exe", "bat", "cmd", "com", "msc"]);
        let old = crate::service::resolve_tool_path(&tool.exe_path);
        if let Some(dir) = old.parent().filter(|dir| dir.is_dir()) {
            dialog = dialog.set_directory(dir);
        }
        let Some(path) = dialog.pick_file() else {
            return;
        };
        match self.repo.relocate_tool(id, &path.to_string_lossy()) {
            Ok(tool) => {
                self.toast(
                    ToastKind::Success,
                    format!("已重新定位「{}」", tool.name),
                    cx,
                );
                self.refresh(cx);
            }
            Err(err) => self.toast(ToastKind::Error, err, cx),
        }
    }

    // ---------- 卡片菜单 ----------

    pub(crate) fn open_menu(&mut self, id: &str, position: Point<Pixels>, cx: &mut Context<Self>) {
        self.menu = Some(ToolMenu {
            tool_id: id.to_string(),
            position,
        });
        cx.notify();
    }

    pub(crate) fn close_menu(&mut self, cx: &mut Context<Self>) {
        if self.menu.take().is_some() {
            cx.notify();
        }
    }

    /// 用指定模板/管理员权限启动，并收起菜单
    pub(crate) fn menu_launch(
        &mut self,
        profile: Option<usize>,
        admin: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = self.menu.take() else {
            return;
        };
        self.launch_tool(
            &menu.tool_id,
            LaunchSpec {
                profile,
                force_admin: admin,
                ..Default::default()
            },
            cx,
        );
    }

    pub(crate) fn menu_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(menu) = self.menu.take() else {
            return;
        };
        let editing = self
            .tools
            .iter()
            .find(|tool| tool.id == menu.tool_id)
            .cloned();
        self.open_form(editing, window, cx);
    }

    pub(crate) fn menu_reveal(&mut self, cx: &mut Context<Self>) {
        let Some(menu) = self.menu.take() else {
            return;
        };
        self.on_reveal(&menu.tool_id, cx);
    }

    pub(crate) fn menu_delete(&mut self, cx: &mut Context<Self>) {
        let Some(menu) = self.menu.take() else {
            return;
        };
        let target = self
            .tools
            .iter()
            .find(|tool| tool.id == menu.tool_id)
            .cloned();
        if let Some(tool) = target {
            self.request_delete(&tool, cx);
        }
    }

    /// 复制可执行文件的绝对路径
    pub(crate) fn menu_copy_path(&mut self, cx: &mut Context<Self>) {
        let Some(menu) = self.menu.take() else {
            return;
        };
        let Some(tool) = self.tools.iter().find(|tool| tool.id == menu.tool_id) else {
            return;
        };
        let path = crate::service::resolve_tool_path(&tool.exe_path);
        cx.write_to_clipboard(ClipboardItem::new_string(
            path.to_string_lossy().to_string(),
        ));
        self.toast(ToastKind::Success, "已复制可执行文件路径", cx);
    }

    // ---------- 多选 ----------

    /// 卡片点击：Shift 范围选择、Ctrl 追加/取消、普通点击单选
    pub(crate) fn select_card(&mut self, id: &str, modifiers: &Modifiers, cx: &mut Context<Self>) {
        let toggle = modifiers.control || modifiers.platform;
        if modifiers.shift {
            let list = self.filtered_tools(cx);
            let anchor = self
                .selection_anchor
                .clone()
                .unwrap_or_else(|| id.to_string());
            let pair = (
                list.iter().position(|tool| tool.id == anchor),
                list.iter().position(|tool| tool.id == id),
            );
            match pair {
                (Some(a), Some(b)) => {
                    let (start, end) = if a <= b { (a, b) } else { (b, a) };
                    self.selection = list[start..=end]
                        .iter()
                        .map(|tool| tool.id.clone())
                        .collect();
                }
                _ => self.selection = BTreeSet::from([id.to_string()]),
            }
        } else if toggle {
            if !self.selection.remove(id) {
                self.selection.insert(id.to_string());
            }
            self.selection_anchor = Some(id.to_string());
        } else {
            self.selection.clear();
            self.selection.insert(id.to_string());
            self.selection_anchor = Some(id.to_string());
        }
        self.selected_id = Some(id.to_string());
        cx.notify();
    }

    pub(crate) fn is_selected(&self, id: &str) -> bool {
        self.selection.contains(id)
    }

    pub(crate) fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.selection.clear();
        self.selection_anchor = None;
        cx.notify();
    }

    /// 全选当前筛选结果
    pub(crate) fn select_all(&mut self, cx: &mut Context<Self>) {
        self.selection = self
            .filtered_tools(cx)
            .iter()
            .map(|tool| tool.id.clone())
            .collect();
        self.selection_anchor = self.selection.iter().next().cloned();
        cx.notify();
    }

    /// 批量操作的目标：优先多选集合，其次键盘选中项
    pub(crate) fn target_ids(&self) -> Vec<String> {
        if !self.selection.is_empty() {
            return self.selection.iter().cloned().collect();
        }
        self.selected_id.iter().cloned().collect()
    }

    // ---------- 批量操作 ----------

    pub(crate) fn batch_launch(&mut self, cx: &mut Context<Self>) {
        let ids = self.target_ids();
        if ids.is_empty() {
            return;
        }
        match self.repo.launch_many(&ids) {
            Ok((launched, errors)) => {
                if !launched.is_empty() {
                    self.toast(
                        ToastKind::Success,
                        format!("已启动 {} 个工具", launched.len()),
                        cx,
                    );
                    for name in &launched {
                        if let Some(tool) = self.tools.iter().find(|tool| &tool.name == name) {
                            crate::settings::record_launch(&**cx, &tool.id, name, None);
                        }
                    }
                }
                if !errors.is_empty() {
                    let text = format!("{} 个启动失败：{}", errors.len(), errors.join("；"));
                    self.toast(ToastKind::Error, text, cx);
                }
                self.refresh(cx);
            }
            Err(err) => self.toast(ToastKind::Error, err, cx),
        }
    }

    pub(crate) fn batch_favorite(&mut self, favorite: bool, cx: &mut Context<Self>) {
        let ids = self.target_ids();
        if ids.is_empty() {
            return;
        }
        match self.repo.set_favorite_many(&ids, favorite) {
            Ok(changed) => {
                let verb = if favorite {
                    "加入收藏"
                } else {
                    "取消收藏"
                };
                if changed > 0 {
                    self.toast(
                        ToastKind::Success,
                        format!("已把 {changed} 个工具{verb}"),
                        cx,
                    );
                } else {
                    self.toast(ToastKind::Info, format!("这些工具都已{verb}"), cx);
                }
                self.refresh(cx);
            }
            Err(err) => self.toast(ToastKind::Error, err, cx),
        }
    }

    // ---------- 通用输入弹窗 ----------

    pub(crate) fn open_prompt(
        &mut self,
        kind: PromptKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let count = self.target_ids().len();
        let (title, hint, placeholder, confirm, prefill) = match &kind {
            PromptKind::RenameCategory { from } => (
                "重命名分类",
                "该分类下的工具会一起改用新名称".to_string(),
                "新的分类名称",
                "保存",
                from.clone(),
            ),
            PromptKind::SetCategory => (
                "设置分类",
                format!("将 {count} 个工具移动到该分类，留空表示「未分类」"),
                "分类名称，如：开发工具",
                "应用",
                String::new(),
            ),
            PromptKind::AddTags => (
                "添加标签",
                format!("多个标签用逗号分隔，将追加到 {count} 个工具"),
                "如：常用, 开源",
                "添加",
                String::new(),
            ),
            PromptKind::RemoveTags => (
                "移除标签",
                format!("多个标签用逗号分隔，将从 {count} 个工具移除"),
                "如：临时, 待整理",
                "移除",
                String::new(),
            ),
            PromptKind::NewCollection => (
                "保存为集合",
                format!("把当前选中的 {count} 个工具存成集合，之后可整组启动"),
                "集合名称，如：日常办公",
                "保存",
                String::new(),
            ),
        };
        let value = cx.new(|cx| TextInput::new(placeholder.to_string(), None, cx));
        if !prefill.is_empty() {
            value.update(cx, |input, cx| input.set_content(prefill, cx));
        }
        let handle = value.read(cx).handle();
        self.prompt = Some(PromptState {
            kind,
            title: title.to_string(),
            hint,
            confirm: confirm.to_string(),
            value,
            error: None,
        });
        window.focus(&handle, cx);
        cx.notify();
    }

    pub(crate) fn close_prompt(&mut self, cx: &mut Context<Self>) {
        self.prompt = None;
        cx.notify();
    }

    fn prompt_error(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        if let Some(prompt) = &mut self.prompt {
            prompt.error = Some(message.into());
        }
        cx.notify();
    }

    pub(crate) fn submit_prompt(&mut self, cx: &mut Context<Self>) {
        let Some(prompt) = self.prompt.as_ref() else {
            return;
        };
        let kind = prompt.kind.clone();
        let raw = prompt.value.read(cx).content().trim().to_string();
        let ids = self.target_ids();

        match kind {
            PromptKind::RenameCategory { from } => {
                if raw.is_empty() {
                    self.prompt_error("分类名称不能为空", cx);
                    return;
                }
                if raw == from {
                    self.prompt = None;
                    cx.notify();
                    return;
                }
                match self.repo.rename_category(&from, &raw) {
                    Ok(count) => {
                        self.prompt = None;
                        self.category = Some(raw.clone());
                        self.toast(
                            ToastKind::Success,
                            format!("已把 {count} 个工具改为「{raw}」"),
                            cx,
                        );
                        self.refresh(cx);
                    }
                    Err(err) => self.prompt_error(err, cx),
                }
            }
            PromptKind::SetCategory => {
                let category = if raw.is_empty() {
                    "未分类".to_string()
                } else {
                    raw
                };
                match self.repo.set_category_many(&ids, &category) {
                    Ok(count) => {
                        self.prompt = None;
                        self.toast(
                            ToastKind::Success,
                            format!("已把 {count} 个工具归入「{category}」"),
                            cx,
                        );
                        self.refresh(cx);
                    }
                    Err(err) => self.prompt_error(err, cx),
                }
            }
            PromptKind::AddTags => {
                let tags = parse_tags(&raw);
                if tags.is_empty() {
                    self.prompt_error("请至少填写一个标签", cx);
                    return;
                }
                match self.repo.add_tags_many(&ids, &tags) {
                    Ok(count) => {
                        self.prompt = None;
                        self.toast(
                            ToastKind::Success,
                            format!("已为 {count} 个工具添加 {} 个标签", tags.len()),
                            cx,
                        );
                        self.refresh(cx);
                    }
                    Err(err) => self.prompt_error(err, cx),
                }
            }
            PromptKind::RemoveTags => {
                let tags = parse_tags(&raw);
                if tags.is_empty() {
                    self.prompt_error("请至少填写一个标签", cx);
                    return;
                }
                match self.repo.remove_tags_many(&ids, &tags) {
                    Ok(count) => {
                        self.prompt = None;
                        if let Some(filter) = &self.tag_filter {
                            if tags.iter().any(|tag| tag == filter) {
                                self.tag_filter = None;
                            }
                        }
                        self.toast(
                            ToastKind::Success,
                            format!("已从 {count} 个工具移除标签"),
                            cx,
                        );
                        self.refresh(cx);
                    }
                    Err(err) => self.prompt_error(err, cx),
                }
            }
            PromptKind::NewCollection => {
                if raw.is_empty() {
                    self.prompt_error("集合名称不能为空", cx);
                    return;
                }
                if ids.is_empty() {
                    self.prompt_error("请先选中要加入集合的工具", cx);
                    return;
                }
                let collection = settings::ToolCollection {
                    id: format!("col-{}", crate::store::now_ms()),
                    name: raw.clone(),
                    tool_ids: ids.clone(),
                };
                let result = settings::update(&**cx, move |settings| {
                    settings.collections.push(collection);
                });
                match result {
                    Ok(_) => {
                        self.prompt = None;
                        self.toast(
                            ToastKind::Success,
                            format!("已把 {} 个工具存成集合「{raw}」", ids.len()),
                            cx,
                        );
                        cx.notify();
                    }
                    Err(err) => self.prompt_error(err, cx),
                }
            }
        }
    }

    // ---------- 分类管理 ----------

    pub(crate) fn toggle_category_panel(&mut self, cx: &mut Context<Self>) {
        self.category_panel = !self.category_panel;
        cx.notify();
    }

    pub(crate) fn delete_category(&mut self, name: &str, cx: &mut Context<Self>) {
        match self.repo.delete_category(name) {
            Ok(count) => {
                if self.category.as_deref() == Some(name) {
                    self.category = None;
                }
                self.toast(
                    ToastKind::Success,
                    format!("已删除分类「{name}」，{count} 个工具移到未分类"),
                    cx,
                );
                self.refresh(cx);
            }
            Err(err) => self.toast(ToastKind::Error, err, cx),
        }
    }

    // ---------- 自定义集合 ----------

    pub(crate) fn collections(&self, cx: &Context<Self>) -> Vec<settings::ToolCollection> {
        settings::snapshot(&**cx).collections
    }

    /// 按集合筛选（再次点击同一个集合则取消）
    pub(crate) fn apply_collection(&mut self, id: &str, cx: &mut Context<Self>) {
        self.collection = if self.collection.as_deref() == Some(id) {
            None
        } else {
            Some(id.to_string())
        };
        cx.notify();
    }

    pub(crate) fn delete_collection(&mut self, id: &str, cx: &mut Context<Self>) {
        let name = self
            .collections(cx)
            .into_iter()
            .find(|collection| collection.id == id)
            .map(|collection| collection.name)
            .unwrap_or_default();
        match settings::update(&**cx, |settings| {
            settings.collections.retain(|collection| collection.id != id)
        }) {
            Ok(_) => {
                if self.collection.as_deref() == Some(id) {
                    self.collection = None;
                }
                self.toast(ToastKind::Success, format!("已删除集合「{name}」"), cx);
            }
            Err(err) => self.toast(ToastKind::Error, err, cx),
        }
    }

    /// 一键整组启动集合里的工具
    pub(crate) fn launch_collection(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(collection) = self
            .collections(cx)
            .into_iter()
            .find(|collection| collection.id == id)
        else {
            return;
        };
        if collection.tool_ids.is_empty() {
            self.toast(ToastKind::Info, "这个集合里还没有工具", cx);
            return;
        }
        match self.repo.launch_many(&collection.tool_ids) {
            Ok((launched, errors)) => {
                if !launched.is_empty() {
                    self.toast(
                        ToastKind::Success,
                        format!("已启动集合「{}」中的 {} 个工具", collection.name, launched.len()),
                        cx,
                    );
                    for name in &launched {
                        if let Some(tool) = self.tools.iter().find(|tool| &tool.name == name) {
                            crate::settings::record_launch(&**cx, &tool.id, name, None);
                        }
                    }
                }
                if !errors.is_empty() {
                    let text = format!("{} 个启动失败：{}", errors.len(), errors.join("；"));
                    self.toast(ToastKind::Error, text, cx);
                }
                self.refresh(cx);
            }
            Err(err) => self.toast(ToastKind::Error, err, cx),
        }
    }

    // ---------- 启动模板编辑 ----------

    pub(crate) fn add_profile(&mut self, cx: &mut Context<Self>) {
        let row = new_profile_row(cx, String::new(), String::new(), String::new());
        if let Some(form) = &mut self.form {
            form.profiles.push(row);
        }
        cx.notify();
    }

    pub(crate) fn remove_profile(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(form) = &mut self.form {
            if index < form.profiles.len() {
                form.profiles.remove(index);
            }
        }
        cx.notify();
    }

    // ---------- 键盘导航 ----------

    /// 在当前筛选结果里上下移动选中项
    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let list = self.filtered_tools(cx);
        if list.is_empty() {
            self.selected_id = None;
            cx.notify();
            return;
        }
        let last = list.len() - 1;
        let current = self
            .selected_id
            .as_ref()
            .and_then(|id| list.iter().position(|tool| &tool.id == id));
        let next = match (current, delta < 0) {
            (None, true) => last,
            (None, false) => 0,
            (Some(0), true) => 0,
            (Some(index), true) => index - 1,
            (Some(index), false) => (index + 1).min(last),
        };
        self.selected_id = Some(list[next].id.clone());
        cx.notify();
    }

    /// 全局快捷键：↑↓ 选择、Enter 启动、Ctrl+F 聚焦搜索、Esc 清空
    pub(crate) fn handle_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // 弹窗打开时按键交给弹窗自己处理
        if self.form.is_some() || self.confirm.is_some() || self.prompt.is_some() {
            return;
        }
        let keystroke = &event.keystroke;
        match keystroke.key.as_str() {
            "f" | "F" if keystroke.modifiers.control => {
                let handle = self.search.read(cx).handle();
                window.focus(&handle, cx);
                self.selected_id = None;
                cx.notify();
            }
            "up" if self.page == PageId::Tools => self.move_selection(-1, cx),
            "down" if self.page == PageId::Tools => self.move_selection(1, cx),
            "enter" if self.page == PageId::Tools => {
                let target = self
                    .selected_id
                    .clone()
                    .filter(|id| self.tools.iter().any(|tool| &tool.id == id && tool.exists));
                if let Some(id) = target {
                    self.on_launch(&id, cx);
                }
            }
            "escape" => {
                if self.menu.is_some() {
                    self.menu = None;
                    cx.notify();
                    return;
                }
                if self.category_panel {
                    self.category_panel = false;
                    cx.notify();
                    return;
                }
                if !self.search.read(cx).content().is_empty() {
                    self.search.update(cx, |input, cx| input.clear(cx));
                }
                self.selected_id = None;
                self.selection.clear();
                cx.notify();
            }
            _ => {}
        }
    }

    /// 从自动备份恢复数据
    pub(crate) fn restore_backup(&mut self, path: String, cx: &mut Context<Self>) {
        match self.repo.restore_backup(&path) {
            Ok(count) => {
                self.toast(
                    ToastKind::Success,
                    format!("已从备份恢复 {count} 条记录"),
                    cx,
                );
                self.refresh(cx);
            }
            Err(err) => self.toast(ToastKind::Error, err, cx),
        }
    }

    /// 把文件拖进窗口：拖到卡片上则以该文件为参数启动，否则识别可执行文件并打开表单
    pub(crate) fn handle_drop(
        &mut self,
        paths: &[PathBuf],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(id) = self.hover_card.take() {
            let extra: Vec<String> = paths
                .iter()
                .map(|path| path.to_string_lossy().to_string())
                .collect();
            if !extra.is_empty() && self.tools.iter().any(|tool| tool.id == id) {
                self.launch_tool(
                    &id,
                    LaunchSpec {
                        extra_args: extra,
                        ..Default::default()
                    },
                    cx,
                );
                self.hover_card = None;
                cx.notify();
                return;
            }
        }
        let Some(path) = paths.first().cloned() else {
            return;
        };
        if path.is_dir() {
            self.toast(ToastKind::Info, "暂不支持拖入文件夹，请拖入可执行文件", cx);
            return;
        }
        let ext = path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if !matches!(ext.as_str(), "exe" | "bat" | "cmd" | "com" | "msc") {
            self.toast(ToastKind::Info, "仅支持 exe / bat / cmd 可执行文件", cx);
            return;
        }
        self.open_form_for_path(path, window, cx);
    }

    pub(crate) fn submit_form(&mut self, cx: &mut Context<Self>) {
        let Some((input, editing_id)) = self.collect_form_input(cx) else {
            return;
        };
        if input.name.is_empty() {
            self.set_form_error("请填写工具名称", cx);
            return;
        }
        if input.exe_path.is_empty() {
            self.set_form_error("请选择可执行文件路径", cx);
            return;
        }

        let result = match &editing_id {
            Some(id) => self.repo.update_tool(id, input),
            None => self.repo.add_tool(input),
        };
        match result {
            Ok(tool) => {
                let message = if editing_id.is_some() {
                    format!("已更新「{}」", tool.name)
                } else {
                    format!("已添加「{}」", tool.name)
                };
                self.form = None;
                self.toast(ToastKind::Success, message, cx);
                self.refresh(cx);
            }
            Err(err) => self.set_form_error(err, cx),
        }
    }

    fn collect_form_input(&self, cx: &Context<Self>) -> Option<(ToolInput, Option<String>)> {
        let form = self.form.as_ref()?;
        let input = ToolInput {
            name: form.name.read(cx).content().trim().to_string(),
            alias: form.alias.read(cx).content().trim().to_string(),
            exe_path: form.exe_path.read(cx).content().trim().to_string(),
            args: form.args.read(cx).content().trim().to_string(),
            working_dir: form.working_dir.read(cx).content().trim().to_string(),
            profiles: form
                .profiles
                .iter()
                .map(|profile| LaunchProfile {
                    name: profile.name.read(cx).content().trim().to_string(),
                    args: profile.args.read(cx).content().trim().to_string(),
                    working_dir: profile.working_dir.read(cx).content().trim().to_string(),
                })
                .collect(),
            icon: form.icon.clone(),
            category: form.category.read(cx).content().trim().to_string(),
            version: form.version.read(cx).content().trim().to_string(),
            description: form.description.read(cx).content().trim().to_string(),
            tags: form
                .tags
                .read(cx)
                .content()
                .split([',', '，'])
                .map(|tag| tag.trim().to_string())
                .filter(|tag| !tag.is_empty())
                .collect(),
            favorite: form.favorite,
            run_as_admin: form.run_as_admin,
        };
        Some((input, form.editing_id.clone()))
    }

    fn set_form_error(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        if let Some(form) = &mut self.form {
            form.error = Some(message.into());
        }
        cx.notify();
    }

    // ---------- 数据导入导出 ----------

    pub(crate) fn export_data(&mut self, cx: &mut Context<Self>) {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("mzxtoolbox-backup.json")
            .add_filter("JSON", &["json"])
            .save_file()
        else {
            return;
        };
        match self.repo.export_data(&path.to_string_lossy()) {
            Ok(count) => self.toast(ToastKind::Success, format!("已导出 {count} 条记录"), cx),
            Err(err) => self.toast(ToastKind::Error, err, cx),
        }
    }

    /// 导出当前多选的工具为 JSON
    pub(crate) fn export_selection(&mut self, cx: &mut Context<Self>) {
        let ids = self.target_ids();
        if ids.is_empty() {
            self.toast(ToastKind::Info, "请先选中要导出的工具", cx);
            return;
        }
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("mzxtoolbox-selection.json")
            .add_filter("JSON", &["json"])
            .save_file()
        else {
            return;
        };
        match self.repo.export_selected(&ids, &path.to_string_lossy()) {
            Ok(count) => self.toast(ToastKind::Success, format!("已导出 {count} 条记录"), cx),
            Err(err) => self.toast(ToastKind::Error, err, cx),
        }
    }

    /// 导出全部工具为 CSV
    pub(crate) fn export_csv(&mut self, cx: &mut Context<Self>) {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("mzxtoolbox.csv")
            .add_filter("CSV", &["csv"])
            .save_file()
        else {
            return;
        };
        match self.repo.export_csv(&path.to_string_lossy()) {
            Ok(count) => self.toast(ToastKind::Success, format!("已导出 {count} 条记录到 CSV"), cx),
            Err(err) => self.toast(ToastKind::Error, err, cx),
        }
    }

    pub(crate) fn import_data(&mut self, cx: &mut Context<Self>) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .pick_file()
        else {
            return;
        };
        match self.repo.import_data(&path.to_string_lossy()) {
            Ok(added) => {
                self.toast(
                    ToastKind::Success,
                    format!("导入完成，新增 {added} 条记录"),
                    cx,
                );
                self.refresh(cx);
            }
            Err(err) => self.toast(ToastKind::Error, err, cx),
        }
    }

    /// 覆盖导入：清空现有数据后写入导入内容（导入前自动快照）
    pub(crate) fn import_data_replace(&mut self, cx: &mut Context<Self>) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .pick_file()
        else {
            return;
        };
        self.confirm = Some(ConfirmState {
            kind: ConfirmKind::ReplaceImport {
                path: path.to_string_lossy().to_string(),
            },
            ids: Vec::new(),
            label: "覆盖导入".to_string(),
        });
        cx.notify();
    }

    // ---------- 查询 ----------

    pub(crate) fn filtered_tools(&self, cx: &Context<Self>) -> Vec<PortableTool> {
        let query = self.search.read(&**cx).content().trim().to_lowercase();
        // 集合里的工具 id，未选集合时为 None
        let collection_ids: Option<Vec<String>> = self
            .collection
            .as_deref()
            .and_then(|id| self.collections(cx).into_iter().find(|c| c.id == id))
            .map(|collection| collection.tool_ids);

        let mut list: Vec<PortableTool> = self
            .tools
            .iter()
            .filter(|tool| {
                if let Some(category) = &self.category {
                    if &tool.category != category {
                        return false;
                    }
                }
                if self.only_favorite && !tool.favorite {
                    return false;
                }
                if self.only_missing && tool.exists {
                    return false;
                }
                if let Some(tag) = &self.tag_filter {
                    if !tool.tags.iter().any(|item| item == tag) {
                        return false;
                    }
                }
                if let Some(ids) = &collection_ids {
                    if !ids.iter().any(|id| id == &tool.id) {
                        return false;
                    }
                }
                if query.is_empty() {
                    return true;
                }
                tool.name.to_lowercase().contains(&query)
                    || tool.alias.to_lowercase().contains(&query)
                    || tool.exe_path.to_lowercase().contains(&query)
                    || tool.description.to_lowercase().contains(&query)
                    || tool
                        .tags
                        .iter()
                        .any(|tag| tag.to_lowercase().contains(&query))
            })
            .cloned()
            .collect();

        match self.sort {
            SortKey::Name => list.sort_by(|a, b| a.name.cmp(&b.name)),
            SortKey::Launches => list.sort_by(|a, b| b.launch_count.cmp(&a.launch_count)),
            SortKey::Recent => list.sort_by(|a, b| b.last_launched_at.cmp(&a.last_launched_at)),
            SortKey::Size => list.sort_by(|a, b| {
                b.size_mb
                    .partial_cmp(&a.size_mb)
                    .unwrap_or(std::cmp::Ordering::Equal)
            }),
            SortKey::Created => list.sort_by(|a, b| b.created_at.cmp(&a.created_at)),
        }
        list
    }

    /// 全部标签及使用次数，用于标签筛选条
    pub(crate) fn tags(&self) -> Vec<(String, usize)> {
        let mut map: HashMap<String, usize> = HashMap::new();
        for tool in &self.tools {
            for tag in &tool.tags {
                *map.entry(tag.clone()).or_insert(0) += 1;
            }
        }
        let mut list: Vec<(String, usize)> = map.into_iter().collect();
        list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        list
    }

    pub(crate) fn categories(&self) -> Vec<(String, usize)> {
        let mut map: HashMap<String, usize> = HashMap::new();
        for tool in &self.tools {
            *map.entry(tool.category.clone()).or_insert(0) += 1;
        }
        let mut list: Vec<(String, usize)> = map.into_iter().collect();
        list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        list
    }

    /// 重复工具分组（按可执行文件路径，忽略大小写）
    pub(crate) fn duplicate_groups(&self) -> Vec<Vec<PortableTool>> {
        crate::service::duplicate_groups(&self.tools)
    }

    /// 是否属于某个重复组（用于卡片「重复」标记）
    pub(crate) fn is_duplicate(&self, id: &str) -> bool {
        self.duplicate_groups()
            .iter()
            .flatten()
            .any(|tool| tool.id == id)
    }

    /// 启动历史（新的在前）
    pub(crate) fn launch_history(&self, cx: &Context<Self>) -> Vec<settings::LaunchRecord> {
        settings::snapshot(&**cx).launch_history
    }

    // ---------- 界面骨架 ----------

    fn render_sidebar(&self, cx: &mut Context<Self>) -> Div {
        let nav = [
            (PageId::Dashboard, "📊", "仪表盘"),
            (PageId::Tools, "📦", "工具库"),
            (PageId::Stats, "📈", "数据统计"),
            (PageId::Diagnostics, "🩺", "诊断"),
            (PageId::Settings, "⚙️", "设置"),
        ];
        let missing = self.stats.as_ref().map(|s| s.missing_count).unwrap_or(0);

        let mut nav_column = div().flex().flex_col().gap(theme::dpx(4.));
        for (page, glyph, label) in nav {
            let active = self.page == page;
            let item = div()
                .id(eid("nav", label))
                .flex()
                .items_center()
                .gap(theme::dpx(11.))
                .px(theme::dpx(12.))
                .py(theme::dpx(10.))
                .rounded(theme::dpx(10.))
                .text_size(theme::dpx(13.5))
                .text_color(if active {
                    theme::accent_text()
                } else {
                    theme::text2()
                })
                .when(active, |element| element.bg(theme::accent_alpha(0x29)))
                .when(!active, |element| {
                    element.hover(|style| style.bg(theme::overlay(0x0f)).text_color(theme::text()))
                })
                .cursor_pointer()
                .child(
                    div()
                        .flex_none()
                        .w(theme::dpx(20.))
                        .text_size(theme::dpx(15.))
                        .child(glyph.to_string()),
                )
                .child(label.to_string())
                .children((page == PageId::Tools && missing > 0).then(|| {
                    div().flex_1().flex().justify_end().child(
                        div()
                            .px(theme::dpx(8.))
                            .py(theme::dpx(1.))
                            .rounded(theme::dpx(999.))
                            .bg(rgba(0xf8717129))
                            .text_color(theme::danger())
                            .text_size(theme::dpx(11.))
                            .child(missing.to_string()),
                    )
                }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.page = page;
                    cx.notify();
                }));
            nav_column = nav_column.child(item);
        }

        let brand = div()
            .flex()
            .items_center()
            .gap(theme::dpx(12.))
            .px(theme::dpx(8.))
            .pt(theme::dpx(6.))
            .pb(theme::dpx(22.))
            .child(
                div()
                    .flex_none()
                    .w(theme::dpx(42.))
                    .h(theme::dpx(42.))
                    .rounded(theme::dpx(12.))
                    .bg(theme::brand_gradient())
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(theme::dpx(20.))
                    .child("🧰"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(theme::dpx(15.))
                            .font_weight(gpui::FontWeight::BOLD)
                            .child("便携工具箱"),
                    )
                    .child(
                        div()
                            .text_size(theme::dpx(11.))
                            .text_color(theme::text3())
                            .child("MZXTOOLBOX"),
                    ),
            );

        let footer = div()
            .flex()
            .items_center()
            .gap(theme::dpx(8.))
            .pt(theme::dpx(14.))
            .pb(theme::dpx(4.))
            .border_t_1()
            .border_color(theme::border())
            .child(
                div()
                    .flex_none()
                    .w(theme::dpx(7.))
                    .h(theme::dpx(7.))
                    .rounded(theme::dpx(999.))
                    .bg(theme::success()),
            )
            .child(
                div()
                    .text_size(theme::dpx(11.5))
                    .text_color(theme::text3())
                    .child(format!("已收录 {} 个工具 · 数据本地存储", self.tools.len())),
            );

        div()
            .flex_none()
            .w(theme::dpx(236.))
            .h_full()
            .flex()
            .flex_col()
            .bg(theme::sidebar_bg())
            .border_r_1()
            .border_color(theme::border())
            .p(theme::dpx(14.))
            .child(brand)
            .child(nav_column)
            .child(div().flex_1())
            .child(footer)
    }

    fn render_header(&self, cx: &mut Context<Self>) -> Div {
        let (title, subtitle) = self.page.meta();
        div()
            .flex()
            .items_start()
            .justify_between()
            .gap(theme::dpx(20.))
            .px(theme::dpx(32.))
            .pt(theme::dpx(22.))
            .pb(theme::dpx(4.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(theme::dpx(3.))
                    .child(
                        div()
                            .text_size(theme::dpx(22.))
                            .font_weight(gpui::FontWeight::BOLD)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(theme::dpx(13.))
                            .text_color(theme::text3())
                            .child(subtitle),
                    ),
            )
            .child(
                ui::btn_primary(eid("header", "add"), "＋ 添加工具")
                    .on_click(cx.listener(|this, _, window, cx| this.open_form(None, window, cx))),
            )
    }

    fn render_content(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.page {
            PageId::Dashboard => self.render_dashboard(cx),
            PageId::Tools => self.render_tools_page(cx),
            PageId::Stats => self.render_stats_page(cx),
            PageId::Diagnostics => self.render_diagnostics_page(cx),
            PageId::Settings => self.render_settings_page(cx),
        };
        div()
            .id("page-content")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(theme::dpx(0.))
            .overflow_y_scroll()
            .px(theme::dpx(32.))
            .pt(theme::dpx(18.))
            .pb(theme::dpx(40.))
            .child(body)
    }

    fn render_toasts(&self, cx: &mut Context<Self>) -> Div {
        div()
            .absolute()
            .top(theme::dpx(20.))
            .right(theme::dpx(20.))
            .flex()
            .flex_col()
            .gap(theme::dpx(10.))
            .w(theme::dpx(340.))
            .children(self.toasts.iter().map(|toast| {
                let id = toast.id;
                let id_text = id.to_string();
                let (glyph, color) = match toast.kind {
                    ToastKind::Success => ("⚡", theme::success()),
                    ToastKind::Error => ("⚠", theme::danger()),
                    ToastKind::Info => ("ℹ", theme::accent()),
                };
                div()
                    .flex()
                    .items_center()
                    .gap(theme::dpx(10.))
                    .px(theme::dpx(16.))
                    .py(theme::dpx(12.))
                    .rounded(theme::dpx(10.))
                    .bg(theme::modal_bg())
                    .border_1()
                    .border_color(theme::border_strong())
                    .child(
                        div()
                            .flex_none()
                            .w(theme::dpx(3.))
                            .h(theme::dpx(18.))
                            .rounded(theme::dpx(2.))
                            .bg(color),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_size(theme::dpx(14.))
                            .text_color(color)
                            .child(glyph.to_string()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(theme::dpx(0.))
                            .text_size(theme::dpx(13.))
                            .child(toast.text.clone()),
                    )
                    .child(
                        ui::icon_btn(eid("toast-close", &id_text), "✕").on_click(cx.listener(
                            move |this, _, _, cx| {
                                this.toasts.retain(|toast| toast.id != id);
                                cx.notify();
                            },
                        )),
                    )
            }))
    }
}

impl Render for ToolboxApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let form_modal = self.form.as_ref().map(|_| self.render_form_modal(cx));
        let confirm_modal = self.confirm.as_ref().map(|_| self.render_confirm_modal(cx));
        let tool_menu = self
            .menu
            .as_ref()
            .map(|_| self.render_tool_menu(window, cx));
        let category_panel = self
            .category_panel
            .then(|| self.render_category_panel(window, cx));
        let prompt_modal = self.prompt.as_ref().map(|_| self.render_prompt_modal(cx));

        div()
            .id("app-root")
            .relative()
            .flex()
            .flex_row()
            .size_full()
            .bg(theme::bg())
            .font_family(theme::FONT_FAMILY)
            .text_color(theme::text())
            .text_size(theme::dpx(14.))
            .track_focus(&self.focus_handle)
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                this.handle_drop(paths.paths(), window, cx)
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                this.handle_key(event, window, cx)
            }))
            .child(self.render_sidebar(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(theme::dpx(0.))
                    .child(self.render_header(cx))
                    .child(self.render_content(cx)),
            )
            .children(form_modal)
            .children(confirm_modal)
            .children(category_panel)
            .children(prompt_modal)
            .children(tool_menu)
            .child(self.render_toasts(cx))
    }
}
