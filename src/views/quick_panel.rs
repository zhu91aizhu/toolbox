//! Alt + Space 唤出的快速启动面板：搜索、键盘选择、回车启动。

use std::sync::{Arc, Mutex};

use gpui::prelude::*;
use gpui::{
    AnyWindowHandle, Context, Div, Entity, FocusHandle, IntoElement, KeyDownEvent, ParentElement,
    Render, Stateful, Styled, Window, div, rgba,
};
use pinyin::ToPinyin;

use crate::model::PortableTool;
use crate::service::LaunchSpec;
use crate::shell::{self, ShellEvent};
use crate::store::AppState;
use crate::text_input::TextInput;
use crate::theme;
use crate::ui::{self, eid};

/// 列表同时显示的最大行数
const VISIBLE_ROWS: usize = 7;

/// 一条可搜索的工具记录（预先算好拼音，避免每次输入都重算）
struct Entry {
    tool: PortableTool,
    /// 启动模板下标（None 表示使用工具默认参数）
    profile: Option<usize>,
    profile_name: String,
    haystack: String,
}

impl Entry {
    fn new(tool: PortableTool, profile: Option<usize>) -> Self {
        let full: String = tool
            .name
            .as_str()
            .to_pinyin()
            .flatten()
            .map(|py| py.plain())
            .collect();
        let initials: String = tool
            .name
            .as_str()
            .to_pinyin()
            .flatten()
            .map(|py| py.first_letter())
            .collect();
        let profile_name = profile
            .and_then(|index| tool.profiles.get(index))
            .map(|profile| profile.name.clone())
            .unwrap_or_default();
        let mut haystack = format!(
            "{} {} {} {} {} {} {} {}",
            tool.name,
            tool.alias,
            full,
            initials,
            tool.category,
            tool.description,
            tool.exe_path,
            profile_name
        );
        for tag in &tool.tags {
            haystack.push(' ');
            haystack.push_str(tag);
        }
        Self {
            tool,
            profile,
            profile_name,
            haystack: haystack.to_lowercase(),
        }
    }
}

/// 面板里的系统动作，和工具一起参与搜索
struct Action {
    id: &'static str,
    glyph: &'static str,
    label: &'static str,
    hint: &'static str,
    haystack: &'static str,
    event: ShellEvent,
}

static ACTIONS: [Action; 4] = [
    Action {
        id: "settings",
        glyph: "⚙",
        label: "打开设置",
        hint: "系统集成与数据管理",
        haystack: "打开设置 设置 shezhi setting settings 首选项",
        event: ShellEvent::OpenSettings,
    },
    Action {
        id: "export",
        glyph: "⬇",
        label: "导出数据",
        hint: "备份全部工具为 JSON",
        haystack: "导出 数据 备份 daochu export backup json",
        event: ShellEvent::ExportData,
    },
    Action {
        id: "data-dir",
        glyph: "📂",
        label: "打开数据目录",
        hint: "在资源管理器中查看 data/",
        haystack: "打开 数据 目录 shuju directory folder open",
        event: ShellEvent::OpenDataDir,
    },
    Action {
        id: "quit",
        glyph: "⏻",
        label: "退出应用",
        hint: "关闭 mzxtoolbox",
        haystack: "退出 应用 关闭 tuichu quit exit",
        event: ShellEvent::Quit,
    },
];

/// 列表一行：工具或系统动作
enum Row {
    Tool(Entry),
    Action(&'static Action),
}

impl Row {
    fn haystack(&self) -> &str {
        match self {
            Row::Tool(entry) => &entry.haystack,
            Row::Action(action) => action.haystack,
        }
    }
}

pub struct QuickPanel {
    repo: Arc<AppState>,
    rows: Vec<Row>,
    tool_count: usize,
    search: Entity<TextInput>,
    selected: usize,
    error: Option<String>,
    focus_handle: FocusHandle,
    was_active: bool,
}

impl QuickPanel {
    pub(crate) fn new(
        repo: Arc<AppState>,
        slot: Arc<Mutex<Option<AnyWindowHandle>>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut tools = repo
            .tools
            .lock()
            .map(|tools| tools.clone())
            .unwrap_or_default();
        // 收藏 > 启动次数 > 名称，符合“最近常用优先”的直觉
        tools.sort_by(|a, b| {
            b.favorite
                .cmp(&a.favorite)
                .then(b.launch_count.cmp(&a.launch_count))
                .then(a.name.cmp(&b.name))
        });
        let tool_count = tools.len();
        let mut rows: Vec<Row> = Vec::new();
        for tool in tools {
            rows.push(Row::Tool(Entry::new(tool.clone(), None)));
            // 每套启动模板单独成行，方便直接搜到模板名
            for index in 0..tool.profiles.len() {
                rows.push(Row::Tool(Entry::new(tool.clone(), Some(index))));
            }
        }
        rows.extend(ACTIONS.iter().map(Row::Action));

        let search =
            cx.new(|cx| TextInput::new("搜索工具名称、拼音或标签…", Some("🔍".into()), cx));
        cx.observe(&search, |this, _, cx| {
            this.selected = 0;
            this.error = None;
            cx.notify();
        })
        .detach();

        if let Ok(mut guard) = slot.lock() {
            *guard = Some(window.window_handle());
        }

        let focus_handle = cx.focus_handle();
        let search_handle = search.read(cx).handle();
        window.focus(&search_handle, cx);

        let panel = Self {
            repo,
            rows,
            tool_count,
            search,
            selected: 0,
            error: None,
            focus_handle,
            was_active: window.is_window_active(),
        };
        // 失焦即收起，模拟 Spotlight / PowerToys Run 的使用手感
        cx.observe_window_activation(window, |this, window, _| {
            if window.is_window_active() {
                this.was_active = true;
            } else if this.was_active {
                window.remove_window();
            }
        })
        .detach();
        panel
    }

    fn filtered(&self, cx: &Context<Self>) -> Vec<&Row> {
        let query = self.search.read(cx).content().trim().to_lowercase();
        if query.is_empty() {
            return self.rows.iter().collect();
        }
        self.rows
            .iter()
            .filter(|row| row.haystack().contains(&query))
            .collect()
    }

    fn launch_tool(
        &mut self,
        id: &str,
        profile: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((name, exists)) = self.rows.iter().find_map(|row| match row {
            Row::Tool(entry) if entry.tool.id == id && entry.profile == profile => {
                Some((entry.tool.name.clone(), entry.tool.exists))
            }
            _ => None,
        }) else {
            return;
        };
        if !exists {
            self.error = Some(format!("「{name}」的可执行文件不存在"));
            cx.notify();
            return;
        }
        match self.repo.launch_tool(
            id,
            LaunchSpec {
                profile,
                ..Default::default()
            },
        ) {
            Ok(_) => window.remove_window(),
            Err(err) => {
                self.error = Some(err);
                cx.notify();
            }
        }
    }

    fn launch_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = self.filtered(cx).get(self.selected).map(|row| match row {
            Row::Tool(entry) => (Some((entry.tool.id.clone(), entry.profile)), None),
            Row::Action(action) => (None, Some(action.event)),
        });
        match target {
            Some((_, Some(event))) => {
                shell::send(&**cx, event);
                window.remove_window();
            }
            Some((Some((id, profile)), None)) => self.launch_tool(&id, profile, window, cx),
            _ => {}
        }
    }

    fn handle_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "up" => {
                if self.selected > 0 {
                    self.selected -= 1;
                    cx.notify();
                }
            }
            "down" => {
                let total = self.filtered(cx).len();
                if self.selected + 1 < total {
                    self.selected += 1;
                    cx.notify();
                }
            }
            "enter" => self.launch_selected(window, cx),
            "escape" => window.remove_window(),
            _ => {}
        }
    }

    fn render_tool_row(
        index: usize,
        entry: &Entry,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let tool = entry.tool.clone();
        let id = tool.id.clone();
        let profile = entry.profile;
        let title = if entry.profile_name.is_empty() {
            tool.name.clone()
        } else {
            format!("{} · {}", tool.name, entry.profile_name)
        };
        let inactive_color = theme::text3();
        div()
            .id(eid("quick-row", &id))
            .flex()
            .items_center()
            .gap(theme::dpx(10.))
            .px(theme::dpx(10.))
            .py(theme::dpx(7.))
            .rounded(theme::dpx(8.))
            .when(selected, |element| element.bg(theme::accent_alpha(0x29)))
            .when(!selected, |element| {
                element.hover(|style| style.bg(theme::overlay(0x0d)))
            })
            .cursor_pointer()
            .child(ui::tool_icon(&tool, 26.0, 13.0, 7.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(theme::dpx(0.))
                    .child(
                        div()
                            .text_size(theme::dpx(13.))
                            .text_color(if selected {
                                theme::accent_text()
                            } else {
                                theme::text()
                            })
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(title.clone()),
                    )
                    .child(
                        div()
                            .font_family(theme::MONO_FAMILY)
                            .text_size(theme::dpx(10.5))
                            .text_color(inactive_color)
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(tool.exe_path.clone()),
                    ),
            )
            .child(ui::badge(
                tool.category.clone(),
                theme::text2(),
                theme::overlay(0x12),
            ))
            .child(
                div()
                    .flex_none()
                    .text_size(theme::dpx(11.))
                    .text_color(inactive_color)
                    .child(format!("{} 次", tool.launch_count)),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.selected = index;
                this.launch_tool(&id, profile, window, cx);
            }))
    }

    fn render_action_row(
        index: usize,
        action: &'static Action,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let event = action.event;
        div()
            .id(eid("quick-action", action.id))
            .flex()
            .items_center()
            .gap(theme::dpx(10.))
            .px(theme::dpx(10.))
            .py(theme::dpx(7.))
            .rounded(theme::dpx(8.))
            .when(selected, |element| element.bg(rgba(0x8b5cf629)))
            .when(!selected, |element| {
                element.hover(|style| style.bg(theme::overlay(0x0d)))
            })
            .cursor_pointer()
            .child(
                div()
                    .flex_none()
                    .w(theme::dpx(26.))
                    .h(theme::dpx(26.))
                    .rounded(theme::dpx(7.))
                    .bg(theme::overlay(0x12))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(theme::dpx(13.))
                    .child(action.glyph.to_string()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(theme::dpx(0.))
                    .child(
                        div()
                            .text_size(theme::dpx(13.))
                            .text_color(if selected {
                                theme::accent_text()
                            } else {
                                theme::text()
                            })
                            .child(action.label.to_string()),
                    )
                    .child(
                        div()
                            .text_size(theme::dpx(10.5))
                            .text_color(theme::text3())
                            .child(action.hint.to_string()),
                    ),
            )
            .child(ui::badge("动作", theme::text2(), theme::overlay(0x12)))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.selected = index;
                shell::send(&**cx, event);
                window.remove_window();
            }))
    }

    fn render_row(
        index: usize,
        row: &Row,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        match row {
            Row::Tool(entry) => Self::render_tool_row(index, entry, selected, cx),
            Row::Action(action) => Self::render_action_row(index, action, selected, cx),
        }
    }
}

impl Render for QuickPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let matches = self.filtered(cx);
        let total = matches.len();
        let selected = self.selected.min(total.saturating_sub(1));
        let start = if total > VISIBLE_ROWS {
            (selected + 1)
                .saturating_sub(VISIBLE_ROWS)
                .min(total - VISIBLE_ROWS)
        } else {
            0
        };

        let list = div()
            .flex()
            .flex_col()
            .gap(theme::dpx(1.))
            .flex_1()
            .min_h(theme::dpx(0.))
            .children(
                matches
                    .iter()
                    .enumerate()
                    .skip(start)
                    .take(VISIBLE_ROWS)
                    .map(|(index, row)| Self::render_row(index, row, index == selected, cx)),
            )
            .when(total == 0, |element| {
                element.child(ui::empty_state(
                    "🔍",
                    "没有匹配的结果",
                    "换个关键词，或用拼音首字母试试",
                ))
            });

        let hint_color = if self.error.is_some() {
            theme::danger()
        } else {
            theme::text3()
        };
        let status = match &self.error {
            Some(error) => error.clone(),
            None => format!("共 {} 个工具 · 收藏与常用优先", self.tool_count),
        };

        div()
            .id("quick-panel")
            .size_full()
            .flex()
            .flex_col()
            .gap(theme::dpx(8.))
            .p(theme::dpx(12.))
            .rounded(theme::dpx(14.))
            .bg(theme::modal_bg())
            .font_family(theme::FONT_FAMILY)
            .text_color(theme::text())
            .text_size(theme::dpx(13.))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                this.handle_key(event, window, cx)
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(theme::dpx(10.))
                    .child(div().flex_1().child(self.search.clone()))
                    .child(
                        div()
                            .flex_none()
                            .text_size(theme::dpx(11.))
                            .text_color(theme::text3())
                            .child(format!("{total} / {}", self.rows.len())),
                    ),
            )
            .child(list)
            .child(div().h(theme::dpx(1.)).bg(theme::border()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(theme::dpx(11.))
                            .text_color(hint_color)
                            .child(status),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(theme::dpx(12.))
                            .text_size(theme::dpx(11.))
                            .text_color(theme::text3())
                            .child("↑↓ 选择")
                            .child("Enter 执行")
                            .child("Esc 关闭"),
                    ),
            )
    }
}
