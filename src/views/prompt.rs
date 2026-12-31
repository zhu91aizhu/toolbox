use gpui::prelude::*;
use gpui::{AnyElement, Context, KeyDownEvent, div, px, rgba};

use crate::app::ToolboxApp;
use crate::theme;
use crate::ui::{self, eid};

impl ToolboxApp {
    /// 通用输入弹窗：重命名分类、批量改分类、加/移除标签、保存为集合
    pub(crate) fn render_prompt_modal(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(prompt) = &self.prompt else {
            return div().into_any_element();
        };

        let head = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(24.))
            .pt(px(20.))
            .pb(px(16.))
            .border_b_1()
            .border_color(theme::border())
            .child(
                div()
                    .text_size(px(16.))
                    .font_weight(gpui::FontWeight::BOLD)
                    .child(prompt.title.clone()),
            )
            .child(div().flex_1())
            .child(
                ui::icon_btn(eid("prompt", "close"), "✕")
                    .on_click(cx.listener(|this, _, _, cx| this.close_prompt(cx))),
            );

        let body = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .px(px(24.))
            .py(px(20.))
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(theme::text3())
                    .child(prompt.hint.clone()),
            )
            .child(prompt.value.clone())
            .children(prompt.error.clone().map(|message| {
                div()
                    .px(px(12.))
                    .py(px(9.))
                    .rounded(px(8.))
                    .bg(rgba(0xf871711a))
                    .border_1()
                    .border_color(rgba(0xf8717140))
                    .text_color(theme::danger())
                    .text_size(px(12.))
                    .child(message)
            }));

        let footer = div()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(10.))
            .px(px(24.))
            .py(px(18.))
            .border_t_1()
            .border_color(theme::border())
            .child(
                ui::btn_ghost(eid("prompt", "cancel"), "取消")
                    .on_click(cx.listener(|this, _, _, cx| this.close_prompt(cx))),
            )
            .child(
                ui::btn_primary(eid("prompt", "ok"), prompt.confirm.clone())
                    .on_click(cx.listener(|this, _, _, cx| this.submit_prompt(cx))),
            );

        div()
            .id("prompt-overlay")
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .bg(rgba(0x05080ead))
            .flex()
            .items_center()
            .justify_center()
            .occlude()
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                if event.keystroke.key == "escape" {
                    this.close_prompt(cx);
                } else if event.keystroke.key == "enter" {
                    this.submit_prompt(cx);
                }
            }))
            .child(
                div()
                    .id("prompt-card")
                    .flex()
                    .flex_col()
                    .w(px(420.))
                    .rounded(px(18.))
                    .bg(theme::modal_bg())
                    .border_1()
                    .border_color(theme::border_strong())
                    .shadow_lg()
                    .child(head)
                    .child(body)
                    .child(footer),
            )
            .into_any_element()
    }
}
