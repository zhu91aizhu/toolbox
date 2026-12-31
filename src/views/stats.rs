use gpui::prelude::*;
use gpui::{Context, Div, Rgba, div, rgba};

use crate::app::ToolboxApp;
use crate::format::{format_number, format_size, relative_time};
use crate::theme;
use crate::ui::{self, Tone, eid};

fn header_cell(text: &str, width: Option<f32>) -> Div {
    let cell = div()
        .text_size(theme::dpx(11.5))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme::text3())
        .whitespace_nowrap();
    let cell = match width {
        Some(width) => cell.flex_none().w(theme::dpx(width)),
        None => cell.flex_1().min_w(theme::dpx(120.)),
    };
    cell.child(text.to_string())
}

fn body_cell(text: String, width: Option<f32>, color: Rgba, bold: bool) -> Div {
    let cell = div()
        .text_size(theme::dpx(12.5))
        .text_color(color)
        .whitespace_nowrap()
        .overflow_hidden()
        .text_ellipsis();
    let cell = match width {
        Some(width) => cell.flex_none().w(theme::dpx(width)),
        None => cell.flex_1().min_w(theme::dpx(120.)),
    };
    let cell = if bold {
        cell.font_weight(gpui::FontWeight::SEMIBOLD)
    } else {
        cell
    };
    cell.child(text)
}

impl ToolboxApp {
    pub(crate) fn render_stats_page(&self, _cx: &mut Context<Self>) -> Div {
        let Some(stats) = self.stats.clone() else {
            return div().p(theme::dpx(40.)).child(ui::muted("正在加载数据…"));
        };

        let average = if stats.total_tools > 0 {
            stats.total_launches as f64 / stats.total_tools as f64
        } else {
            0.0
        };
        let max_launches = stats
            .top_tools
            .iter()
            .map(|tool| tool.launch_count)
            .max()
            .unwrap_or(1)
            .max(1);

        let mut page = div().flex().flex_col().w_full().child(
            div()
                .flex()
                .gap(theme::dpx(16.))
                .mb(theme::dpx(22.))
                .child(ui::stat_card(
                    "⚡",
                    "累计启动",
                    format_number(stats.total_launches),
                    Tone::Violet,
                ))
                .child(ui::stat_card(
                    "📈",
                    "平均启动次数",
                    format!("{average:.1}"),
                    Tone::Accent,
                ))
                .child(ui::stat_card(
                    "📦",
                    "分类数量",
                    format_number(stats.category_stats.len() as u64),
                    Tone::Success,
                ))
                .child(ui::stat_card(
                    "⚠",
                    "缺失文件",
                    format_number(stats.missing_count as u64),
                    Tone::Warning,
                )),
        );

        let mut ranking = ui::panel().flex_1().min_w(theme::dpx(0.)).child(ui::panel_title(
            "⚡",
            "启动次数排行",
            Some(format!("Top {}", stats.top_tools.len())),
        ));
        if stats.top_tools.is_empty() {
            ranking = ranking.child(ui::muted("暂无启动记录，统计数据会随着使用逐渐累积。"));
        } else {
            for (index, tool) in stats.top_tools.iter().enumerate() {
                let rank_color = if index == 0 {
                    theme::warning()
                } else {
                    theme::text3()
                };
                let rank_bg = if index == 0 {
                    rgba(0xfbbf242e)
                } else {
                    theme::overlay(0x10)
                };
                let name = div()
                    .flex()
                    .items_center()
                    .gap(theme::dpx(9.))
                    .child(
                        div()
                            .flex_none()
                            .w(theme::dpx(24.))
                            .h(theme::dpx(24.))
                            .rounded(theme::dpx(8.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(rank_bg)
                            .text_color(rank_color)
                            .text_size(theme::dpx(11.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child((index + 1).to_string()),
                    )
                    .child(format!(
                        "{} {}",
                        if tool.icon.is_empty() {
                            "📦"
                        } else {
                            tool.icon.as_str()
                        },
                        tool.name
                    ));
                ranking = ranking.child(ui::bar_row(
                    name,
                    format!(
                        "{} 次 · {}",
                        format_number(tool.launch_count),
                        relative_time(tool.last_launched_at)
                    ),
                    tool.launch_count as f32 / max_launches as f32,
                    theme::category_gradient(&tool.category),
                ));
            }
        }

        let mut composition = ui::panel().flex_1().min_w(theme::dpx(0.)).child(ui::panel_title(
            "📈",
            "分类构成",
            Some("按数量占比".to_string()),
        ));
        for category in &stats.category_stats {
            let percent = if stats.total_tools > 0 {
                category.count as f32 / stats.total_tools as f32
            } else {
                0.0
            };
            composition = composition.child(ui::bar_row(
                category.category.clone(),
                format!(
                    "{} 个 · {:.0}% · 启动 {} 次",
                    category.count,
                    percent * 100.0,
                    format_number(category.launches)
                ),
                percent,
                theme::category_gradient(&category.category),
            ));
        }

        page = page.child(
            div()
                .flex()
                .gap(theme::dpx(16.))
                .mb(theme::dpx(22.))
                .child(ranking)
                .child(composition),
        );

        let mut table = ui::panel().child(ui::panel_title(
            "📦",
            "数据明细",
            Some(format!("共 {} 条记录", self.tools.len())),
        ));
        table = table.child(
            div()
                .flex()
                .items_center()
                .gap(theme::dpx(12.))
                .pb(theme::dpx(8.))
                .border_b_1()
                .border_color(theme::border())
                .child(header_cell("名称", None))
                .child(header_cell("分类", Some(96.)))
                .child(header_cell("版本", Some(70.)))
                .child(header_cell("大小", Some(80.)))
                .child(header_cell("启动次数", Some(84.)))
                .child(header_cell("最近启动", Some(100.)))
                .child(header_cell("添加时间", Some(110.)))
                .child(header_cell("状态", Some(64.))),
        );
        for tool in &self.tools {
            let status = if tool.exists {
                ui::badge("就绪", theme::success(), rgba(0x34d39922))
            } else {
                ui::badge("缺失", theme::danger(), rgba(0xf8717126))
            };
            table = table.child(
                div()
                    .id(eid("row", &tool.id))
                    .flex()
                    .items_center()
                    .gap(theme::dpx(12.))
                    .py(theme::dpx(9.))
                    .border_b_1()
                    .border_color(theme::overlay(0x0d))
                    .hover(|style| style.bg(theme::overlay(0x08)))
                    .child(body_cell(
                        format!(
                            "{} {}",
                            if tool.icon.is_empty() {
                                "📦"
                            } else {
                                tool.icon.as_str()
                            },
                            tool.name
                        ),
                        None,
                        theme::text(),
                        true,
                    ))
                    .child(body_cell(
                        tool.category.clone(),
                        Some(96.),
                        theme::text2(),
                        false,
                    ))
                    .child(body_cell(
                        if tool.version.is_empty() {
                            "—".to_string()
                        } else {
                            format!("v{}", tool.version)
                        },
                        Some(70.),
                        theme::text2(),
                        false,
                    ))
                    .child(body_cell(
                        format_size(tool.size_mb),
                        Some(80.),
                        theme::text2(),
                        false,
                    ))
                    .child(body_cell(
                        format_number(tool.launch_count),
                        Some(84.),
                        theme::text2(),
                        false,
                    ))
                    .child(body_cell(
                        relative_time(tool.last_launched_at),
                        Some(100.),
                        theme::text3(),
                        false,
                    ))
                    .child(body_cell(
                        relative_time(Some(tool.created_at)),
                        Some(110.),
                        theme::text3(),
                        false,
                    ))
                    .child(div().flex_none().w(theme::dpx(64.)).child(status)),
            );
        }

        page.child(table)
    }
}
