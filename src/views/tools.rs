use gpui::prelude::*;
use gpui::{Context, Div, div, px};

use crate::app::{SortKey, ToolboxApp};
use crate::ui::{self, eid};
use crate::views::tool_card::tool_card;

impl ToolboxApp {
    pub(crate) fn render_tools_page(&self, cx: &mut Context<Self>) -> Div {
        let list = self.filtered_tools(cx);

        let mut page = div().flex().flex_col().w_full();

        page = page.child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .mb(px(18.))
                .child(div().w(px(360.)).child(self.search.clone()))
                .child(ui::muted("排序"))
                .children(SortKey::all().into_iter().map(|sort| {
                    let active = self.sort == sort;
                    let id = eid("sort", sort.label());
                    ui::chip(id, sort.label().into(), None, active).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.sort = sort;
                            cx.notify();
                        },
                    ))
                }))
                .child(div().flex_1())
                .child(ui::muted("↑↓ 选择 · Enter 启动 · Ctrl+F 搜索"))
                .child(ui::icon_btn(eid("tools", "refresh"), "⟳").on_click(
                    cx.listener(|this, _, _, cx| this.refresh(cx)),
                )),
        );

        let categories = self.categories();
        let mut chips = div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .mb(px(18.))
            .child(
                ui::chip(
                    eid("category", "all"),
                    "全部".into(),
                    Some(self.tools.len()),
                    self.category.is_none(),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.category = None;
                    cx.notify();
                })),
            );
        for (name, count) in categories {
            let active = self.category.as_deref() == Some(name.as_str());
            let id = eid("category", &name);
            let selected = name.clone();
            chips = chips.child(
                ui::chip(id, name.into(), Some(count), active).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.category = Some(selected.clone());
                        cx.notify();
                    },
                )),
            );
        }
        if !self.tools.is_empty() {
            page = page.child(chips);
        }

        if list.is_empty() {
            let empty = if self.tools.is_empty() {
                ui::empty_state(
                    "📂",
                    "工具库还是空的",
                    "手动登记你的第一个便携软件，名称、路径、分类，十几秒完成。",
                )
                .child(
                    ui::btn_primary(eid("tools", "add"), "＋ 添加工具").on_click(
                        cx.listener(|this, _, window, cx| this.open_form(None, window, cx)),
                    ),
                )
            } else {
                ui::empty_state("🔍", "没有匹配的工具", "换个关键词，或清除分类筛选再试试。")
            };
            page = page.child(empty);
        } else {
            page = page.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(16.))
                    .children(list.iter().map(|tool| {
                        let selected = self.selected_id.as_deref() == Some(tool.id.as_str());
                        tool_card(tool, selected, cx)
                    })),
            );
        }

        page
    }
}
