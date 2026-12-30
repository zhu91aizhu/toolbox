use gpui::prelude::*;
use gpui::{
    AnyElement, Background, Div, ElementId, FontWeight, IntoElement, Rgba, SharedString, Stateful,
    div, img, px, relative, rgba, rgb,
};

use crate::model::PortableTool;
use crate::theme;

/// 工具图标：优先显示从 exe 提取的真实图标，缺失时回退到 emoji
pub fn tool_icon(tool: &PortableTool, size: f32, glyph: f32, radius: f32) -> AnyElement {
    let icon_path = tool
        .icon_file
        .as_deref()
        .map(crate::service::resolve_tool_path)
        .filter(|path| path.is_file());

    match icon_path {
        Some(path) => {
            let inner = size * 0.76;
            div()
                .flex_none()
                .w(px(size))
                .h(px(size))
                .rounded(px(radius))
                .overflow_hidden()
                .flex()
                .items_center()
                .justify_center()
                .child(img(path).w(px(inner)).h(px(inner)))
                .into_any_element()
        }
        None => div()
            .flex_none()
            .w(px(size))
            .h(px(size))
            .rounded(px(radius))
            .bg(theme::category_gradient(&tool.category))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(glyph))
            .child(if tool.icon.is_empty() {
                "📦".to_string()
            } else {
                tool.icon.clone()
            })
            .into_any_element(),
    }
}

/// 组合出稳定的 ElementId（列表项等动态内容使用）
pub fn eid(prefix: &str, id: &str) -> ElementId {
    ElementId::Name(SharedString::from(format!("{prefix}-{id}")))
}

pub fn panel() -> Div {
    div()
        .flex()
        .flex_col()
        .bg(theme::panel_bg())
        .border_1()
        .border_color(theme::border())
        .rounded(px(14.))
        .p(px(20.))
}

/// 面板标题行：图标 + 标题 + 右侧提示
pub fn panel_title(icon: &str, title: &str, hint: Option<String>) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(9.))
        .mb(px(16.))
        .child(
            div()
                .text_size(px(15.))
                .line_height(px(20.))
                .child(icon.to_string()),
        )
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title.to_string()),
        )
        .child(div().flex_1())
        .children(hint.map(|text| {
            div()
                .text_size(px(12.))
                .text_color(theme::text3())
                .child(text)
        }))
}

pub fn muted(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(12.5))
        .text_color(theme::text3())
        .child(text.into())
}

fn base_button(id: ElementId, label: SharedString) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .px(px(16.))
        .py(px(9.))
        .rounded(px(10.))
        .text_size(px(13.))
        .line_height(px(18.))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .child(label)
}

pub fn btn_primary(id: ElementId, label: impl Into<SharedString>) -> Stateful<Div> {
    base_button(id, label.into())
        .bg(theme::brand_gradient())
        .text_color(rgb(0xffffff))
        .hover(|style| style.opacity(0.88))
}

pub fn btn_ghost(id: ElementId, label: impl Into<SharedString>) -> Stateful<Div> {
    base_button(id, label.into())
        .bg(rgba(0xffffff0d))
        .border_1()
        .border_color(theme::border())
        .text_color(theme::text2())
        .hover(|style| {
            style
                .bg(rgba(0xffffff18))
                .text_color(theme::text())
        })
}

pub fn btn_danger(id: ElementId, label: impl Into<SharedString>) -> Stateful<Div> {
    base_button(id, label.into())
        .bg(rgba(0xf8717124))
        .border_1()
        .border_color(rgba(0xf8717150))
        .text_color(theme::danger())
        .hover(|style| style.bg(rgba(0xf8717140)))
}

/// 小尺寸按钮（卡片内的“启动”等）
pub fn btn_sm(button: Stateful<Div>) -> Stateful<Div> {
    button
        .px(px(12.))
        .py(px(6.))
        .text_size(px(12.5))
        .rounded(px(8.))
}

pub fn icon_btn(id: ElementId, glyph: &str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .w(px(30.))
        .h(px(30.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.))
        .text_size(px(14.))
        .text_color(theme::text3())
        .cursor_pointer()
        .hover(|style| style.bg(rgba(0xffffff14)).text_color(theme::text()))
        .child(glyph.to_string())
}

pub fn icon_btn_danger(id: ElementId, glyph: &str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .w(px(30.))
        .h(px(30.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.))
        .text_size(px(14.))
        .text_color(theme::text3())
        .cursor_pointer()
        .hover(|style| style.bg(rgba(0xf8717126)).text_color(theme::danger()))
        .child(glyph.to_string())
}

pub fn badge(text: impl Into<SharedString>, fg: Rgba, bg: Rgba) -> Div {
    div()
        .px(px(9.))
        .py(px(2.))
        .rounded(px(999.))
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(fg)
        .bg(bg)
        .child(text.into())
}

pub fn chip(id: ElementId, label: SharedString, count: Option<usize>, active: bool) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(14.))
        .py(px(6.))
        .rounded(px(999.))
        .border_1()
        .border_color(if active {
            rgba(0x6366f18c)
        } else {
            theme::border()
        })
        .text_size(px(12.5))
        .text_color(if active {
            theme::accent_text()
        } else {
            theme::text2()
        })
        .when(active, |element| {
            element.bg(rgba(0x6366f147)).font_weight(FontWeight::SEMIBOLD)
        })
        .when(!active, |element| {
            element.bg(rgba(0xffffff08)).hover(|style| {
                style
                    .border_color(theme::border_strong())
                    .text_color(theme::text())
            })
        })
        .cursor_pointer()
        .child(label)
        .children(count.map(|count| {
            div()
                .text_size(px(11.))
                .opacity(0.65)
                .child(count.to_string())
        }))
}

#[derive(Clone, Copy)]
pub enum Tone {
    Accent,
    Violet,
    Warning,
    Success,
}

impl Tone {
    fn fg(self) -> Rgba {
        match self {
            Tone::Accent => rgb(0xa5b4fc),
            Tone::Violet => rgb(0xc4b5fd),
            Tone::Warning => theme::warning(),
            Tone::Success => theme::success(),
        }
    }

    fn bg(self) -> Rgba {
        match self {
            Tone::Accent => rgba(0x6366f129),
            Tone::Violet => rgba(0x8b5cf629),
            Tone::Warning => rgba(0xfbbf2424),
            Tone::Success => rgba(0x34d39924),
        }
    }
}

pub fn stat_card(icon: &str, label: &str, value: String, tone: Tone) -> Div {
    div()
        .flex()
        .flex_1()
        .min_w(px(0.))
        .items_center()
        .gap(px(15.))
        .p(px(18.))
        .rounded(px(14.))
        .border_1()
        .border_color(theme::border())
        .bg(rgba(0xffffff0b))
        .child(
            div()
                .flex_none()
                .w(px(46.))
                .h(px(46.))
                .rounded(px(13.))
                .flex()
                .items_center()
                .justify_center()
                .bg(tone.bg())
                .text_color(tone.fg())
                .text_size(px(19.))
                .child(icon.to_string()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .min_w(px(0.))
                .child(
                    div()
                        .text_size(px(25.))
                        .line_height(px(31.))
                        .font_weight(FontWeight::BOLD)
                        .child(value),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(theme::text3())
                        .child(label.to_string()),
                ),
        )
}

/// 一行进度条（分类分布、启动排行等）
pub fn bar_row(
    name: impl IntoElement,
    value_text: impl Into<SharedString>,
    percent: f32,
    background: Background,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .mb(px(14.))
        .w_full()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(12.5))
                .child(
                    div()
                        .text_color(theme::text2())
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(name),
                )
                .child(
                    div()
                        .text_color(theme::text3())
                        .child(value_text.into()),
                ),
        )
        .child(
            div()
                .h(px(8.))
                .w_full()
                .rounded(px(999.))
                .bg(rgba(0xffffff10))
                .child(
                    div()
                        .h_full()
                        .rounded(px(999.))
                        .w(relative(percent.clamp(0.02, 1.0)))
                        .bg(background),
                ),
        )
}

pub fn empty_state(emoji: &str, title: &str, desc: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.))
        .p(px(56.))
        .border_1()
        .border_dashed()
        .border_color(theme::border_strong())
        .rounded(px(14.))
        .text_center()
        .child(div().text_size(px(42.)).child(emoji.to_string()))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::text2())
                .child(title.to_string()),
        )
        .child(
            div()
                .text_size(px(13.))
                .max_w(px(400.))
                .text_color(theme::text3())
                .child(desc.to_string()),
        )
}

/// 表单标签
pub fn field_label(text: &str, required: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(3.))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::text2())
        .child(text.to_string())
        .children(required.then(|| {
            div()
                .text_size(px(12.))
                .text_color(theme::danger())
                .child("*")
        }))
}

/// 切换式勾选项
pub fn toggle_row(id: ElementId, glyph: &str, label: &str, checked: bool) -> Stateful<Div> {    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(9.))
        .text_size(px(13.))
        .text_color(theme::text2())
        .cursor_pointer()
        .child(
            div()
                .flex_none()
                .w(px(17.))
                .h(px(17.))
                .rounded(px(5.))
                .border_1()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(11.))
                .when(checked, |element| {
                    element
                        .bg(theme::accent())
                        .border_color(theme::accent())
                        .text_color(rgb(0xffffff))
                        .child("✓")
                })
                .when(!checked, |element| {
                    element
                        .bg(rgba(0xffffff08))
                        .border_color(theme::border_strong())
                }),
        )
        .child(div().text_size(px(13.)).child(glyph.to_string()))
        .child(label.to_string())
}
