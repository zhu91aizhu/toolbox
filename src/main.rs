// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod autostart;
mod format;
mod hotkey;
mod instance;
mod model;
mod service;
mod settings;
mod shell;
mod store;
mod text_input;
mod theme;
mod tray;
mod ui;
mod views;
mod winmeta;

use std::sync::Arc;
use std::time::Duration;

use gpui::{
    App, AppContext, AsyncApp, Bounds, QuitMode, TaskExt, TitlebarOptions, WindowBounds,
    WindowOptions, px, size,
};
use gpui_platform::application;

use app::{PageId, ToastKind, ToolboxApp};
use shell::ShellEvent;
use store::AppState;

/// 事件轮询间隔：兼顾响应速度与空闲开销
const TICK: Duration = Duration::from_millis(80);

fn main() {
    // 已有实例在运行：通知它浮到前台，本进程直接退出
    if instance::already_running() {
        instance::signal_existing();
        return;
    }

    application()
        .with_quit_mode(QuitMode::Explicit)
        .run(|cx: &mut App| {
            cx.bind_keys(text_input::bindings());

            let saved = settings::load();
            settings::apply_theme(&saved);
            let autostart_flag = settings::install(cx, saved.clone());
            // 便携版被挪到别的目录后，顺手刷新注册表里的启动路径
            if saved.autostart {
                let _ = autostart::set_enabled(true);
            }

            // 数据层在主窗口与快速启动面板之间共享
            let repo = Arc::new(AppState::load());
            let events = shell::install(cx);
            tray::install(events, autostart_flag);
            hotkey::install(cx, repo.clone(), settings::preset(&saved.hotkey).spec);

            open_main_window(cx, &repo);
            spawn_event_loop(cx, repo.clone());
            cx.activate(true);
        });
}

fn open_main_window(cx: &mut App, repo: &Arc<AppState>) {
    let bounds = Bounds::centered(None, size(px(1280.), px(820.)), cx);
    let repo = repo.clone();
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
        move |window, cx| {
            // 关闭到托盘：窗口可以关，但进程继续常驻；关掉该选项则关闭即退出
            window.on_window_should_close(cx, |_window, cx| {
                shell::set_main(cx, None, None);
                if !settings::snapshot(cx).close_to_tray {
                    cx.quit();
                }
                true
            });
            let view = cx.new(|cx| ToolboxApp::new(repo, window, cx));
            shell::set_main(cx, Some(window.window_handle()), Some(view.clone()));
            view
        },
    )
    .detach_and_log_err(cx);
}

/// 80ms 一次消费：单实例唤醒请求 + 托盘/面板投递的动作
fn spawn_event_loop(cx: &mut App, repo: Arc<AppState>) {
    cx.spawn(async move |cx: &mut AsyncApp| {
        loop {
            cx.background_executor().timer(TICK).await;
            cx.update(|cx| {
                let mut events = Vec::new();
                if instance::activation_requested() {
                    events.push(ShellEvent::ShowMain);
                }
                events.extend(shell::drain(cx));
                for event in events {
                    handle_event(cx, &repo, event);
                }
            });
        }
    })
    .detach();
}

fn handle_event(cx: &mut App, repo: &Arc<AppState>, event: ShellEvent) {
    match event {
        ShellEvent::ShowMain => show_main(cx, repo, None),
        ShellEvent::OpenSettings => show_main(cx, repo, Some(PageId::Settings)),
        ShellEvent::QuickPanel => hotkey::toggle_panel(cx, repo),
        ShellEvent::ExportData => {
            show_main(cx, repo, Some(PageId::Settings));
            if let Some(view) = shell::main_view(cx) {
                let _ = view.update(cx, |this, cx| this.export_data(cx));
            }
        }
        ShellEvent::OpenDataDir => {
            if let Err(message) = service::open_data_dir() {
                notify(cx, ToastKind::Error, message);
            }
        }
        ShellEvent::ToggleAutostart => {
            match settings::update(cx, |settings| settings.autostart = !settings.autostart) {
                Ok(settings) => {
                    let text = if settings.autostart {
                        "已开启开机自启"
                    } else {
                        "已关闭开机自启"
                    };
                    notify(cx, ToastKind::Info, text.to_string());
                }
                Err(message) => notify(cx, ToastKind::Error, message),
            }
        }
        ShellEvent::Quit => cx.quit(),
    }
}

/// 主窗口还活着就切前台，否则按需重建
fn show_main(cx: &mut App, repo: &Arc<AppState>, page: Option<PageId>) {
    if let Some(handle) = shell::main_window(cx) {
        if handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
        {
            if let Some(page) = page {
                if let Some(view) = shell::main_view(cx) {
                    let _ = view.update(cx, |this, cx| {
                        this.page = page;
                        cx.notify();
                    });
                }
            }
            cx.activate(true);
            return;
        }
        shell::set_main(cx, None, None);
    }

    if let Some(page) = page {
        shell::set_pending_page(cx, page);
    }
    open_main_window(cx, repo);
    cx.activate(true);
}

fn notify(cx: &mut App, kind: ToastKind, text: String) {
    if let Some(view) = shell::main_view(cx) {
        let _ = view.update(cx, |this, cx| this.toast(kind, text, cx));
    }
}
