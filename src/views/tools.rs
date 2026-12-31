use gpui::prelude::*;
use gpui::{Context, Div, div};

use crate::app::{PromptKind, SortKey, ToolboxApp, ViewMode};
use crate::theme;
use crate::ui::{self, eid};
use crate::views::tool_card::{tool_card, tool_row};

impl ToolboxApp {
    pub(crate) fn render_tools_page(&self, cx: &mut Context<Self>) -> Div {
        let list = self.filtered_tools(cx);

        let mut page = div().flex().flex_col().w_full();
        page = page.child(self.render_toolbar(cx));
        page = page.child(self.render_filter_bar(&list, cx));

        if !self.selection.is_empty() {
            page = page.child(self.render_batch_bar(cx));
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
                ui::empty_state(
                    "🔍",
                    "没有匹配的工具",
                    "换个关键词，或清除分类、标签、收藏等筛选条件再试试。",
                )
            };
            page = page.child(empty);
        } else if self.view == ViewMode::Grid {
            page = page.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(theme::dpx(16.))
                    .children(list.iter().map(|tool| {
                        let selected = self.is_selected(&tool.id)
                            || self.selected_id.as_deref() == Some(tool.id.as_str());
                        let hovered = self.hover_card.as_deref() == Some(tool.id.as_str());
                        let duplicate = self.is_duplicate(&tool.id);
                        tool_card(tool, selected, hovered, duplicate, cx)
                    })),
            );
        } else {
            page = page.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(theme::dpx(8.))
                    .children(list.iter().map(|tool| {
                        let selected = self.is_selected(&tool.id)
                            || self.selected_id.as_deref() == Some(tool.id.as_str());
                        let hovered = self.hover_card.as_deref() == Some(tool.id.as_str());
                        let duplicate = self.is_duplicate(&tool.id);
                        tool_row(tool, selected, hovered, duplicate, cx)
                    })),
            );
        }

        page
    }

    /// 搜索 + 排序 + 视图切换
    fn render_toolbar(&self, cx: &mut Context<Self>) -> Div {
        let mut bar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(theme::dpx(8.))
            .mb(theme::dpx(12.))
            .child(div().w(theme::dpx(260.)).child(self.search.clone()))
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
            .child(div().flex_1());

        for (mode, label) in [(ViewMode::Grid, "▦ 网格"), (ViewMode::List, "☰ 列表")] {
            let active = self.view == mode;
            bar = bar.child(
                ui::chip(eid("view", label), label.into(), None, active).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.view = mode;
                        cx.notify();
                    },
                )),
            );
        }

        bar.child(
            ui::icon_btn(eid("tools", "refresh"), "⟳")
                .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
        )
    }

    /// 分类 / 标签 / 快捷筛选 / 集合
    fn render_filter_bar(&self, list: &[crate::model::PortableTool], cx: &mut Context<Self>) -> Div {
        let categories = self.categories();
        let tags = self.tags();
        let collections = self.collections(cx);

        let mut cat_row = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(theme::dpx(8.))
            .child(ui::muted("分类"))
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
            cat_row = cat_row.child(ui::chip(id, name.into(), Some(count), active).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.category = if this.category.as_deref() == Some(selected.as_str()) {
                        None
                    } else {
                        Some(selected.clone())
                    };
                    cx.notify();
                }),
            ));
        }
        if !self.tools.is_empty() {
            cat_row = cat_row.child(
                ui::btn_sm(ui::btn_ghost(eid("category", "manage"), "⚙ 管理分类")).on_click(
                    cx.listener(|this, _, _, cx| this.toggle_category_panel(cx)),
                ),
            );
        }

        let mut bar = div().flex().flex_col().gap(theme::dpx(10.)).mb(theme::dpx(14.));
        if !self.tools.is_empty() {
            bar = bar.child(cat_row);
        }

        if !tags.is_empty() {
            let mut tag_row = div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(theme::dpx(8.))
                .child(ui::muted("标签"));
            for (tag, count) in tags {
                let active = self.tag_filter.as_deref() == Some(tag.as_str());
                let id = eid("tag", &tag);
                let selected = tag.clone();
                tag_row = tag_row.child(
                    ui::chip(id, format!("#{tag}").into(), Some(count), active).on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.tag_filter = if this.tag_filter.as_deref() == Some(selected.as_str())
                            {
                                None
                            } else {
                                Some(selected.clone())
                            };
                            cx.notify();
                        }),
                    ),
                );
            }
            bar = bar.child(tag_row);
        }

        let quick = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(theme::dpx(8.))
            .child(ui::muted("筛选"))
            .child(
                ui::chip(
                    eid("filter", "favorite"),
                    "★ 仅收藏".into(),
                    None,
                    self.only_favorite,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.only_favorite = !this.only_favorite;
                    cx.notify();
                })),
            )
            .child(
                ui::chip(
                    eid("filter", "missing"),
                    "⚠ 仅失效".into(),
                    None,
                    self.only_missing,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.only_missing = !this.only_missing;
                    cx.notify();
                })),
            )
            .child(ui::muted("Ctrl 点击多选 · Shift 连选"))
            .child(div().flex_1())
            .child(ui::muted(format!(
                "{} / {} 个工具",
                list.len(),
                self.tools.len()
            )))
            .child(
                ui::btn_sm(ui::btn_ghost(eid("tools", "select-all"), "全选")).on_click(
                    cx.listener(|this, _, _, cx| this.select_all(cx)),
                ),
            )
            .child(
                ui::btn_sm(ui::btn_ghost(eid("tools", "clear-filter"), "清除筛选")).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.category = None;
                        this.tag_filter = None;
                        this.only_favorite = false;
                        this.only_missing = false;
                        this.collection = None;
                        cx.notify();
                    }),
                ),
            );

        bar = bar.child(quick);

        if !collections.is_empty() {
            let mut coll_row = div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(theme::dpx(8.))
                .child(ui::muted("集合"));
            for collection in collections {
                let active = self.collection.as_deref() == Some(collection.id.as_str());
                let apply_id = collection.id.clone();
                let launch_id = collection.id.clone();
                let delete_id = collection.id.clone();
                coll_row = coll_row.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(theme::dpx(2.))
                        .child(
                            ui::chip(
                                eid("collection", &collection.id),
                                format!("{}（{}）", collection.name, collection.tool_ids.len())
                                    .into(),
                                None,
                                active,
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.apply_collection(&apply_id, cx);
                            })),
                        )
                        .child(
                            ui::icon_btn(eid("collection-launch", &collection.id), "▶")
                                .text_size(theme::dpx(11.))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.launch_collection(&launch_id, cx);
                                })),
                        )
                        .child(
                            ui::icon_btn_danger(eid("collection-del", &collection.id), "✕")
                                .text_size(theme::dpx(11.))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.delete_collection(&delete_id, cx);
                                })),
                        ),
                );
            }
            bar = bar.child(coll_row);
        }

        bar
    }

    /// 多选后出现的批量操作条
    fn render_batch_bar(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(theme::dpx(8.))
            .mb(theme::dpx(14.))
            .px(theme::dpx(12.))
            .py(theme::dpx(9.))
            .rounded(theme::dpx(12.))
            .border_1()
            .border_color(theme::accent_alpha(0x66))
            .bg(theme::accent_alpha(0x1f))
            .child(ui::badge(
                format!("已选 {} 项", self.selection.len()),
                theme::accent_text(),
                theme::accent_alpha(0x3d),
            ))
            .child(
                ui::btn_sm(ui::btn_primary(eid("batch", "launch"), "▶ 批量启动")).on_click(
                    cx.listener(|this, _, _, cx| this.batch_launch(cx)),
                ),
            )
            .child(
                ui::btn_sm(ui::btn_ghost(eid("batch", "favorite"), "★ 收藏")).on_click(
                    cx.listener(|this, _, _, cx| this.batch_favorite(true, cx)),
                ),
            )
            .child(
                ui::btn_sm(ui::btn_ghost(eid("batch", "unfavorite"), "☆ 取消收藏")).on_click(
                    cx.listener(|this, _, _, cx| this.batch_favorite(false, cx)),
                ),
            )
            .child(
                ui::btn_sm(ui::btn_ghost(eid("batch", "add-tag"), "＋ 加标签")).on_click(
                    cx.listener(|this, _, window, cx| {
                        this.open_prompt(PromptKind::AddTags, window, cx)
                    }),
                ),
            )
            .child(
                ui::btn_sm(ui::btn_ghost(eid("batch", "remove-tag"), "－ 移除标签")).on_click(
                    cx.listener(|this, _, window, cx| {
                        this.open_prompt(PromptKind::RemoveTags, window, cx)
                    }),
                ),
            )
            .child(
                ui::btn_sm(ui::btn_ghost(eid("batch", "category"), "⇄ 改分类")).on_click(
                    cx.listener(|this, _, window, cx| {
                        this.open_prompt(PromptKind::SetCategory, window, cx)
                    }),
                ),
            )
            .child(
                ui::btn_sm(ui::btn_ghost(eid("batch", "collection"), "＋ 存为集合")).on_click(
                    cx.listener(|this, _, window, cx| {
                        this.open_prompt(PromptKind::NewCollection, window, cx)
                    }),
                ),
            )
            .child(
                ui::btn_sm(ui::btn_ghost(eid("batch", "export"), "⬇ 导出选中")).on_click(
                    cx.listener(|this, _, _, cx| this.export_selection(cx)),
                ),
            )
            .child(div().flex_1())
            .child(
                ui::btn_sm(ui::btn_danger(eid("batch", "delete"), "🗑 删除")).on_click(
                    cx.listener(|this, _, _, cx| this.request_delete_selection(cx)),
                ),
            )
            .child(
                ui::btn_sm(ui::btn_ghost(eid("batch", "cancel"), "取消选择")).on_click(
                    cx.listener(|this, _, _, cx| this.clear_selection(cx)),
                ),
            )
    }
}
