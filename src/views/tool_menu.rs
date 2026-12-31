use gpui::prelude::*;
use gpui::{AnyElement, Context, Div, ElementId, MouseButton, Stateful, Window, div, rgba};

use crate::app::ToolboxApp;
use crate::service::LaunchSpec;
use crate::theme;
use crate::ui::eid;

/// 菜单一行：图标 + 文案，按下即执行动作（浮层随后关闭）
fn menu_item(
    id: ElementId,
    glyph: &str,
    label: String,
    danger: bool,
    cx: &mut Context<ToolboxApp>,
    action: impl Fn(&mut ToolboxApp, &mut Window, &mut Context<ToolboxApp>) + 'static,
) -> Stateful<Div> {
    let item = div()
        .id(id)
        .flex()
        .items_center()
        .gap(theme::dpx(9.))
        .px(theme::dpx(10.))
        .py(theme::dpx(7.))
        .rounded(theme::dpx(7.))
        .text_size(theme::dpx(12.5))
        .text_color(if danger {
            theme::danger()
        } else {
            theme::text2()
        })
        .cursor_pointer()
        .child(
            div()
                .flex_none()
                .w(theme::dpx(16.))
                .text_size(theme::dpx(12.))
                .child(glyph.to_string()),
        )
        .child(
            div()
                .flex_1()
                .min_w(theme::dpx(0.))
                .whitespace_nowrap()
                .child(label),
        )
        .hover(move |style| {
            if danger {
                style.bg(rgba(0xf8717126)).text_color(theme::danger())
            } else {
                style.bg(theme::overlay(0x14)).text_color(theme::text())
            }
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, window, cx| {
                action(this, window, cx);
                this.menu = None;
                cx.notify();
            }),
        );
    item
}

fn divider() -> Div {
    div().h(theme::dpx(1.)).my(theme::dpx(4.)).mx(theme::dpx(4.)).bg(theme::border())
}

impl ToolboxApp {
    pub(crate) fn render_tool_menu(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(menu) = &self.menu else {
            return div().into_any_element();
        };
        let Some(tool) = self
            .tools
            .iter()
            .find(|tool| tool.id == menu.tool_id)
            .cloned()
        else {
            return div().into_any_element();
        };

        const WIDTH: f32 = 216.;
        // 行高 30 + 边距，行数：启动/管理员 +（模板）+ 编辑/打开位置/复制/删除 + 两条分隔
        let rows = 6 + tool.profiles.len();
        let height = 12. + 30. * rows as f32;

        let viewport = window.viewport_size();
        let mut x = f32::from(menu.position.x) + 2.;
        let mut y = f32::from(menu.position.y) + 2.;
        if x + WIDTH + 8. > f32::from(viewport.width) {
            x = f32::from(viewport.width) - WIDTH - 8.;
        }
        if y + height + 8. > f32::from(viewport.height) {
            y = f32::from(viewport.height) - height - 8.;
        }
        let x = theme::dpx(x.max(8.));
        let y = theme::dpx(y.max(8.));

        let launch_id = tool.id.clone();
        let admin_id = tool.id.clone();

        let mut card = div()
            .id("tool-menu-card")
            .flex()
            .flex_col()
            .gap(theme::dpx(1.))
            .w(theme::dpx(WIDTH))
            .p(theme::dpx(6.))
            .rounded(theme::dpx(12.))
            .bg(theme::modal_bg())
            .border_1()
            .border_color(theme::border_strong())
            .shadow_lg()
            .occlude()
            .child(menu_item(
                eid("menu", "launch"),
                "▶",
                "启动".to_string(),
                false,
                cx,
                move |this, _, cx| this.on_launch(&launch_id, cx),
            ))
            .child(menu_item(
                eid("menu", "admin"),
                "🛡",
                "以管理员身份启动".to_string(),
                false,
                cx,
                move |this, _, cx| {
                    this.launch_tool(
                        &admin_id,
                        LaunchSpec {
                            force_admin: true,
                            ..Default::default()
                        },
                        cx,
                    )
                },
            ));

        if !tool.profiles.is_empty() {
            card = card.child(divider());
            for (index, profile) in tool.profiles.iter().enumerate() {
                card = card.child(menu_item(
                    eid("menu", &format!("profile-{index}")),
                    "⚙",
                    format!("用「{}」启动", profile.name),
                    false,
                    cx,
                    move |this, _, cx| this.menu_launch(Some(index), false, cx),
                ));
            }
        }

        card = card
            .child(divider())
            .child(menu_item(
                eid("menu", "edit"),
                "✏",
                "编辑".to_string(),
                false,
                cx,
                move |this, window, cx| this.menu_edit(window, cx),
            ))
            .child(menu_item(
                eid("menu", "reveal"),
                "📁",
                "打开所在位置".to_string(),
                false,
                cx,
                move |this, _, cx| this.menu_reveal(cx),
            ))
            .child(menu_item(
                eid("menu", "copy"),
                "📋",
                "复制路径".to_string(),
                false,
                cx,
                move |this, _, cx| this.menu_copy_path(cx),
            ))
            .child(divider())
            .child(menu_item(
                eid("menu", "delete"),
                "🗑",
                "删除记录".to_string(),
                true,
                cx,
                move |this, _, cx| this.menu_delete(cx),
            ));

        div()
            .id("tool-menu-overlay")
            .absolute()
            .top(theme::dpx(0.))
            .left(theme::dpx(0.))
            .size_full()
            .child(
                div()
                    .id("tool-menu-backdrop")
                    .absolute()
                    .top(theme::dpx(0.))
                    .left(theme::dpx(0.))
                    .size_full()
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| this.close_menu(cx)),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, _, _, cx| this.close_menu(cx)),
                    ),
            )
            .child(div().absolute().left(x).top(y).child(card))
            .into_any_element()
    }
}
