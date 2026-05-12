use std::process::Command;

use tauri::AppHandle;

use crate::{
    models::ServicesConfigFile,
    services::config::{config_file_path, load_config, save_config},
};

#[tauri::command]
pub fn get_services_config_path(app: AppHandle) -> Result<String, String> {
    Ok(config_file_path(&app)?.display().to_string())
}

#[tauri::command]
pub fn open_services_config_file(app: AppHandle) -> Result<(), String> {
    load_config(&app)?;
    let path = config_file_path(&app)?;

    #[cfg(target_os = "macos")]
    let output = Command::new("open").arg("-t").arg(&path).output();

    #[cfg(target_os = "windows")]
    let output = Command::new("cmd")
        .args(["/C", "start", ""])
        .arg(&path)
        .output();

    #[cfg(all(unix, not(target_os = "macos")))]
    let output = Command::new("xdg-open").arg(&path).output();

    let output =
        output.map_err(|error| format!("打开配置文件失败：{}，路径：{}", error, path.display()))?;

    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(format!(
            "打开配置文件失败：{}，路径：{}",
            if stderr.is_empty() {
                "系统打开命令执行失败".to_string()
            } else {
                stderr
            },
            path.display()
        ))
    }
}

#[tauri::command]
pub fn load_services_config(app: AppHandle) -> Result<ServicesConfigFile, String> {
    load_config(&app)
}

#[tauri::command]
pub fn save_services_config(
    app: AppHandle,
    config: ServicesConfigFile,
) -> Result<ServicesConfigFile, String> {
    save_config(&app, config)
}
