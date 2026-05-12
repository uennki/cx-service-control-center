use tauri::AppHandle;

use crate::{
    models::{CommandResult, ExecuteCommandRequest, ServiceStatusSnapshot},
    services::{
        command::execute_shell_command, config::load_config, status::refresh_all_service_statuses,
    },
};

#[tauri::command]
pub fn execute_command(request: ExecuteCommandRequest) -> CommandResult {
    execute_shell_command(request)
}

#[tauri::command]
pub fn refresh_service_statuses(app: AppHandle) -> Result<Vec<ServiceStatusSnapshot>, String> {
    let config = load_config(&app)?;

    Ok(refresh_all_service_statuses(&config.services))
}
