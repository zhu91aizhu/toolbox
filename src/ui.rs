use gpui::prelude::*;
use gpui::{
    AnyElement, Background, Div, ElementId, FontWeight, IntoElement, Rgba, SharedString, Stateful,
    div, img, relative, rgba, rgb,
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
                .w(theme::dpx(size))
                .h(theme::dpx(size))
                .rounded(theme::dpx(radius))
                .overflow_hidden()
                .flex()
                .items_center()
                .justify_center()
                .child(img(path).w(theme::dpx(inner)).h(theme::dpx(inner)))
                .into_any_element()
        }
        None => div()
            .flex_none()
            .w(theme::dpx(size))
            .h(theme::dpx(size))
            .rounded(theme::dpx(radius))
            .bg(theme::category_gradient(&tool.category))
            .flex()
            .items_center()
            .justify_center()
            .text_size(theme::dpx(glyph))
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
        .rounded(theme::dpx(14.))
        .p(theme::dpx(20.))
}

/// 面板标题行：图标 + 标题 + 右侧提示
pub fn panel_title(icon: &str, title: &str, hint: Option<String>) -> Div {
    div()
        .flex()
        .items_center()
        .gap(theme::dpx(9.))
        .mb(theme::dpx(16.))
        .child(
            div()
                .text_size(theme::dpx(15.))
                .line_height(theme::dpx(20.))
                .child(icon.to_string()),
        )
        .child(
            div()
                .text_size(theme::dpx(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title.to_string()),
        )
        .child(div().flex_1())
        .children(hint.map(|text| {
            div()
                .text_size(theme::dpx(12.))
                .text_color(theme::text3())
                .child(text)
        }))
}

pub fn muted(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(theme::dpx(12.5))
        .text_color(theme::text3())
        .child(text.into())
}

fn base_button(id: ElementId, label: SharedString) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap(theme::dpx(8.))
        .px(theme::dpx(16.))
        .py(theme::dpx(9.))
        .rounded(theme::dpx(10.))
        .text_size(theme::dpx(13.))
        .line_height(theme::dpx(18.))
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
        .bg(theme::overlay(0x0d))
        .border_1()
        .border_color(theme::border())
        .text_color(theme::text2())
        .hover(|style| {
            style
                .bg(theme::overlay(0x18))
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
        .px(theme::dpx(12.))
        .py(theme::dpx(6.))
        .text_size(theme::dpx(12.5))
        .rounded(theme::dpx(8.))
}

pub fn icon_btn(id: ElementId, glyph: &str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .w(theme::dpx(30.))
        .h(theme::dpx(30.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::dpx(8.))
        .text_size(theme::dpx(14.))
        .text_color(theme::text3())
        .cursor_pointer()
        .hover(|style| style.bg(theme::overlay(0x14)).text_color(theme::text()))
        .child(glyph.to_string())
}

pub fn icon_btn_danger(id: ElementId, glyph: &str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .w(theme::dpx(30.))
        .h(theme::dpx(30.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::dpx(8.))
        .text_size(theme::dpx(14.))
        .text_color(theme::text3())
        .cursor_pointer()
        .hover(|style| style.bg(rgba(0xf8717126)).text_color(theme::danger()))
        .child(glyph.to_string())
}

pub fn badge(text: impl Into<SharedString>, fg: Rgba, bg: Rgba) -> Div {
    div()
        .px(theme::dpx(9.))
        .py(theme::dpx(2.))
        .rounded(theme::dpx(999.))
        .text_size(theme::dpx(11.))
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
        .gap(theme::dpx(6.))
        .px(theme::dpx(14.))
        .py(theme::dpx(6.))
        .rounded(theme::dpx(999.))
        .border_1()
        .border_color(if active {
            theme::accent_alpha(0x8c)
        } else {
            theme::border()
        })
        .text_size(theme::dpx(12.5))
        .text_color(if active {
            theme::accent_text()
        } else {
            theme::text2()
        })
        .when(active, |element| {
            element.bg(theme::accent_alpha(0x47)).font_weight(FontWeight::SEMIBOLD)
        })
        .when(!active, |element| {
            element.bg(theme::overlay(0x08)).hover(|style| {
                style
                    .border_color(theme::border_strong())
                    .text_color(theme::text())
            })
        })
        .cursor_pointer()
        .child(label)
        .children(count.map(|count| {
            div()
                .text_size(theme::dpx(11.))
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
            Tone::Accent => theme::accent_text(),
            Tone::Violet => theme::tag_text(),
            Tone::Warning => theme::warning(),
            Tone::Success => theme::success(),
        }
    }

    fn bg(self) -> Rgba {
        match self {
            Tone::Accent => theme::accent_alpha(0x29),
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
        .min_w(theme::dpx(0.))
        .items_center()
        .gap(theme::dpx(15.))
        .p(theme::dpx(18.))
        .rounded(theme::dpx(14.))
        .border_1()
        .border_color(theme::border())
        .bg(theme::overlay(0x0b))
        .child(
            div()
                .flex_none()
                .w(theme::dpx(46.))
                .h(theme::dpx(46.))
                .rounded(theme::dpx(13.))
                .flex()
                .items_center()
                .justify_center()
                .bg(tone.bg())
                .text_color(tone.fg())
                .text_size(theme::dpx(19.))
                .child(icon.to_string()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .min_w(theme::dpx(0.))
                .child(
                    div()
                        .text_size(theme::dpx(25.))
                        .line_height(theme::dpx(31.))
                        .font_weight(FontWeight::BOLD)
                        .child(value),
                )
                .child(
                    div()
                        .text_size(theme::dpx(12.5))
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
        .gap(theme::dpx(6.))
        .mb(theme::dpx(14.))
        .w_full()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .text_size(theme::dpx(12.5))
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
                .h(theme::dpx(8.))
                .w_full()
                .rounded(theme::dpx(999.))
                .bg(theme::overlay(0x10))
                .child(
                    div()
                        .h_full()
                        .rounded(theme::dpx(999.))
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
        .gap(theme::dpx(12.))
        .p(theme::dpx(56.))
        .border_1()
        .border_dashed()
        .border_color(theme::border_strong())
        .rounded(theme::dpx(14.))
        .text_center()
        .child(div().text_size(theme::dpx(42.)).child(emoji.to_string()))
        .child(
            div()
                .text_size(theme::dpx(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::text2())
                .child(title.to_string()),
        )
        .child(
            div()
                .text_size(theme::dpx(13.))
                .max_w(theme::dpx(400.))
                .text_color(theme::text3())
                .child(desc.to_string()),
        )
}

/// 表单标签
pub fn field_label(text: &str, required: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap(theme::dpx(3.))
        .text_size(theme::dpx(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::text2())
        .child(text.to_string())
        .children(required.then(|| {
            div()
                .text_size(theme::dpx(12.))
                .text_color(theme::danger())
                .child("*")
        }))
}

/// 切换式勾选项
pub fn toggle_row(id: ElementId, glyph: &str, label: &str, checked: bool) -> Stateful<Div> {    div()
        .id(id)
        .flex()
        .items_center()
        .gap(theme::dpx(9.))
        .text_size(theme::dpx(13.))
        .text_color(theme::text2())
        .cursor_pointer()
        .child(
            div()
                .flex_none()
                .w(theme::dpx(17.))
                .h(theme::dpx(17.))
                .rounded(theme::dpx(5.))
                .border_1()
                .flex()
                .items_center()
                .justify_center()
                .text_size(theme::dpx(11.))
                .when(checked, |element| {
                    element
                        .bg(theme::accent())
                        .border_color(theme::accent())
                        .text_color(rgb(0xffffff))
                        .child("✓")
                })
                .when(!checked, |element| {
                    element
                        .bg(theme::overlay(0x08))
                        .border_color(theme::border_strong())
                }),
        )
        .child(div().text_size(theme::dpx(13.)).child(glyph.to_string()))
        .child(label.to_string())
}
