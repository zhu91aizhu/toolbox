use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    AppContext, Context, Div, Entity, ExternalPaths, FocusHandle, IntoElement, KeyDownEvent,
    ParentElement, Render, Styled, TaskExt, Window, div, px, rgb, rgba,
};

use crate::model::{PortableTool, Stats, ToolInput};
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
    Settings,
}

impl PageId {
    fn meta(self) -> (&'static str, &'static str) {
        match self {
            PageId::Dashboard => ("仪表盘", "便携软件库总览与最近动态"),
            PageId::Tools => ("工具库", "登记、检索并启动你的便携软件"),
            PageId::Stats => ("数据统计", "使用行为与数据构成分析"),
            PageId::Settings => ("设置", "数据备份、导入与应用信息"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    Created,
    Name,
    Launches,
    Recent,
}

impl SortKey {
    pub(crate) fn label(self) -> &'static str {
        match self {
            SortKey::Created => "最近添加",
            SortKey::Name => "名称",
            SortKey::Launches => "启动次数",
            SortKey::Recent => "最近使用",
        }
    }

    pub(crate) fn all() -> [SortKey; 4] {
        [
            SortKey::Created,
            SortKey::Name,
            SortKey::Launches,
            SortKey::Recent,
        ]
    }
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
    pub exe_path: Entity<TextInput>,
    pub args: Entity<TextInput>,
    pub working_dir: Entity<TextInput>,
    pub category: Entity<TextInput>,
    pub version: Entity<TextInput>,
    pub tags: Entity<TextInput>,
    pub description: Entity<TextInput>,
    pub icon: String,
    pub favorite: bool,
    pub run_as_admin: bool,
    pub error: Option<String>,
}

pub struct ConfirmState {
    pub id: String,
    pub name: String,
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
        form.name.update(cx, |input, cx| input.set_content(name, cx));
    }
    if version_empty && !version.trim().is_empty() {
        form.version
            .update(cx, |input, cx| input.set_content(version, cx));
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
    /// 键盘导航下当前选中的工具 id
    pub(crate) selected_id: Option<String>,
    /// 窗口级焦点，保证焦点不在输入框时也能收到快捷键
    focus_handle: FocusHandle,
}

impl ToolboxApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        let repo = Arc::new(AppState::load());
        let (tools, stats) = match repo.load_overview() {
            Ok(overview) => (overview.tools, Some(overview.stats)),
            Err(_) => (Vec::new(), None),
        };
        let data_path = repo.data_file_path();
        let search = cx.new(|cx| {
            TextInput::new("搜索名称、路径、描述或标签…", Some("🔍".into()), cx)
        });
        cx.observe(&search, |_, _, cx| cx.notify()).detach();

        Self {
            page: PageId::Dashboard,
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
            selected_id: None,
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
        match self.repo.launch_tool(id) {
            Ok(tool) => {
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
            id: tool.id.clone(),
            name: tool.name.clone(),
        });
        cx.notify();
    }

    pub(crate) fn confirm_delete(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.confirm.take() else {
            return;
        };
        match self.repo.delete_tool(&target.id) {
            Ok(()) => {
                self.toast(ToastKind::Success, format!("已删除「{}」", target.name), cx);
                self.refresh(cx);
            }
            Err(err) => self.toast(ToastKind::Error, err, cx),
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
        let exe_path = cx.new(|cx| TextInput::new(r"D:\Portable\App\app.exe", None, cx));
        let args = cx.new(|cx| TextInput::new("如：--portable（可留空）", None, cx));
        let working_dir = cx.new(|cx| TextInput::new("留空则使用程序所在目录", None, cx));
        let category = cx.new(|cx| TextInput::new("如：压缩工具", None, cx));
        let version = cx.new(|cx| TextInput::new("如：24.08", None, cx));
        let tags = cx.new(|cx| TextInput::new("压缩, 开源, 免费", None, cx));
        let description = cx.new(|cx| TextInput::new("这个工具的用途、特点……", None, cx));

        let (editing_id, icon, favorite, run_as_admin) = match editing {
            Some(tool) => {
                name.update(cx, |input, cx| input.set_content(tool.name.clone(), cx));
                exe_path.update(cx, |input, cx| input.set_content(tool.exe_path.clone(), cx));
                args.update(cx, |input, cx| input.set_content(tool.args.clone(), cx));
                working_dir.update(cx, |input, cx| input.set_content(tool.working_dir.clone(), cx));
                category.update(cx, |input, cx| input.set_content(tool.category.clone(), cx));
                version.update(cx, |input, cx| input.set_content(tool.version.clone(), cx));
                tags.update(cx, |input, cx| {
                    input.set_content(tool.tags.join(", "), cx)
                });
                description.update(cx, |input, cx| {
                    input.set_content(tool.description.clone(), cx)
                });
                (
                    Some(tool.id),
                    tool.icon,
                    tool.favorite,
                    tool.run_as_admin,
                )
            }
            None => (None, "🧰".to_string(), false, false),
        };

        FormState {
            editing_id,
            name,
            exe_path,
            args,
            working_dir,
            category,
            version,
            tags,
            description,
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
        let mut dialog = rfd::FileDialog::new()
            .add_filter("可执行文件", &["exe", "bat", "cmd", "com", "msc"]);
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
        if self.form.is_some() || self.confirm.is_some() {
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
                let target = self.selected_id.clone().filter(|id| {
                    self.tools.iter().any(|tool| &tool.id == id && tool.exists)
                });
                if let Some(id) = target {
                    self.on_launch(&id, cx);
                }
            }
            "escape" => {
                if !self.search.read(cx).content().is_empty() {
                    self.search.update(cx, |input, cx| input.clear(cx));
                }
                self.selected_id = None;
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

    /// 把文件拖进窗口：识别可执行文件并打开预填好的表单
    pub(crate) fn handle_drop(
        &mut self,
        paths: &[PathBuf],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
            exe_path: form.exe_path.read(cx).content().trim().to_string(),
            args: form.args.read(cx).content().trim().to_string(),
            working_dir: form.working_dir.read(cx).content().trim().to_string(),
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

    // ---------- 查询 ----------

    pub(crate) fn filtered_tools(&self, cx: &Context<Self>) -> Vec<PortableTool> {
        let query = self.search.read(&**cx).content().trim().to_lowercase();
        let mut list: Vec<PortableTool> = self
            .tools
            .iter()
            .filter(|tool| {
                if let Some(category) = &self.category {
                    if &tool.category != category {
                        return false;
                    }
                }
                if query.is_empty() {
                    return true;
                }
                tool.name.to_lowercase().contains(&query)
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
            SortKey::Created => list.sort_by(|a, b| b.created_at.cmp(&a.created_at)),
        }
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

    // ---------- 界面骨架 ----------

    fn render_sidebar(&self, cx: &mut Context<Self>) -> Div {
        let nav = [
            (PageId::Dashboard, "📊", "仪表盘"),
            (PageId::Tools, "📦", "工具库"),
            (PageId::Stats, "📈", "数据统计"),
            (PageId::Settings, "⚙️", "设置"),
        ];
        let missing = self.stats.as_ref().map(|s| s.missing_count).unwrap_or(0);

        let mut nav_column = div().flex().flex_col().gap(px(4.));
        for (page, glyph, label) in nav {
            let active = self.page == page;
            let item = div()
                .id(eid("nav", label))
                .flex()
                .items_center()
                .gap(px(11.))
                .px(px(12.))
                .py(px(10.))
                .rounded(px(10.))
                .text_size(px(13.5))
                .text_color(if active {
                    theme::accent_text()
                } else {
                    theme::text2()
                })
                .when(active, |element| element.bg(rgba(0x6366f129)))
                .when(!active, |element| {
                    element.hover(|style| style.bg(rgba(0xffffff0f)).text_color(theme::text()))
                })
                .cursor_pointer()
                .child(
                    div()
                        .flex_none()
                        .w(px(20.))
                        .text_size(px(15.))
                        .child(glyph.to_string()),
                )
                .child(label.to_string())
                .children((page == PageId::Tools && missing > 0).then(|| {
                    div().flex_1().flex().justify_end().child(
                        div()
                            .px(px(8.))
                            .py(px(1.))
                            .rounded(px(999.))
                            .bg(rgba(0xf8717129))
                            .text_color(theme::danger())
                            .text_size(px(11.))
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
            .gap(px(12.))
            .px(px(8.))
            .pt(px(6.))
            .pb(px(22.))
            .child(
                div()
                    .flex_none()
                    .w(px(42.))
                    .h(px(42.))
                    .rounded(px(12.))
                    .bg(theme::brand_gradient())
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(20.))
                    .child("🧰"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(gpui::FontWeight::BOLD)
                            .child("便携工具箱"),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme::text3())
                            .child("MZXTOOLBOX"),
                    ),
            );

        let footer = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .pt(px(14.))
            .pb(px(4.))
            .border_t_1()
            .border_color(theme::border())
            .child(
                div()
                    .flex_none()
                    .w(px(7.))
                    .h(px(7.))
                    .rounded(px(999.))
                    .bg(theme::success()),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(theme::text3())
                    .child(format!("已收录 {} 个工具 · 数据本地存储", self.tools.len())),
            );

        div()
            .flex_none()
            .w(px(236.))
            .h_full()
            .flex()
            .flex_col()
            .bg(theme::sidebar_bg())
            .border_r_1()
            .border_color(theme::border())
            .p(px(14.))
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
            .gap(px(20.))
            .px(px(32.))
            .pt(px(22.))
            .pb(px(4.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(22.))
                            .font_weight(gpui::FontWeight::BOLD)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(theme::text3())
                            .child(subtitle),
                    ),
            )
            .child(
                ui::btn_primary(eid("header", "add"), "＋ 添加工具").on_click(
                    cx.listener(|this, _, window, cx| this.open_form(None, window, cx)),
                ),
            )
    }

    fn render_content(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.page {
            PageId::Dashboard => self.render_dashboard(cx),
            PageId::Tools => self.render_tools_page(cx),
            PageId::Stats => self.render_stats_page(cx),
            PageId::Settings => self.render_settings_page(cx),
        };
        div()
            .id("page-content")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .px(px(32.))
            .pt(px(18.))
            .pb(px(40.))
            .child(body)
    }

    fn render_toasts(&self, cx: &mut Context<Self>) -> Div {
        div()
            .absolute()
            .top(px(20.))
            .right(px(20.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .w(px(340.))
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
                    .gap(px(10.))
                    .px(px(16.))
                    .py(px(12.))
                    .rounded(px(10.))
                    .bg(rgb(0x1b2233))
                    .border_1()
                    .border_color(theme::border_strong())
                    .child(
                        div()
                            .flex_none()
                            .w(px(3.))
                            .h(px(18.))
                            .rounded(px(2.))
                            .bg(color),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(14.))
                            .text_color(color)
                            .child(glyph.to_string()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_size(px(13.))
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
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let form_modal = self.form.as_ref().map(|_| self.render_form_modal(cx));
        let confirm_modal = self.confirm.as_ref().map(|_| self.render_confirm_modal(cx));

        div()
            .id("app-root")
            .relative()
            .flex()
            .flex_row()
            .size_full()
            .bg(theme::bg())
            .font_family(theme::FONT_FAMILY)
            .text_color(theme::text())
            .text_size(px(14.))
            .track_focus(&self.focus_handle)
            .on_drop(cx.listener(
                |this, paths: &ExternalPaths, window, cx| {
                    this.handle_drop(paths.paths(), window, cx)
                },
            ))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                this.handle_key(event, window, cx)
            }))
            .child(self.render_sidebar(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.))
                    .child(self.render_header(cx))
                    .child(self.render_content(cx)),
            )
            .children(form_modal)
            .children(confirm_modal)
            .child(self.render_toasts(cx))
    }
}
