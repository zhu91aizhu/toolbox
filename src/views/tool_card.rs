use gpui::prelude::*;
use gpui::{AnyElement, ClickEvent, Context, Div, div, rgba};

use crate::app::ToolboxApp;
use crate::format::{compact_time, format_number, format_size};
use crate::model::PortableTool;
use crate::theme;
use crate::ui::{self, eid};

/// 列表视图的一行：图标 + 名称 + 分类/标签 + 统计 + 操作
pub fn tool_row(
    tool: &PortableTool,
    selected: bool,
    hovered: bool,
    duplicate: bool,
    cx: &mut Context<ToolboxApp>,
) -> AnyElement {
    let select_id = tool.id.clone();
    let launch_id = tool.id.clone();
    let favorite_id = tool.id.clone();
    let edit_id = tool.id.clone();
    let delete_id = tool.id.clone();
    let menu_id = tool.id.clone();
    let menu_click_id = tool.id.clone();
    let hover_id = tool.id.clone();
    let more_id = tool.id.clone();

    let launch_button = if tool.exists {
        ui::btn_sm(ui::btn_primary(eid("row-launch", &launch_id), "▶ 启动"))
            .on_click(cx.listener(move |this, _, _, cx| this.on_launch(&launch_id, cx)))
    } else {
        let relocate_id = tool.id.clone();
        ui::btn_sm(ui::btn_ghost(eid("row-relocate", &relocate_id), "🔗 重新定位"))
            .text_color(theme::warning())
            .on_click(cx.listener(move |this, _, _, cx| this.on_relocate(&relocate_id, cx)))
    };

    let more_button = (!tool.profiles.is_empty()).then(|| {
        ui::icon_btn(eid("row-menu", &more_id), "▾").on_click(cx.listener(
            move |this, event: &ClickEvent, _, cx| {
                this.open_menu(&menu_click_id, event.position(), cx);
            },
        ))
    });

    let favorite_button = ui::icon_btn(
        eid("row-favorite", &favorite_id),
        if tool.favorite { "★" } else { "☆" },
    )
    .when(tool.favorite, |element| {
        element.text_color(theme::warning())
    })
    .on_click(cx.listener(move |this, _, _, cx| this.on_toggle_favorite(&favorite_id, cx)));

    let mut tag_row = div().flex().items_center().flex_none().gap(theme::dpx(6.));
    if !tool.exists {
        tag_row = tag_row.child(ui::badge("缺失", theme::danger(), rgba(0xf8717126)));
    }
    if duplicate {
        tag_row = tag_row.child(ui::badge("重复", theme::warning(), rgba(0xfbbf2430)));
    }
    for tag in tool.tags.iter().take(3) {
        tag_row = tag_row.child(
            div()
                .px(theme::dpx(8.))
                .py(theme::dpx(1.))
                .rounded(theme::dpx(6.))
                .bg(rgba(0x8b5cf621))
                .text_color(theme::tag_text())
                .text_size(theme::dpx(10.5))
                .child(format!("#{tag}")),
        );
    }

    div()
        .id(eid("row", &tool.id))
        .flex()
        .items_center()
        .gap(theme::dpx(14.))
        .w_full()
        .px(theme::dpx(16.))
        .py(theme::dpx(10.))
        .rounded(theme::dpx(12.))
        .border_1()
        .border_color(if selected {
            theme::accent_alpha(0xcc)
        } else {
            theme::border()
        })
        .bg(if selected {
            theme::overlay(0x1c)
        } else {
            theme::card_bg()
        })
        .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
            let modifiers = event.modifiers();
            this.select_card(&select_id, &modifiers, cx);
        }))
        .on_aux_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
            this.open_menu(&menu_id, event.position(), cx);
        }))
        .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
            let current = this.hover_card.as_deref() == Some(hover_id.as_str());
            if *hovered && !current {
                this.hover_card = Some(hover_id.clone());
                cx.notify();
            } else if !*hovered && current {
                this.hover_card = None;
                cx.notify();
            }
        }))
        .when(hovered, |element| {
            element.border_color(theme::accent_alpha(0x99)).bg(theme::overlay(0x14))
        })
        .hover(|style| style.border_color(theme::accent_alpha(0x66)).bg(theme::overlay(0x14)))
        .child(ui::tool_icon(tool, 34., 17., 9.))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(theme::dpx(0.))
                .child(
                    div()
                        .text_size(theme::dpx(13.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(tool.name.clone()),
                )
                .child(
                    div()
                        .text_size(theme::dpx(11.))
                        .text_color(theme::text3())
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(if !tool.exists {
                            "文件缺失，需要重新定位".to_string()
                        } else if tool.alias.is_empty() {
                            tool.exe_path.clone()
                        } else {
                            format!("{} · {}", tool.alias, tool.exe_path)
                        }),
                ),
        )
        .child(
            ui::badge(tool.category.clone(), theme::text2(), theme::overlay(0x12)),
        )
        .child(tag_row)
        .child(div().flex_none().w(theme::dpx(78.)).child(stat_mini(
            "⚡",
            format!("{} 次", format_number(tool.launch_count)),
        )))
        .child(
            div()
                .flex_none()
                .w(theme::dpx(74.))
                .child(stat_mini("💾", format_size(tool.size_mb))),
        )
        .child(
            div()
                .flex_none()
                .w(theme::dpx(74.))
                .child(stat_mini("🕐", compact_time(tool.last_launched_at))),
        )
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(theme::dpx(2.))
                .child(favorite_button)
                .child(
                    ui::icon_btn(eid("row-edit", &edit_id), "✏️").on_click(cx.listener(
                        move |this, _, window, cx| {
                            let editing =
                                this.tools.iter().find(|tool| tool.id == edit_id).cloned();
                            this.open_form(editing, window, cx);
                        },
                    )),
                )
                .child(
                    ui::icon_btn_danger(eid("row-delete", &delete_id), "🗑️").on_click(
                        cx.listener(move |this, _, _, cx| {
                            let target = this
                                .tools
                                .iter()
                                .find(|tool| tool.id == delete_id)
                                .cloned();
                            if let Some(tool) = target {
                                this.request_delete(&tool, cx);
                            }
                        }),
                    ),
                )
                .children(more_button)
                .child(launch_button),
        )
        .into_any_element()
}

fn stat_mini(glyph: &str, text: String) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(theme::dpx(4.))
        .text_size(theme::dpx(11.))
        .text_color(theme::text3())
        .child(div().text_size(theme::dpx(11.)).child(glyph.to_string()))
        .child(text)
}

pub fn tool_card(
    tool: &PortableTool,
    selected: bool,
    hovered: bool,
    duplicate: bool,
    cx: &mut Context<ToolboxApp>,
) -> AnyElement {
    let card_id = tool.id.clone();
    let launch_id = tool.id.clone();
    let reveal_id = tool.id.clone();
    let favorite_id = tool.id.clone();
    let edit_id = tool.id.clone();
    let delete_id = tool.id.clone();
    let menu_id = tool.id.clone();
    let menu_click_id = tool.id.clone();
    let menu_hover_id = tool.id.clone();
    let more_id = tool.id.clone();

    let mut tag_row = div().flex().flex_wrap().gap(theme::dpx(6.));
    if !tool.version.is_empty() {
        tag_row = tag_row.child(ui::badge(
            format!("v{}", tool.version),
            theme::text2(),
            theme::overlay(0x12),
        ));
    }
    tag_row = tag_row.child(if tool.exists {
        ui::badge("就绪", theme::success(), rgba(0x34d39922))
    } else {
        ui::badge("文件缺失", theme::danger(), rgba(0xf8717126))
    });
    if duplicate {
        tag_row = tag_row.child(ui::badge("重复", theme::warning(), rgba(0xfbbf2430)));
    }
    if tool.run_as_admin {
        tag_row = tag_row.child(ui::badge("管理员", theme::warning(), rgba(0xfbbf2426)));
    }
    if !tool.profiles.is_empty() {
        tag_row = tag_row.child(ui::badge(
            format!("{} 套模板", tool.profiles.len()),
            theme::accent_text(),
            theme::accent_alpha(0x29),
        ));
    }
    for tag in tool.tags.iter().take(3) {
        tag_row = tag_row.child(
            div()
                .px(theme::dpx(9.))
                .py(theme::dpx(2.))
                .rounded(theme::dpx(6.))
                .bg(rgba(0x8b5cf621))
                .text_color(theme::tag_text())
                .text_size(theme::dpx(11.))
                .child(format!("#{tag}")),
        );
    }

    let launch_button = if tool.exists {
        ui::btn_sm(ui::btn_primary(eid("launch", &launch_id), "▶ 启动"))
            .on_click(cx.listener(move |this, _, _, cx| this.on_launch(&launch_id, cx)))
    } else {
        let relocate_id = tool.id.clone();
        ui::btn_sm(ui::btn_ghost(eid("relocate", &relocate_id), "🔗 重新定位"))
            .text_color(theme::warning())
            .on_click(cx.listener(move |this, _, _, cx| this.on_relocate(&relocate_id, cx)))
    };

    // 有启动模板时，启动按钮右侧提供模板选择菜单
    let more_button = (!tool.profiles.is_empty()).then(|| {
        ui::icon_btn(eid("menu", &more_id), "▾").on_click(cx.listener(
            move |this, event: &ClickEvent, _, cx| {
                this.open_menu(&menu_click_id, event.position(), cx);
            },
        ))
    });

    let favorite_button = ui::icon_btn(
        eid("favorite", &favorite_id),
        if tool.favorite { "★" } else { "☆" },
    )
    .when(tool.favorite, |element| {
        element.text_color(theme::warning())
    })
    .on_click(cx.listener(move |this, _, _, cx| this.on_toggle_favorite(&favorite_id, cx)));

    div()
        .id(eid("card", &tool.id))
        .flex()
        .flex_col()
        .flex_none()
        .w(theme::dpx(300.))
        .gap(theme::dpx(12.))
        .p(theme::dpx(18.))
        .rounded(theme::dpx(14.))
        .border_1()
        .border_color(if selected {
            theme::accent_alpha(0xcc)
        } else {
            theme::border()
        })
        .bg(if selected {
            theme::overlay(0x1c)
        } else {
            theme::card_bg()
        })
        .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
            let modifiers = event.modifiers();
            this.select_card(&card_id, &modifiers, cx);
        }))
        // 右键或「▾」按钮弹出卡片菜单
        .on_aux_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
            this.open_menu(&menu_id, event.position(), cx);
        }))
        // 记录悬停的卡片：把文件拖到卡片上时作为启动参数
        .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
            let current = this.hover_card.as_deref() == Some(menu_hover_id.as_str());
            if *hovered && !current {
                this.hover_card = Some(menu_hover_id.clone());
                cx.notify();
            } else if !*hovered && current {
                this.hover_card = None;
                cx.notify();
            }
        }))
        .when(hovered, |element| {
            element.border_color(theme::accent_alpha(0x99)).bg(theme::overlay(0x14))
        })
        .hover(|style| style.border_color(theme::accent_alpha(0x66)).bg(theme::overlay(0x14)))
        .child(
            div()
                .flex()
                .items_center()
                .gap(theme::dpx(12.))
                .child(ui::tool_icon(tool, 46., 22., 13.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w(theme::dpx(0.))
                        .child(
                            div()
                                .text_size(theme::dpx(14.5))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(tool.name.clone()),
                        )
                        .child(
                            div()
                                .text_size(theme::dpx(11.5))
                                .text_color(theme::text3())
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(if tool.alias.is_empty() {
                                    tool.category.clone()
                                } else {
                                    format!("{} · {}", tool.alias, tool.category)
                                }),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(theme::dpx(2.))
                        .child(favorite_button)
                        .child(
                            ui::icon_btn(eid("edit", &edit_id), "✏️").on_click(cx.listener(
                                move |this, _, window, cx| {
                                    let editing =
                                        this.tools.iter().find(|tool| tool.id == edit_id).cloned();
                                    this.open_form(editing, window, cx);
                                },
                            )),
                        )
                        .child(
                            ui::icon_btn_danger(eid("delete", &delete_id), "🗑️").on_click(
                                cx.listener(move |this, _, _, cx| {
                                    let target = this
                                        .tools
                                        .iter()
                                        .find(|tool| tool.id == delete_id)
                                        .cloned();
                                    if let Some(tool) = target {
                                        this.request_delete(&tool, cx);
                                    }
                                }),
                            ),
                        ),
                ),
        )
        .child(tag_row)
        .children((!tool.description.is_empty()).then(|| {
            div()
                .text_size(theme::dpx(12.5))
                .line_height(theme::dpx(19.))
                .h(theme::dpx(38.))
                .overflow_hidden()
                .text_color(theme::text2())
                .child(tool.description.clone())
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap(theme::dpx(8.))
                .px(theme::dpx(10.))
                .py(theme::dpx(7.))
                .rounded(theme::dpx(8.))
                .border_1()
                .border_color(theme::border())
                .bg(theme::inset())
                .child(
                    div()
                        .flex_1()
                        .min_w(theme::dpx(0.))
                        .font_family(theme::MONO_FAMILY)
                        .text_size(theme::dpx(11.))
                        .text_color(theme::text3())
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(tool.exe_path.clone()),
                )
                .child(
                    ui::icon_btn(eid("reveal", &reveal_id), "📁").on_click(
                        cx.listener(move |this, _, _, cx| this.on_reveal(&reveal_id, cx)),
                    ),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(theme::dpx(8.))
                .pt(theme::dpx(12.))
                .border_t_1()
                .border_color(theme::border())
                .child(stat_mini(
                    "⚡",
                    format!("{} 次", format_number(tool.launch_count)),
                ))
                .child(stat_mini("🕐", compact_time(tool.last_launched_at)))
                .child(stat_mini("💾", format_size(tool.size_mb)))
                .child(div().flex_1())
                .children(more_button)
                .child(launch_button),
        )
        .into_any_element()
}
