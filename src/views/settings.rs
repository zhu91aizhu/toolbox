use gpui::prelude::*;
use gpui::{Context, Div, IntoElement, div, rgba};

use crate::app::{ToastKind, ToolboxApp};
use crate::format::{date_time, format_number};
use crate::settings;
use crate::theme;
use crate::ui::{self, eid};

fn settings_row(name: &str, desc: &str, action: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .gap(theme::dpx(16.))
        .py(theme::dpx(16.))
        .border_b_1()
        .border_color(theme::overlay(0x0d))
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
                        .child(name.to_string()),
                )
                .child(
                    div()
                        .text_size(theme::dpx(12.))
                        .text_color(theme::text3())
                        .child(desc.to_string()),
                ),
        )
        .child(action)
}

fn switch(id: gpui::ElementId, on: bool) -> gpui::Stateful<Div> {
    ui::btn_ghost(
        id,
        if on {
            "已开启 · 点击关闭"
        } else {
            "已关闭 · 点击开启"
        },
    )
}

impl ToolboxApp {
    /// 切换全局热键：先注册新热键，成功后再落盘
    pub(crate) fn change_hotkey(&mut self, id: &str, cx: &mut Context<Self>) {
        let preset = settings::preset(id);
        if settings::snapshot(&**cx).hotkey == preset.id {
            return;
        }
        match crate::hotkey::rebind(&**cx, preset.spec) {
            Ok(()) => {
                match settings::update(&**cx, |settings| settings.hotkey = preset.id.to_string()) {
                    Ok(_) => self.toast(
                        ToastKind::Success,
                        format!("全局快捷键已切换为 {}", preset.label),
                        cx,
                    ),
                    Err(message) => self.toast(ToastKind::Error, message, cx),
                }
            }
            Err(message) => self.toast(ToastKind::Error, message, cx),
        }
    }

    pub(crate) fn toggle_close_to_tray(&mut self, cx: &mut Context<Self>) {
        match settings::update(&**cx, |settings| {
            settings.close_to_tray = !settings.close_to_tray
        }) {
            Ok(settings) => {
                let text = if settings.close_to_tray {
                    "关闭窗口后将驻留托盘"
                } else {
                    "关闭窗口将直接退出程序"
                };
                self.toast(ToastKind::Info, text, cx);
            }
            Err(message) => self.toast(ToastKind::Error, message, cx),
        }
    }

    pub(crate) fn toggle_autostart(&mut self, cx: &mut Context<Self>) {
        match settings::update(&**cx, |settings| settings.autostart = !settings.autostart) {
            Ok(settings) => {
                let text = if settings.autostart {
                    "已开启开机自启"
                } else {
                    "已关闭开机自启"
                };
                self.toast(ToastKind::Success, text, cx);
            }
            Err(message) => self.toast(ToastKind::Error, message, cx),
        }
    }

    pub(crate) fn set_theme(&mut self, mode: &str, cx: &mut Context<Self>) {
        match settings::update(&**cx, |settings| settings.theme = mode.to_string()) {
            Ok(updated) => {
                settings::apply_theme(&updated);
                self.toast(
                    ToastKind::Success,
                    if mode == "light" {
                        "已切换为亮色主题"
                    } else {
                        "已切换为暗色主题"
                    },
                    cx,
                );
                cx.notify();
            }
            Err(message) => self.toast(ToastKind::Error, message, cx),
        }
    }

    pub(crate) fn set_accent(&mut self, id: &str, cx: &mut Context<Self>) {
        let label = crate::theme::accent_preset(id).label;
        match settings::update(&**cx, |settings| settings.accent = id.to_string()) {
            Ok(updated) => {
                settings::apply_theme(&updated);
                self.toast(ToastKind::Success, format!("强调色已切换为「{label}」"), cx);
                cx.notify();
            }
            Err(message) => self.toast(ToastKind::Error, message, cx),
        }
    }

    pub(crate) fn set_density(&mut self, id: &str, cx: &mut Context<Self>) {
        match settings::update(&**cx, |settings| settings.density = id.to_string()) {
            Ok(updated) => {
                settings::apply_theme(&updated);
                self.toast(ToastKind::Success, format!("界面密度已切换为「{id}」"), cx);
                cx.notify();
            }
            Err(message) => self.toast(ToastKind::Error, message, cx),
        }
    }

    pub(crate) fn render_settings_page(&self, cx: &mut Context<Self>) -> Div {
        let mut page = div().flex().flex_col().w_full();

        page = page.child(
            ui::panel()
                .mb(theme::dpx(16.))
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
                    "导出 CSV",
                    "将全部工具导出为 CSV 表格，可用 Excel 打开查看。",
                    ui::btn_ghost(eid("settings", "export-csv"), "⬇ 导出 CSV")
                        .on_click(cx.listener(|this, _, _, cx| this.export_csv(cx))),
                ))
                .child(settings_row(
                    "导入数据（合并）",
                    "从备份文件恢复工具记录，相同 ID 的记录会自动跳过，不会覆盖现有数据。",
                    ui::btn_ghost(eid("settings", "import"), "⬆ 导入 JSON")
                        .on_click(cx.listener(|this, _, _, cx| this.import_data(cx))),
                ))
                .child(settings_row(
                    "导入数据（覆盖）",
                    "用所选文件完全替换当前记录，覆盖前会自动备份现有数据。",
                    ui::btn_ghost(eid("settings", "import-replace"), "⬆ 覆盖导入")
                        .on_click(cx.listener(|this, _, _, cx| this.import_data_replace(cx))),
                )),
        );

        let backups = crate::store::list_backups();
        let mut backup_panel = ui::panel()
            .mb(theme::dpx(16.))
            .child(ui::panel_title(
                "🗂",
                "自动备份",
                Some(format!("已保留 {} 份 · 最多 10 份", backups.len())),
            ))
            .child(
                div()
                    .text_size(theme::dpx(12.))
                    .text_color(theme::text3())
                    .mb(theme::dpx(6.))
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
                        .gap(theme::dpx(12.))
                        .py(theme::dpx(10.))
                        .border_b_1()
                        .border_color(theme::overlay(0x0d))
                        .child(
                            div()
                                .flex_1()
                                .min_w(theme::dpx(0.))
                                .font_family(theme::MONO_FAMILY)
                                .text_size(theme::dpx(11.5))
                                .text_color(theme::text3())
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(entry.name.clone()),
                        )
                        .child(
                            div()
                                .text_size(theme::dpx(12.))
                                .text_color(theme::text3())
                                .child(date_time(Some(entry.stamp_ms))),
                        )
                        .child(
                            div()
                                .text_size(theme::dpx(12.))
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
                .mb(theme::dpx(16.))
                .child(ui::panel_title(
                    "ℹ",
                    "数据文件",
                    Some(format!(
                        "当前 {} 条记录",
                        format_number(self.tools.len() as u64)
                    )),
                ))
                .child(
                    div()
                        .w_full()
                        .px(theme::dpx(10.))
                        .py(theme::dpx(6.))
                        .rounded(theme::dpx(8.))
                        .border_1()
                        .border_color(theme::border())
                        .bg(theme::inset())
                        .font_family(theme::MONO_FAMILY)
                        .text_size(theme::dpx(11.5))
                        .text_color(theme::text3())
                        .child(self.data_path.clone()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(theme::dpx(12.))
                        .mt(theme::dpx(10.))
                        .child(
                            div()
                                .text_size(theme::dpx(12.))
                                .text_color(theme::text3())
                                .child("数据以 JSON 明文存储，可直接用文本编辑器查看或编辑。"),
                        )
                        .child(
                            ui::btn_sm(ui::btn_ghost(eid("settings", "data-dir"), "📂 打开目录"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Err(message) = crate::service::open_data_dir() {
                                        this.toast(ToastKind::Error, message, cx);
                                    }
                                })),
                        ),
                ),
        );

        let current = settings::snapshot(&**cx);

        // 外观：主题 / 强调色 / 密度
        let mut theme_chips = div().flex().items_center().gap(theme::dpx(6.));
        for (mode, label) in [("dark", "🌙 暗色"), ("light", "☀ 亮色")] {
            let active = current.theme == mode;
            let id = mode;
            theme_chips = theme_chips.child(
                ui::chip(eid("theme", mode), label.into(), None, active)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_theme(id, cx))),
            );
        }

        let mut accent_dots = div().flex().items_center().gap(theme::dpx(8.));
        for preset in crate::theme::ACCENTS {
            let active = current.accent == preset.id;
            let id = preset.id;
            accent_dots = accent_dots.child(
                div()
                    .id(eid("accent", preset.id))
                    .flex_none()
                    .w(theme::dpx(26.))
                    .h(theme::dpx(26.))
                    .rounded(theme::dpx(999.))
                    .bg(gpui::rgb(preset.color))
                    .border_1()
                    .border_color(if active {
                        theme::text()
                    } else {
                        theme::border_strong()
                    })
                    .when(active, |element| element.border_2())
                    .cursor_pointer()
                    .hover(|style| style.opacity(0.85))
                    .on_click(cx.listener(move |this, _, _, cx| this.set_accent(id, cx))),
            );
        }

        let mut density_chips = div().flex().items_center().gap(theme::dpx(6.));
        for (_, label, _) in crate::theme::DENSITIES {
            let active = current.density == label;
            let id = label;
            density_chips = density_chips.child(
                ui::chip(eid("density", label), label.into(), None, active)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_density(id, cx))),
            );
        }

        page = page.child(
            ui::panel()
                .mb(theme::dpx(16.))
                .child(ui::panel_title(
                    "🎨",
                    "外观",
                    Some("主题、强调色与界面密度".to_string()),
                ))
                .child(settings_row(
                    "主题模式",
                    "在暗色与亮色界面之间切换，所有页面即时生效。",
                    theme_chips,
                ))
                .child(settings_row(
                    "强调色",
                    "用于选中态、按钮渐变与品牌标识，点击色点即时切换。",
                    accent_dots,
                ))
                .child(settings_row(
                    "界面密度",
                    "同时缩放字体与间距，紧凑模式可在屏幕有限时容纳更多内容。",
                    density_chips,
                )),
        );


        let mut hotkey_chips = div().flex().items_center().gap(theme::dpx(6.));
        for preset in settings::presets() {
            let active = preset.id == current.hotkey;
            let id = preset.id;
            hotkey_chips = hotkey_chips.child(
                ui::chip(eid("hotkey", preset.id), preset.label.into(), None, active)
                    .on_click(cx.listener(move |this, _, _, cx| this.change_hotkey(id, cx))),
            );
        }

        page = page.child(
            ui::panel()
                .mb(theme::dpx(16.))
                .child(ui::panel_title(
                    "⚡",
                    "快捷启动与系统集成",
                    Some("全局热键、托盘与开机自启".to_string()),
                ))
                .child(settings_row(
                    "全局快捷键",
                    "任意程序下按下即可呼出快速启动面板：输入名称或拼音首字母检索，↑↓ 选择，Enter 启动，Esc 或点击面板外关闭。",
                    hotkey_chips,
                ))
                .child(settings_row(
                    "关闭到托盘",
                    "开启后关闭主窗口只是收起界面，程序继续在托盘常驻，可用托盘图标或快捷键重新唤起。",
                    switch(eid("settings", "tray"), current.close_to_tray)
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_close_to_tray(cx))),
                ))
                .child(settings_row(
                    "开机自启",
                    "登录 Windows 后自动在后台启动并驻留托盘，不会弹出主窗口。",
                    switch(eid("settings", "autostart"), current.autostart)
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_autostart(cx))),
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
                    div()
                        .flex()
                        .items_center()
                        .gap(theme::dpx(8.))
                        .child(ui::badge("GPUI", theme::accent_text(), theme::accent_alpha(0x29)))
                        .child(
                            ui::btn_ghost(eid("settings", "quit"), "⏻ 退出应用").on_click(
                                cx.listener(|_, _, _, cx| {
                                    crate::shell::send(&**cx, crate::shell::ShellEvent::Quit)
                                }),
                            ),
                        ),
                )),
        )
    }
}
