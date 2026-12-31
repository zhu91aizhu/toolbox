use gpui::prelude::*;
use gpui::{AnyElement, Context, KeyDownEvent, div, px, rgba};

use crate::app::ToolboxApp;
use crate::theme;
use crate::ui::{self, eid};

impl ToolboxApp {
    pub(crate) fn render_confirm_modal(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(target) = &self.confirm else {
            return div().into_any_element();
        };
        let message = format!(
            "确定要删除「{}」吗？此操作只会移除记录，不会删除磁盘上的文件。",
            target.name
        );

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
                    .flex_none()
                    .w(px(38.))
                    .h(px(38.))
                    .rounded(px(10.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgba(0xfbbf2424))
                    .text_color(theme::warning())
                    .text_size(px(18.))
                    .child("⚠"),
            )
            .child(
                div()
                    .text_size(px(16.))
                    .font_weight(gpui::FontWeight::BOLD)
                    .child("删除工具"),
            )
            .child(div().flex_1())
            .child(
                ui::icon_btn(eid("confirm", "close"), "✕").on_click(cx.listener(
                    |this, _, _, cx| {
                        this.confirm = None;
                        cx.notify();
                    },
                )),
            );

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
                ui::btn_ghost(eid("confirm", "cancel"), "取消").on_click(cx.listener(
                    |this, _, _, cx| {
                        this.confirm = None;
                        cx.notify();
                    },
                )),
            )
            .child(
                ui::btn_danger(eid("confirm", "delete"), "删除")
                    .on_click(cx.listener(|this, _, _, cx| this.confirm_delete(cx))),
            );

        div()
            .id("confirm-overlay")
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
                    this.confirm = None;
                    cx.notify();
                }
            }))
            .child(
                div()
                    .id("confirm-card")
                    .flex()
                    .flex_col()
                    .w(px(420.))
                    .rounded(px(18.))
                    .bg(theme::modal_bg())
                    .border_1()
                    .border_color(theme::border_strong())
                    .shadow_lg()
                    .child(head)
                    .child(
                        div()
                            .px(px(24.))
                            .py(px(20.))
                            .text_size(px(13.))
                            .text_color(theme::text2())
                            .child(message),
                    )
                    .child(footer),
            )
            .into_any_element()
    }
}
