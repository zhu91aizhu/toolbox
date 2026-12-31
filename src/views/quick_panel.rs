//! Alt + Space 唤出的快速启动面板：搜索、键盘选择、回车启动。

use std::sync::{Arc, Mutex};

use gpui::prelude::*;
use gpui::{
    AnyWindowHandle, Context, Div, Entity, FocusHandle, IntoElement, KeyDownEvent, ParentElement,
    Render, Stateful, Styled, Window, div, px, rgba,
};
use pinyin::ToPinyin;

use crate::model::PortableTool;
use crate::store::AppState;
use crate::text_input::TextInput;
use crate::theme;
use crate::ui::{self, eid};

/// 列表同时显示的最大行数
const VISIBLE_ROWS: usize = 7;

/// 一条可搜索的记录（预先算好拼音，避免每次输入都重算）
struct Entry {
    tool: PortableTool,
    haystack: String,
}

impl Entry {
    fn new(tool: PortableTool) -> Self {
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
        let mut haystack = format!(
            "{} {} {} {} {} {}",
            tool.name, full, initials, tool.category, tool.description, tool.exe_path
        );
        for tag in &tool.tags {
            haystack.push(' ');
            haystack.push_str(tag);
        }
        Self {
            tool,
            haystack: haystack.to_lowercase(),
        }
    }
}

pub struct QuickPanel {
    repo: Arc<AppState>,
    entries: Vec<Entry>,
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
        let entries: Vec<Entry> = tools.into_iter().map(Entry::new).collect();

        let search = cx.new(|cx| {
            TextInput::new("搜索工具名称、拼音或标签…", Some("🔍".into()), cx)
        });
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
            entries,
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

    fn filtered(&self, cx: &Context<Self>) -> Vec<&Entry> {
        let query = self.search.read(cx).content().trim().to_lowercase();
        if query.is_empty() {
            return self.entries.iter().collect();
        }
        self.entries
            .iter()
            .filter(|entry| entry.haystack.contains(&query))
            .collect()
    }

    fn launch(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some((name, exists)) = self
            .entries
            .iter()
            .find(|entry| entry.tool.id == id)
            .map(|entry| (entry.tool.name.clone(), entry.tool.exists))
        else {
            return;
        };
        if !exists {
            self.error = Some(format!("「{name}」的可执行文件不存在"));
            cx.notify();
            return;
        }
        match self.repo.launch_tool(id) {
            Ok(_) => window.remove_window(),
            Err(err) => {
                self.error = Some(err);
                cx.notify();
            }
        }
    }

    fn launch_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = self
            .filtered(cx)
            .get(self.selected)
            .map(|entry| entry.tool.id.clone());
        if let Some(id) = target {
            self.launch(&id, window, cx);
        }
    }

    fn handle_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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

    fn render_row(
        index: usize,
        entry: &Entry,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let tool = entry.tool.clone();
        let id = tool.id.clone();
        let inactive_color = theme::text3();
        div()
            .id(eid("quick-row", &id))
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(10.))
            .py(px(7.))
            .rounded(px(8.))
            .when(selected, |element| element.bg(rgba(0x6366f129)))
            .when(!selected, |element| {
                element.hover(|style| style.bg(rgba(0xffffff0d)))
            })
            .cursor_pointer()
            .child(ui::tool_icon(&tool, 26.0, 13.0, 7.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(if selected {
                                theme::accent_text()
                            } else {
                                theme::text()
                            })
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(tool.name.clone()),
                    )
                    .child(
                        div()
                            .font_family(theme::MONO_FAMILY)
                            .text_size(px(10.5))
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
                rgba(0xffffff12),
            ))
            .child(
                div()
                    .flex_none()
                    .text_size(px(11.))
                    .text_color(inactive_color)
                    .child(format!("{} 次", tool.launch_count)),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.selected = index;
                this.launch(&id, window, cx);
            }))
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
            .gap(px(1.))
            .flex_1()
            .min_h(px(0.))
            .children(matches.iter().enumerate().skip(start).take(VISIBLE_ROWS).map(
                |(index, entry)| Self::render_row(index, entry, index == selected, cx),
            ))
            .when(total == 0, |element| {
                element.child(ui::empty_state(
                    "🔍",
                    "没有匹配的工具",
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
            None => format!("共 {} 个工具 · 收藏与常用优先", self.entries.len()),
        };

        div()
            .id("quick-panel")
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .p(px(12.))
            .rounded(px(14.))
            .bg(theme::modal_bg())
            .font_family(theme::FONT_FAMILY)
            .text_color(theme::text())
            .text_size(px(13.))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                this.handle_key(event, window, cx)
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(div().flex_1().child(self.search.clone()))
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(11.))
                            .text_color(theme::text3())
                            .child(format!("{total} / {}", self.entries.len())),
                    ),
            )
            .child(list)
            .child(div().h(px(1.)).bg(theme::border()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(hint_color)
                            .child(status),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(12.))
                            .text_size(px(11.))
                            .text_color(theme::text3())
                            .child("↑↓ 选择")
                            .child("Enter 启动")
                            .child("Esc 关闭"),
                    ),
            )
    }
}
