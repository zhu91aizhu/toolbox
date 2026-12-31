//! 全局热键（Alt + Space）与快速启动面板的窗口管理。

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use gpui::{
    AnyWindowHandle, App, AppContext, AsyncApp, Bounds, Global, TaskExt, WindowBackgroundAppearance,
    WindowBounds, WindowKind, WindowOptions, px, size,
};

use crate::store::AppState;
use crate::views::quick_panel::QuickPanel;

const PANEL_WIDTH: f32 = 760.0;
const PANEL_HEIGHT: f32 = 470.0;
/// 连按热键时防止面板窗口还没创建完就重复开窗
const OPEN_THROTTLE: Duration = Duration::from_millis(400);

/// 全局热键状态；持有 manager 保证热键在整个应用生命周期内有效
pub struct QuickLaunch {
    _manager: GlobalHotKeyManager,
    _hotkey: HotKey,
    /// 面板窗口句柄，用于再次按热键时收起面板
    panel: Arc<Mutex<Option<AnyWindowHandle>>>,
    /// 最近一次请求打开面板的时间
    opening: Arc<Mutex<Option<Instant>>>,
}

impl Global for QuickLaunch {}

/// 注册 Alt + Space，后台轮询热键事件并切换面板显隐
pub fn install(cx: &mut App, repo: Arc<AppState>) {
    let manager = match GlobalHotKeyManager::new() {
        Ok(manager) => manager,
        Err(_) => return,
    };
    let hotkey = HotKey::new(Some(Modifiers::ALT), Code::Space);
    if manager.register(hotkey).is_err() {
        return;
    }

    let panel = Arc::new(Mutex::new(None));
    cx.set_global(QuickLaunch {
        _manager: manager,
        _hotkey: hotkey,
        panel: panel.clone(),
        opening: Arc::new(Mutex::new(None)),
    });

    cx.spawn(async move |cx: &mut AsyncApp| {
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(80))
                .await;
            let mut pressed = false;
            while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
                if event.state == HotKeyState::Pressed {
                    pressed = true;
                }
            }
            if pressed {
                cx.update(|cx| toggle(cx, &repo));
            }
        }
    })
    .detach();
}

/// 面板已打开则收起，否则在屏幕中央弹出
fn toggle(cx: &mut App, repo: &Arc<AppState>) {
    let (panel, opening) = {
        let Some(state) = cx.try_global::<QuickLaunch>() else {
            return;
        };
        (state.panel.clone(), state.opening.clone())
    };

    let existing = panel.lock().ok().and_then(|slot| *slot);
    if let Some(handle) = existing {
        if handle.update(cx, |_, window, _| window.remove_window()).is_ok() {
            return;
        }
        // 句柄已失效（面板被 Esc / 失焦关掉了）
        if let Ok(mut slot) = panel.lock() {
            *slot = None;
        }
    }

    let throttled = opening
        .lock()
        .ok()
        .and_then(|guard| *guard)
        .map(|at| at.elapsed() < OPEN_THROTTLE)
        .unwrap_or(false);
    if throttled {
        return;
    }
    if let Ok(mut guard) = opening.lock() {
        *guard = Some(Instant::now());
    }

    let bounds = Bounds::centered(None, size(px(PANEL_WIDTH), px(PANEL_HEIGHT)), cx);
    let repo = repo.clone();
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            focus: true,
            show: true,
            kind: WindowKind::PopUp,
            is_resizable: false,
            is_minimizable: false,
            window_min_size: Some(size(px(PANEL_WIDTH), px(PANEL_HEIGHT))),
            // 无边框浮层：透明合成，避免窗口客户区外的未绘制区域露出白边
            window_background: WindowBackgroundAppearance::Transparent,
            app_id: Some("mzxtoolbox".to_string()),
            ..Default::default()
        },
        move |window, cx| {
            let view = cx.new(|cx| QuickPanel::new(repo, panel, window, cx));
            window.activate_window();
            view
        },
    )
    .detach_and_log_err(cx);
}
