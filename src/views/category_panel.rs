use gpui::prelude::*;
use gpui::{AnyElement, Context, Window, div, px, rgba};

use crate::app::{PromptKind, ToolboxApp};
use crate::theme;
use crate::ui::{self, eid};

impl ToolboxApp {
    /// 分类管理面板：重命名、删除（删除后其中的工具移到「未分类」）
    pub(crate) fn render_category_panel(
        &self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let categories = self.categories();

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
                    .child("分类管理"),
            )
            .child(div().flex_1())
            .child(
                ui::icon_btn(eid("catpanel", "close"), "✕")
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_category_panel(cx))),
            );

        let mut rows = div()
            .id("category-list")
            .flex()
            .flex_col()
            .gap(px(8.))
            .max_h(px(420.))
            .overflow_y_scroll()
            .px(px(24.))
            .py(px(18.));

        if categories.is_empty() {
            rows = rows.child(ui::muted("还没有任何分类，先添加几个工具吧。"));
        }

        for (name, count) in categories {
            let rename_from = name.clone();
            let delete_name = name.clone();
            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(14.))
                    .py(px(10.))
                    .rounded(px(10.))
                    .border_1()
                    .border_color(theme::border())
                    .bg(rgba(0xffffff08))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_size(px(13.))
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(name.clone()),
                    )
                    .child(ui::badge(
                        format!("{count} 个工具"),
                        theme::text3(),
                        rgba(0xffffff10),
                    ))
                    .child(
                        ui::btn_sm(ui::btn_ghost(eid("cat", &format!("rename-{name}")), "重命名"))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_prompt(
                                    PromptKind::RenameCategory {
                                        from: rename_from.clone(),
                                    },
                                    window,
                                    cx,
                                );
                            })),
                    )
                    .child(
                        ui::btn_sm(ui::btn_danger(eid("cat", &format!("delete-{name}")), "删除"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.delete_category(&delete_name, cx);
                            })),
                    ),
            );
        }

        div()
            .id("category-overlay")
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .bg(rgba(0x05080ead))
            .flex()
            .items_center()
            .justify_center()
            .occlude()
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, _, _, cx| this.toggle_category_panel(cx)),
            )
            .child(
                div()
                    .id("category-card")
                    .flex()
                    .flex_col()
                    .w(px(460.))
                    .rounded(px(18.))
                    .bg(theme::modal_bg())
                    .border_1()
                    .border_color(theme::border_strong())
                    .shadow_lg()
                    .on_mouse_down(gpui::MouseButton::Left, cx.listener(|_, _, _, cx| {
                        cx.stop_propagation();
                    }))
                    .child(head)
                    .child(rows)
                    .child(
                        div()
                            .px(px(24.))
                            .py(px(16.))
                            .border_t_1()
                            .border_color(theme::border())
                            .text_size(px(12.))
                            .text_color(theme::text3())
                            .child("删除分类不会删除工具，其中的工具会被移动到「未分类」。"),
                    ),
            )
            .into_any_element()
    }
}
