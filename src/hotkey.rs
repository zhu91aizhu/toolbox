//! 全局热键（可在设置页切换）与快速启动面板的窗口管理。

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use gpui::{
    AnyWindowHandle, App, AppContext, AsyncApp, Bounds, Global, TaskExt,
    WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, px, size,
};

use crate::store::AppState;
use crate::views::quick_panel::QuickPanel;

const PANEL_WIDTH: f32 = 760.0;
const PANEL_HEIGHT: f32 = 470.0;
/// 连按热键时防止面板窗口还没创建完就重复开窗
const OPEN_THROTTLE: Duration = Duration::from_millis(400);

/// 全局热键状态；持有 manager 保证热键在整个应用生命周期内有效
pub struct QuickLaunch {
    manager: GlobalHotKeyManager,
    /// 当前生效的热键（注册失败时为 None）
    current: Mutex<Option<HotKey>>,
    /// 面板窗口句柄，用于再次按热键时收起面板
    panel: Arc<Mutex<Option<AnyWindowHandle>>>,
    /// 最近一次请求打开面板的时间
    opening: Arc<Mutex<Option<Instant>>>,
}

impl Global for QuickLaunch {}

/// 注册热键，后台轮询热键事件并切换面板显隐
pub fn install(cx: &mut App, repo: Arc<AppState>, spec: &str) {
    let manager = match GlobalHotKeyManager::new() {
        Ok(manager) => manager,
        Err(_) => return,
    };
    let mut current = None;
    if let Ok(hotkey) = spec.parse::<HotKey>() {
        if manager.register(hotkey).is_ok() {
            current = Some(hotkey);
        }
    }

    let panel = Arc::new(Mutex::new(None));
    cx.set_global(QuickLaunch {
        manager,
        current: Mutex::new(current),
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
                cx.update(|cx| toggle_panel(cx, &repo));
            }
        }
    })
    .detach();
}

/// 切换全局热键；新热键被占用时回滚到原来的组合
pub fn rebind(cx: &App, spec: &str) -> Result<(), String> {
    let parsed = spec
        .parse::<HotKey>()
        .map_err(|_| format!("无法识别的快捷键：{spec}"))?;
    let Some(state) = cx.try_global::<QuickLaunch>() else {
        return Err("全局热键服务未启动".to_string());
    };
    let mut slot = state
        .current
        .lock()
        .map_err(|_| "热键状态不可用".to_string())?;
    let previous = *slot;
    if previous == Some(parsed) {
        return Ok(());
    }
    if let Some(old) = previous {
        let _ = state.manager.unregister(old);
    }
    match state.manager.register(parsed) {
        Ok(()) => {
            *slot = Some(parsed);
            Ok(())
        }
        Err(_) => {
            if let Some(old) = previous {
                let _ = state.manager.register(old);
            }
            Err("该快捷键已被其它程序占用，换一个试试".to_string())
        }
    }
}

/// 面板已打开则收起，否则在屏幕中央弹出
pub fn toggle_panel(cx: &mut App, repo: &Arc<AppState>) {
    let (panel, opening) = {
        let Some(state) = cx.try_global::<QuickLaunch>() else {
            return;
        };
        (state.panel.clone(), state.opening.clone())
    };

    let existing = panel.lock().ok().and_then(|slot| *slot);
    if let Some(handle) = existing {
        if handle
            .update(cx, |_, window, _| window.remove_window())
            .is_ok()
        {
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
