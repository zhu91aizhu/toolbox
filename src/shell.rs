//! 主线程事件总线：托盘点击、快速面板动作、单实例激活都汇总到这里处理。

use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};

use gpui::{AnyWindowHandle, App, Entity, Global};

use crate::app::{PageId, ToolboxApp};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellEvent {
    /// 唤起主窗口
    ShowMain,
    /// 打开设置页
    OpenSettings,
    /// 呼出快速启动面板
    QuickPanel,
    /// 导出全部数据
    ExportData,
    /// 在资源管理器中打开数据目录
    OpenDataDir,
    /// 切换开机自启
    ToggleAutostart,
    /// 退出应用
    Quit,
}

struct Shell {
    tx: Sender<ShellEvent>,
    rx: Mutex<Receiver<ShellEvent>>,
    main_window: Mutex<Option<AnyWindowHandle>>,
    main_view: Mutex<Option<Entity<ToolboxApp>>>,
    pending_page: Mutex<Option<PageId>>,
}

impl Global for Shell {}

pub fn install(cx: &mut App) -> Sender<ShellEvent> {
    let (tx, rx) = channel();
    cx.set_global(Shell {
        tx: tx.clone(),
        rx: Mutex::new(rx),
        main_window: Mutex::new(None),
        main_view: Mutex::new(None),
        pending_page: Mutex::new(None),
    });
    tx
}

pub fn send(cx: &App, event: ShellEvent) {
    if let Some(shell) = cx.try_global::<Shell>() {
        let _ = shell.tx.send(event);
    }
}

pub fn drain(cx: &App) -> Vec<ShellEvent> {
    let Some(shell) = cx.try_global::<Shell>() else {
        return Vec::new();
    };
    let Ok(rx) = shell.rx.lock() else {
        return Vec::new();
    };
    let mut events = Vec::new();
    while let Ok(event) = rx.try_recv() {
        events.push(event);
    }
    events
}

pub fn set_main(cx: &App, window: Option<AnyWindowHandle>, view: Option<Entity<ToolboxApp>>) {
    if let Some(shell) = cx.try_global::<Shell>() {
        if let Ok(mut slot) = shell.main_window.lock() {
            *slot = window;
        }
        if let Ok(mut slot) = shell.main_view.lock() {
            *slot = view;
        }
    }
}

pub fn main_window(cx: &App) -> Option<AnyWindowHandle> {
    cx.try_global::<Shell>()
        .and_then(|shell| shell.main_window.lock().ok().and_then(|slot| *slot))
}

pub fn main_view(cx: &App) -> Option<Entity<ToolboxApp>> {
    cx.try_global::<Shell>()
        .and_then(|shell| shell.main_view.lock().ok().and_then(|slot| slot.clone()))
}

/// 新窗口打开后应落在哪一页（主窗口已关闭时供 ToolboxApp::new 消费）
pub fn set_pending_page(cx: &App, page: PageId) {
    if let Some(shell) = cx.try_global::<Shell>() {
        if let Ok(mut slot) = shell.pending_page.lock() {
            *slot = Some(page);
        }
    }
}

pub fn take_pending_page(cx: &App) -> Option<PageId> {
    cx.try_global::<Shell>().and_then(|shell| {
        shell
            .pending_page
            .lock()
            .ok()
            .and_then(|mut slot| slot.take())
    })
}
