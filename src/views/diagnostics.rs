use gpui::prelude::*;
use gpui::{Context, Div, div, rgba};

use crate::app::{ToolboxApp, ToastKind};
use crate::format::format_number;
use crate::theme;
use crate::ui::{self, eid};

/// 一行「标签 + 值」
fn info_row(label: &str, value: String) -> Div {
    div()
        .flex()
        .items_start()
        .gap(theme::dpx(12.))
        .py(theme::dpx(7.))
        .border_b_1()
        .border_color(theme::overlay(0x0d))
        .child(
            div()
                .flex_none()
                .w(theme::dpx(110.))
                .text_size(theme::dpx(12.))
                .text_color(theme::text3())
                .child(label.to_string()),
        )
        .child(
            div()
                .flex_1()
                .min_w(theme::dpx(0.))
                .font_family(theme::MONO_FAMILY)
                .text_size(theme::dpx(11.5))
                .text_color(theme::text2())
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
                .child(value),
        )
}

impl ToolboxApp {
    pub(crate) fn render_diagnostics_page(&self, cx: &mut Context<Self>) -> Div {
        let duplicate_groups = self.duplicate_groups();
        let duplicate_count = duplicate_groups
            .iter()
            .map(|group| group.len())
            .sum::<usize>();
        let missing: Vec<_> = self
            .tools
            .iter()
            .filter(|tool| !tool.exists)
            .cloned()
            .collect();

        let mut page = div().flex().flex_col().w_full();

        // 顶部概况
        page = page.child(
            div()
                .flex()
                .gap(theme::dpx(16.))
                .mb(theme::dpx(22.))
                .child(ui::stat_card(
                    "📦",
                    "工具总数",
                    format_number(self.tools.len() as u64),
                    ui::Tone::Accent,
                ))
                .child(ui::stat_card(
                    "⚠",
                    "缺失文件",
                    format_number(missing.len() as u64),
                    ui::Tone::Warning,
                ))
                .child(ui::stat_card(
                    "🔁",
                    "重复分组",
                    format_number(duplicate_groups.len() as u64),
                    ui::Tone::Violet,
                ))
                .child(ui::stat_card(
                    "🔗",
                    "重复工具",
                    format_number(duplicate_count as u64),
                    ui::Tone::Success,
                )),
        );

        // 重复分组
        let mut dup_panel = ui::panel()
            .mb(theme::dpx(16.))
            .child(ui::panel_title(
                "🔁",
                "重复工具",
                Some(if duplicate_groups.is_empty() {
                    "未发现重复".to_string()
                } else {
                    format!("{} 组", duplicate_groups.len())
                }),
            ));
        if duplicate_groups.is_empty() {
            dup_panel = dup_panel.child(ui::muted("没有多个工具指向同一个可执行文件。"));
        } else {
            for group in &duplicate_groups {
                let path = group
                    .first()
                    .map(|tool| tool.exe_path.clone())
                    .unwrap_or_default();
                let mut block = div()
                    .flex()
                    .flex_col()
                    .gap(theme::dpx(4.))
                    .py(theme::dpx(10.))
                    .border_b_1()
                    .border_color(theme::overlay(0x0d))
                    .child(
                        div()
                            .font_family(theme::MONO_FAMILY)
                            .text_size(theme::dpx(11.))
                            .text_color(theme::text3())
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(path),
                    );
                for tool in group {
                    block = block.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(theme::dpx(8.))
                            .child(div().flex_1().min_w(theme::dpx(0.)).child(format!(
                                "{} {}",
                                if tool.icon.is_empty() { "📦" } else { tool.icon.as_str() },
                                tool.name
                            )))
                            .child(ui::badge(
                                tool.category.clone(),
                                theme::text2(),
                                theme::overlay(0x12),
                            )),
                    );
                }
                dup_panel = dup_panel.child(block);
            }
        }
        page = page.child(dup_panel);

        // 缺失文件
        let mut missing_panel = ui::panel()
            .mb(theme::dpx(16.))
            .child(ui::panel_title(
                "⚠",
                "失效路径",
                Some(if missing.is_empty() {
                    "全部就绪".to_string()
                } else {
                    format!("{} 个缺失", missing.len())
                }),
            ));
        if missing.is_empty() {
            missing_panel = missing_panel.child(ui::muted("所有工具的可执行文件都能正常定位。"));
        } else {
            for tool in &missing {
                let relocate_id = tool.id.clone();
                missing_panel = missing_panel.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(theme::dpx(12.))
                        .py(theme::dpx(9.))
                        .border_b_1()
                        .border_color(theme::overlay(0x0d))
                        .child(ui::tool_icon(tool, 30., 15., 8.))
                        .child(
                            div()
                                .flex_1()
                                .min_w(theme::dpx(0.))
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .text_size(theme::dpx(13.))
                                        .whitespace_nowrap()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .child(tool.name.clone()),
                                )
                                .child(
                                    div()
                                        .font_family(theme::MONO_FAMILY)
                                        .text_size(theme::dpx(11.))
                                        .text_color(theme::text3())
                                        .whitespace_nowrap()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .child(tool.exe_path.clone()),
                                ),
                        )
                        .child(
                            ui::btn_sm(ui::btn_ghost(eid("diag", &format!("fix-{relocate_id}")), "🔗 重新定位"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.on_relocate(&relocate_id, cx);
                                })),
                        ),
                );
            }
        }
        page = page.child(missing_panel);

        // 运行环境
        let mut env_panel = ui::panel()
            .mb(theme::dpx(16.))
            .child(ui::panel_title(
                "🖥",
                "运行环境",
                Some(format!("v{}", env!("CARGO_PKG_VERSION"))),
            ));
        let data_path = crate::store::resolve_data_file();
        env_panel = env_panel
            .child(info_row(
                "系统",
                format!(
                    "{} · {}",
                    std::env::consts::OS,
                    std::env::consts::ARCH
                ),
            ))
            .child(info_row(
                "程序路径",
                std::env::current_exe()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|_| "—".to_string()),
            ))
            .child(info_row("数据文件", data_path.to_string_lossy().to_string()))
            .child(info_row(
                "设置文件",
                crate::settings::file().to_string_lossy().to_string(),
            ))
            .child(info_row(
                "自动备份",
                crate::store::backups_dir().to_string_lossy().to_string(),
            ))
            .child(info_row(
                "图标缓存",
                crate::service::icons_dir().to_string_lossy().to_string(),
            ))
            .child(info_row(
                "备份数量",
                format!("{} 份", crate::store::list_backups().len()),
            ));
        page = page.child(env_panel);

        // 一键体检：提示用户有多少需要处理
        let issues = duplicate_groups.len() + missing.len();
        if issues > 0 {
            page = page.child(
                div()
                    .flex()
                    .items_center()
                    .gap(theme::dpx(10.))
                    .px(theme::dpx(16.))
                    .py(theme::dpx(12.))
                    .rounded(theme::dpx(10.))
                    .bg(rgba(0xfbbf2414))
                    .border_1()
                    .border_color(rgba(0xfbbf2440))
                    .text_size(theme::dpx(12.5))
                    .text_color(theme::warning())
                    .child("🧹".to_string())
                    .child(format!(
                        "体检发现 {} 处可优化项：{} 组重复、{} 个缺失文件。",
                        issues,
                        duplicate_groups.len(),
                        missing.len()
                    ))
                    .child(div().flex_1())
                    .child(
                        ui::btn_sm(ui::btn_ghost(eid("diag", "toast"), "复制诊断信息")).on_click(
                            cx.listener(|this, _, _, cx| this.copy_diagnostics(cx)),
                        ),
                    ),
            );
        }

        page
    }

    /// 把诊断信息复制到剪贴板（便于反馈问题）
    pub(crate) fn copy_diagnostics(&mut self, cx: &mut Context<Self>) {
        let mut lines = Vec::new();
        lines.push(format!("mzxtoolbox v{}", env!("CARGO_PKG_VERSION")));
        lines.push(format!("系统: {} · {}", std::env::consts::OS, std::env::consts::ARCH));
        lines.push(format!(
            "程序路径: {}",
            std::env::current_exe()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default()
        ));
        lines.push(format!(
            "数据文件: {}",
            crate::store::resolve_data_file().to_string_lossy()
        ));
        lines.push(format!("工具总数: {}", self.tools.len()));
        let groups = self.duplicate_groups();
        lines.push(format!("重复分组: {}", groups.len()));
        for (idx, group) in groups.iter().enumerate() {
            let names = group
                .iter()
                .map(|tool| tool.name.clone())
                .collect::<Vec<_>>()
                .join("、");
            lines.push(format!("  重复 {idx}: {names}"));
        }
        let missing = self
            .tools
            .iter()
            .filter(|tool| !tool.exists)
            .map(|tool| tool.name.clone())
            .collect::<Vec<_>>();
        lines.push(format!("缺失文件: {}", missing.len()));
        for name in &missing {
            lines.push(format!("  - {name}"));
        }
        let text = lines.join("\n");
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.clone()));
        self.toast(ToastKind::Success, "诊断信息已复制到剪贴板", cx);
    }
}
