// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod format;
mod model;
mod service;
mod store;
mod text_input;
mod theme;
mod ui;
mod views;
mod winmeta;

use gpui::{
    App, AppContext, Bounds, QuitMode, TaskExt, TitlebarOptions, WindowBounds, WindowOptions, px,
    size,
};
use gpui_platform::application;

use app::ToolboxApp;

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            cx.bind_keys(text_input::bindings());

            let bounds = Bounds::centered(None, size(px(1280.), px(820.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("mzxtoolbox · 便携工具箱".into()),
                        ..Default::default()
                    }),
                    window_min_size: Some(size(px(1024.), px(680.))),
                    app_id: Some("mzxtoolbox".to_string()),
                    ..Default::default()
                },
                |window, cx| cx.new(|cx| ToolboxApp::new(window, cx)),
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
