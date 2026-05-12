pub mod commands;
pub mod models;
pub mod services;

use commands::config::{
    get_services_config_path, load_services_config, open_services_config_file, save_services_config,
};
use commands::runtime::{execute_command, refresh_service_statuses};
use services::config::ensure_config_file;

#[tauri::command]
fn ping() -> String {
    "pong from Service Control Center".to_string()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            ensure_config_file(app.handle()).map_err(|error| {
                eprintln!("{error}");
                Box::<dyn std::error::Error>::from(error)
            })?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ping,
            get_services_config_path,
            open_services_config_file,
            load_services_config,
            save_services_config,
            execute_command,
            refresh_service_statuses
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
