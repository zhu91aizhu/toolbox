// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod format;
mod hotkey;
mod instance;
mod model;
mod service;
mod store;
mod text_input;
mod theme;
mod ui;
mod views;
mod winmeta;

use std::sync::Arc;

use gpui::{
    App, AppContext, Bounds, QuitMode, TaskExt, TitlebarOptions, WindowBounds, WindowOptions, px,
    size,
};
use gpui_platform::application;

use app::ToolboxApp;
use store::AppState;

fn main() {
    // 已有实例在运行：把它的窗口唤到前台，本进程直接退出
    if instance::focus_existing() {
        return;
    }

    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            cx.bind_keys(text_input::bindings());

            // 数据层在主窗口与快速启动面板之间共享
            let repo = Arc::new(AppState::load());

            let bounds = Bounds::centered(None, size(px(1280.), px(820.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some(instance::MAIN_WINDOW_TITLE.into()),
                        ..Default::default()
                    }),
                    window_min_size: Some(size(px(1024.), px(680.))),
                    app_id: Some("mzxtoolbox".to_string()),
                    ..Default::default()
                },
                {
                    let repo = repo.clone();
                    move |window, cx| cx.new(|cx| ToolboxApp::new(repo, window, cx))
                },
            )
            .detach_and_log_err(cx);

            hotkey::install(cx, repo);
            cx.activate(true);
        });
}
