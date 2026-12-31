use gpui::prelude::*;
use gpui::{AnyElement, Context, Div, Entity, KeyDownEvent, div, px, rgba};

use crate::app::{ProfileFormState, ToolboxApp};
use crate::text_input::TextInput;
use crate::theme;
use crate::ui::{self, eid};

const ICON_PRESETS: [&str; 20] = [
    "🧰", "📦", "🛠️", "🧪", "🎨", "🧩", "💾", "🔍", "📝", "🌐", "⚙️", "🎮", "🎵", "🎬", "📊", "🗜️",
    "🖥️", "🔒", "🚀", "📚",
];

fn field(label: &str, required: bool, input: Entity<TextInput>) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.))
        .gap(px(7.))
        .child(ui::field_label(label, required))
        .child(input)
}

/// 一行启动模板编辑：名称 + 参数 + 工作目录
fn profile_row(index: usize, profile: &ProfileFormState, cx: &mut Context<ToolboxApp>) -> Div {
    let key = index.to_string();
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .p(px(10.))
        .rounded(px(10.))
        .border_1()
        .border_color(theme::border())
        .bg(rgba(0xffffff08))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(div().flex_1().min_w(px(0.)).child(profile.name.clone()))
                .child(
                    ui::icon_btn_danger(eid("profile-del", &key), "✕").on_click(
                        cx.listener(move |this, _, _, cx| this.remove_profile(index, cx)),
                    ),
                ),
        )
        .child(
            div()
                .flex()
                .gap(px(8.))
                .child(div().flex_1().min_w(px(0.)).child(profile.args.clone()))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(profile.working_dir.clone()),
                ),
        )
}

fn error_box(message: String) -> Div {
    div()
        .px(px(12.))
        .py(px(9.))
        .rounded(px(8.))
        .bg(rgba(0xf871711a))
        .border_1()
        .border_color(rgba(0xf8717140))
        .text_color(theme::danger())
        .text_size(px(12.))
        .child(message)
}

fn icon_picker(selected: &str, cx: &mut Context<ToolboxApp>) -> Div {
    let mut row = div().flex().flex_wrap().gap(px(7.));
    for emoji in ICON_PRESETS {
        let active = selected == emoji;
        row = row.child(
            div()
                .id(eid("icon", emoji))
                .flex_none()
                .w(px(34.))
                .h(px(34.))
                .rounded(px(9.))
                .border_1()
                .border_color(if active {
                    rgba(0x6366f1b3)
                } else {
                    theme::border()
                })
                .when(active, |element| element.bg(rgba(0x6366f12e)))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(16.))
                .cursor_pointer()
                .hover(|style| style.border_color(theme::border_strong()))
                .child(emoji.to_string())
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(form) = &mut this.form {
                        form.icon = emoji.to_string();
                    }
                    cx.notify();
                })),
        );
    }
    row
}

impl ToolboxApp {
    pub(crate) fn render_form_modal(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(form) = &self.form else {
            return div().into_any_element();
        };
        let editing = form.editing_id.is_some();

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
                    .child(if editing {
                        "编辑工具".to_string()
                    } else {
                        "添加便携软件".to_string()
                    }),
            )
            .child(div().flex_1())
            .child(
                ui::icon_btn(eid("form", "close"), "✕")
                    .on_click(cx.listener(|this, _, _, cx| this.close_form(cx))),
            );

        let body = div()
            .id("form-body")
            .flex()
            .flex_col()
            .gap(px(15.))
            .p(px(24.))
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .children(form.error.clone().map(error_box))
            .child(
                div()
                    .flex()
                    .gap(px(15.))
                    .child(field("工具名称", true, form.name.clone()))
                    .child(field("别名（可选）", false, form.alias.clone()))
                    .child(field("分类", false, form.category.clone())),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(7.))
                    .child(ui::field_label("可执行文件路径", true))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(div().flex_1().min_w(px(0.)).child(form.exe_path.clone()))
                            .child(
                                ui::btn_ghost(eid("form", "browse"), "📁 浏览").on_click(
                                    cx.listener(|this, _, _, cx| this.pick_executable(cx)),
                                ),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(15.))
                    .child(field("启动参数（可选）", false, form.args.clone()))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .gap(px(7.))
                            .child(ui::field_label("工作目录（可选）", false))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(px(0.))
                                            .child(form.working_dir.clone()),
                                    )
                                    .child(ui::btn_ghost(eid("form", "workdir"), "📁").on_click(
                                        cx.listener(|this, _, _, cx| this.pick_working_dir(cx)),
                                    )),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(15.))
                    .child(field("版本", false, form.version.clone()))
                    .child(field("标签（逗号分隔）", false, form.tags.clone())),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(9.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(ui::field_label("启动模板（可选）", false))
                            .child(ui::muted("每套模板可带不同参数与工作目录"))
                            .child(div().flex_1())
                            .child(
                                ui::btn_ghost(eid("form", "add-profile"), "＋ 添加模板")
                                    .on_click(cx.listener(|this, _, _, cx| this.add_profile(cx))),
                            ),
                    )
                    .children(
                        form.profiles
                            .iter()
                            .enumerate()
                            .map(|(index, profile)| profile_row(index, profile, cx)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(7.))
                    .child(ui::field_label("图标", false))
                    .child(icon_picker(&form.icon, cx)),
            )
            .child(field("描述", false, form.description.clone()))
            .child(
                ui::toggle_row(eid("form", "favorite"), "★", "加入收藏", form.favorite).on_click(
                    cx.listener(|this, _, _, cx| {
                        if let Some(form) = &mut this.form {
                            form.favorite = !form.favorite;
                        }
                        cx.notify();
                    }),
                ),
            )
            .child(
                ui::toggle_row(
                    eid("form", "admin"),
                    "🛡",
                    "以管理员身份运行（每次启动弹出 UAC 确认）",
                    form.run_as_admin,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(form) = &mut this.form {
                        form.run_as_admin = !form.run_as_admin;
                    }
                    cx.notify();
                })),
            );

        let footer = div()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(10.))
            .px(px(24.))
            .py(px(18.))
            .border_t_1()
            .border_color(theme::border())
            .child(
                ui::btn_ghost(eid("form", "cancel"), "取消")
                    .on_click(cx.listener(|this, _, _, cx| this.close_form(cx))),
            )
            .child(
                ui::btn_primary(
                    eid("form", "save"),
                    if editing {
                        "保存修改"
                    } else {
                        "添加工具"
                    },
                )
                .on_click(cx.listener(|this, _, _, cx| this.submit_form(cx))),
            );

        div()
            .id("form-overlay")
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .bg(rgba(0x05080ead))
            .flex()
            .items_center()
            .justify_center()
            .occlude()
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                if event.keystroke.key == "escape" {
                    this.close_form(cx);
                } else if event.keystroke.key == "enter" {
                    this.submit_form(cx);
                }
            }))
            .child(
                div()
                    .id("form-card")
                    .flex()
                    .flex_col()
                    .w(px(580.))
                    .max_h(px(700.))
                    .rounded(px(18.))
                    .bg(theme::modal_bg())
                    .border_1()
                    .border_color(theme::border_strong())
                    .shadow_lg()
                    .child(head)
                    .child(body)
                    .child(footer),
            )
            .into_any_element()
    }
}
