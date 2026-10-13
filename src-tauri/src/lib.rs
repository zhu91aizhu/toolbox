// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod commands;
mod model;
mod store;

use tauri::Manager;

use store::AppState;

/// 便携模式：优先使用 exe 同目录下的 data/，不可写时回退到用户配置目录
fn resolve_data_file(app: &tauri::App) -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    let config_file = app.path().app_config_dir()?.join("tools.json");
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let portable_dir = dir.join("data");
            let portable_file = portable_dir.join("tools.json");
            if std::fs::create_dir_all(&portable_dir).is_ok() {
                // 迁移旧位置数据
                if !portable_file.exists() && config_file.exists() {
                    let _ = std::fs::copy(&config_file, &portable_file);
                }
                return Ok(portable_file);
            }
        }
    }
    Ok(config_file)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_file = resolve_data_file(app)?;
            app.manage(AppState::load(data_file));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::load_overview,
            commands::list_tools,
            commands::add_tool,
            commands::update_tool,
            commands::delete_tool,
            commands::toggle_favorite,
            commands::launch_tool,
            commands::reveal_tool,
            commands::get_stats,
            commands::export_data,
            commands::import_data,
            commands::data_file_path,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
