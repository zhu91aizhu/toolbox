use gpui::prelude::*;
use gpui::{Context, Div, div, rgba};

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
        .gap(theme::dpx(13.))
        .px(theme::dpx(12.))
        .py(theme::dpx(11.))
        .rounded(theme::dpx(10.))
        .hover(|style| style.bg(theme::overlay(0x0d)))
        .child(ui::tool_icon(tool, 40., 18., 11.))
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
                        .text_size(theme::dpx(11.5))
                        .text_color(theme::text3())
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(format!(
                            "{} · {} · 启动 {} 次",
                            tool.category,
                            relative_time(tool.last_launched_at),
                            format_number(tool.launch_count)
                        )),
                ),
        )
        .child(
            ui::icon_btn(eid("recent-reveal", &reveal_id), "📁")
                .on_click(cx.listener(move |this, _, _, cx| this.on_reveal(&reveal_id, cx))),
        )
        .child(
            ui::btn_sm(ui::btn_primary(eid("recent-launch", &launch_id), "▶ 启动"))
                .on_click(cx.listener(move |this, _, _, cx| this.on_launch(&launch_id, cx))),
        )
}

impl ToolboxApp {
    pub(crate) fn render_dashboard(&self, cx: &mut Context<Self>) -> Div {
        let Some(stats) = self.stats.clone() else {
            return div().p(theme::dpx(40.)).child(ui::muted("正在加载数据…"));
        };

        let mut page = div().flex().flex_col().w_full();

        page = page.child(
            div()
                .flex()
                .gap(theme::dpx(16.))
                .mb(theme::dpx(22.))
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
                    .gap(theme::dpx(12.))
                    .px(theme::dpx(18.))
                    .py(theme::dpx(13.))
                    .mb(theme::dpx(20.))
                    .rounded(theme::dpx(10.))
                    .bg(rgba(0xfbbf2414))
                    .border_1()
                    .border_color(rgba(0xfbbf2440))
                    .text_size(theme::dpx(13.))
                    .text_color(theme::warning_text())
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
                    "把 exe 直接拖进窗口即可添加，自动读取名称、版本与图标；也可以点击下方按钮手动登记。",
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

        let mut recent_panel =
            ui::panel()
                .flex_1()
                .min_w(theme::dpx(0.))
                .child(ui::panel_title("🕒", "最近使用", None));
        recent_panel = recent_panel.child(
            div()
                .flex()
                .items_center()
                .gap(theme::dpx(8.))
                .child(div().flex_1())
                .child(
                    ui::btn_sm(ui::btn_ghost(eid("recent", "all"), "查看全部")).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.page = PageId::Tools;
                            cx.notify();
                        }),
                    ),
                ),
        );
        if stats.recent_tools.is_empty() {
            recent_panel =
                recent_panel.child(ui::muted("还没有启动记录，去工具库启动一个工具试试。"));
        } else {
            for tool in &stats.recent_tools {
                recent_panel = recent_panel.child(recent_row(tool, cx));
            }
        }

        let mut category_panel = ui::panel().flex_1().min_w(theme::dpx(0.)).child(ui::panel_title(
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

        page = page.child(
            div()
                .flex()
                .gap(theme::dpx(16.))
                .mb(theme::dpx(16.))
                .child(recent_panel)
                .child(category_panel),
        );

        // 启动时间线：按时间倒序展示每一次启动
        let history = self.launch_history(cx);
        let mut timeline = ui::panel().child(ui::panel_title(
            "🕰",
            "启动时间线",
            Some(if history.is_empty() {
                "暂无记录".to_string()
            } else {
                format!("最近 {} 次", history.len().min(20))
            }),
        ));
        if history.is_empty() {
            timeline = timeline.child(ui::muted("启动任意工具后，这里会按时间记录每一次启动。"));
        } else {
            for record in history.iter().take(20) {
                let mut row = div()
                    .flex()
                    .items_center()
                    .gap(theme::dpx(12.))
                    .py(theme::dpx(8.))
                    .border_b_1()
                    .border_color(theme::overlay(0x0d))
                    .child(
                        div()
                            .flex_none()
                            .w(theme::dpx(8.))
                            .h(theme::dpx(8.))
                            .rounded(theme::dpx(999.))
                            .bg(theme::accent()),
                    )
                    .child(
                        div()
                            .flex_none()
                            .w(theme::dpx(150.))
                            .font_family(theme::MONO_FAMILY)
                            .text_size(theme::dpx(11.))
                            .text_color(theme::text3())
                            .child(crate::format::date_time(Some(record.stamp_ms))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(theme::dpx(0.))
                            .text_size(theme::dpx(13.))
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(record.tool_name.clone()),
                    );
                if let Some(profile) = &record.profile {
                    row = row.child(ui::badge(
                        format!("模板·{profile}"),
                        theme::accent_text(),
                        theme::accent_alpha(0x29),
                    ));
                }
                timeline = timeline.child(row);
            }
        }
        page.child(timeline)
    }
}
