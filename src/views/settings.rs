use gpui::prelude::*;
use gpui::{Context, Div, IntoElement, div, px, rgba};

use crate::app::ToolboxApp;
use crate::format::{date_time, format_number};
use crate::theme;
use crate::ui::{self, eid};

fn settings_row(name: &str, desc: &str, action: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(16.))
        .py(px(16.))
        .border_b_1()
        .border_color(rgba(0xffffff0d))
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
                        .child(name.to_string()),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(theme::text3())
                        .child(desc.to_string()),
                ),
        )
        .child(action)
}

impl ToolboxApp {
    pub(crate) fn render_settings_page(&self, cx: &mut Context<Self>) -> Div {
        let mut page = div().flex().flex_col().w_full();

        page = page.child(
            ui::panel()
                .mb(px(16.))
                .child(ui::panel_title(
                    "⬇",
                    "数据管理",
                    Some("全部数据保存在本机，不联网".to_string()),
                ))
                .child(settings_row(
                    "导出数据",
                    "将全部工具信息备份为 JSON 文件，便于迁移或存档。",
                    ui::btn_ghost(eid("settings", "export"), "⬇ 导出 JSON")
                        .on_click(cx.listener(|this, _, _, cx| this.export_data(cx))),
                ))
                .child(settings_row(
                    "导入数据",
                    "从备份文件恢复工具记录，相同 ID 的记录会自动跳过，不会覆盖现有数据。",
                    ui::btn_ghost(eid("settings", "import"), "⬆ 导入 JSON")
                        .on_click(cx.listener(|this, _, _, cx| this.import_data(cx))),
                )),
        );

        let backups = crate::store::list_backups();
        let mut backup_panel = ui::panel()
            .mb(px(16.))
            .child(ui::panel_title(
                "🗂",
                "自动备份",
                Some(format!("已保留 {} 份 · 最多 10 份", backups.len())),
            ))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme::text3())
                    .mb(px(6.))
                    .child(format!(
                        "每次写入数据前自动快照到 {}，5 分钟内最多一份；恢复前也会先备份当前数据。",
                        crate::store::backups_dir().to_string_lossy()
                    )),
            );
        if backups.is_empty() {
            backup_panel =
                backup_panel.child(ui::muted("还没有备份，修改任意一条数据后会自动生成。"));
        } else {
            for entry in &backups {
                let path = entry.path.clone();
                backup_panel = backup_panel.child(
                    div()
                        .id(eid("backup", &entry.name))
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .py(px(10.))
                        .border_b_1()
                        .border_color(rgba(0xffffff0d))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .font_family(theme::MONO_FAMILY)
                                .text_size(px(11.5))
                                .text_color(theme::text3())
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(entry.name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(theme::text3())
                                .child(date_time(Some(entry.stamp_ms))),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(theme::text3())
                                .child(format!("{:.1} KB", entry.size_kb)),
                        )
                        .child(
                            ui::btn_sm(ui::btn_ghost(eid("restore", &entry.name), "恢复"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.restore_backup(path.clone(), cx)
                                })),
                        ),
                );
            }
        }
        page = page.child(backup_panel);

        page = page.child(
            ui::panel()
                .mb(px(16.))
                .child(ui::panel_title(
                    "ℹ",
                    "数据文件",
                    Some(format!("当前 {} 条记录", format_number(self.tools.len() as u64))),
                ))
                .child(
                    div()
                        .w_full()
                        .px(px(10.))
                        .py(px(6.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(theme::border())
                        .bg(rgba(0x00000040))
                        .font_family(theme::MONO_FAMILY)
                        .text_size(px(11.5))
                        .text_color(theme::text3())
                        .child(self.data_path.clone()),
                )
                .child(
                    div()
                        .mt(px(10.))
                        .text_size(px(12.))
                        .text_color(theme::text3())
                        .child("数据以 JSON 明文存储，可直接用文本编辑器查看或编辑（编辑后需重启应用生效）。"),
                ),
        );

        page = page.child(
            ui::panel()
                .mb(px(16.))
                .child(ui::panel_title(
                    "⚡",
                    "快捷启动",
                    Some("随时召唤的搜索面板".to_string()),
                ))
                .child(settings_row(
                    "全局快捷键",
                    "在任意程序中按下即可呼出快速启动面板：输入名称或拼音首字母检索，↑↓ 选择，Enter 启动，Esc 或点击面板外关闭。",
                    ui::badge("Alt + Space", theme::accent_text(), rgba(0x6366f129)),
                ))
                .child(settings_row(
                    "单实例运行",
                    "重复打开程序不会再起第二个进程，而是把已运行的窗口切到前台。",
                    ui::badge("已启用", theme::success(), rgba(0x34d39922)),
                )),
        );

        page.child(
            ui::panel()
                .child(ui::panel_title("ℹ", "关于", None))
                .child(settings_row(
                    "mzxtoolbox 便携工具箱",
                    "版本 1.0.0 · GPUI + Rust · 本地优先的便携软件管理器",
                    ui::badge("GPUI", theme::accent_text(), rgba(0x6366f129)),
                )),
        )
    }
}
