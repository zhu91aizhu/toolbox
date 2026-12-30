use gpui::prelude::*;
use gpui::{Context, Div, div, px, rgba, rgb};

use crate::app::{PageId, ToolboxApp};
use crate::format::{format_number, format_size, relative_time};
use crate::model::PortableTool;
use crate::theme;
use crate::ui::{self, Tone, eid};

fn recent_row(tool: &PortableTool, cx: &mut Context<ToolboxApp>) -> impl IntoElement {
    let launch_id = tool.id.clone();
    let reveal_id = tool.id.clone();
    div()
        .id(eid("recent", &tool.id))
        .flex()
        .items_center()
        .gap(px(13.))
        .px(px(12.))
        .py(px(11.))
        .rounded(px(10.))
        .hover(|style| style.bg(rgba(0xffffff0d)))
        .child(
            div()
                .flex_none()
                .w(px(40.))
                .h(px(40.))
                .rounded(px(11.))
                .bg(theme::category_gradient(&tool.category))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(18.))
                .child(if tool.icon.is_empty() {
                    "📦".to_string()
                } else {
                    tool.icon.clone()
                }),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(px(0.))
                .child(
                    div()
                        .text_size(px(13.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(tool.name.clone()),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(theme::text3())
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(format!(
                            "{} · {} · 启动 {} 次",
                            tool.category,
                            relative_time(tool.last_launched_at),                            format_number(tool.launch_count)
                        )),
                ),
        )
        .child(
            ui::icon_btn(eid("recent-reveal", &reveal_id), "📁")
                .on_click(cx.listener(move |this, _, _, cx| this.on_reveal(&reveal_id, cx))),
        )
        .child(
            ui::btn_sm(ui::btn_primary(eid("recent-launch", &launch_id), "▶ 启动")).on_click(
                cx.listener(move |this, _, _, cx| this.on_launch(&launch_id, cx)),
            ),
        )
}

impl ToolboxApp {
    pub(crate) fn render_dashboard(&self, cx: &mut Context<Self>) -> Div {
        let Some(stats) = self.stats.clone() else {
            return div().p(px(40.)).child(ui::muted("正在加载数据…"));
        };

        let mut page = div().flex().flex_col().w_full();

        page = page.child(
            div()
                .flex()
                .gap(px(16.))
                .mb(px(22.))
                .child(ui::stat_card(
                    "📦",
                    "工具总数",
                    format_number(stats.total_tools as u64),
                    Tone::Accent,
                ))
                .child(ui::stat_card(
                    "⚡",
                    "累计启动次数",
                    format_number(stats.total_launches),
                    Tone::Violet,
                ))
                .child(ui::stat_card(
                    "★",
                    "收藏工具",
                    format_number(stats.favorite_count as u64),
                    Tone::Warning,
                ))
                .child(ui::stat_card(
                    "💾",
                    "占用空间",
                    format_size(stats.total_size_mb),
                    Tone::Success,
                )),
        );

        if stats.missing_count > 0 {
            page = page.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .px(px(18.))
                    .py(px(13.))
                    .mb(px(20.))
                    .rounded(px(10.))
                    .bg(rgba(0xfbbf2414))
                    .border_1()
                    .border_color(rgba(0xfbbf2440))
                    .text_size(px(13.))
                    .text_color(rgb(0xfcd34d))
                    .child("⚠".to_string())
                    .child(format!(
                        "有 {} 个工具的可执行文件已丢失或被移动，点击查看详情。",
                        stats.missing_count
                    ))
                    .child(div().flex_1())
                    .child(
                        ui::btn_sm(ui::btn_ghost(eid("banner", "goto"), "去处理")).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.page = PageId::Tools;
                                cx.notify();
                            }),
                        ),
                    ),
            );
        }

        if stats.total_tools == 0 {
            return page.child(
                ui::empty_state(
                    "🧰",
                    "开始构建你的便携工具库",
                    "把散落在各处的绿色软件、便携应用统一登记管理：记录路径与版本，一键启动，自动统计使用情况。",
                )
                .child(
                    ui::btn_primary(eid("empty", "add"), "＋ 添加第一个工具").on_click(
                        cx.listener(|this, _, window, cx| this.open_form(None, window, cx)),
                    ),
                ),
            );
        }

        let max_count = stats
            .category_stats
            .iter()
            .map(|c| c.count)
            .max()
            .unwrap_or(1)
            .max(1);

        let mut recent_panel = ui::panel().flex_1().min_w(px(0.)).child(ui::panel_title(
            "🕒",
            "最近使用",
            None,
        ));
        recent_panel = recent_panel.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(div().flex_1())
                .child(ui::btn_sm(ui::btn_ghost(eid("recent", "all"), "查看全部")).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.page = PageId::Tools;
                        cx.notify();
                    }),
                )),
        );
        if stats.recent_tools.is_empty() {
            recent_panel =
                recent_panel.child(ui::muted("还没有启动记录，去工具库启动一个工具试试。"));
        } else {
            for tool in &stats.recent_tools {
                recent_panel = recent_panel.child(recent_row(tool, cx));
            }
        }

        let mut category_panel = ui::panel().flex_1().min_w(px(0.)).child(ui::panel_title(
            "📦",
            "分类分布",
            Some(format!("共 {} 个分类", stats.category_stats.len())),
        ));
        for category in &stats.category_stats {
            let percent = category.count as f32 / max_count as f32;
            category_panel = category_panel.child(ui::bar_row(
                category.category.clone(),
                format!("{} 个 · {}", category.count, format_size(category.size_mb)),
                percent,
                theme::category_gradient(&category.category),
            ));
        }

        page.child(
            div()
                .flex()
                .gap(px(16.))
                .child(recent_panel)
                .child(category_panel),
        )
    }
}
