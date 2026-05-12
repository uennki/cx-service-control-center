use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use tauri::{AppHandle, Manager};

use crate::models::{
    default_config_help, default_services_config, ServiceConfig, ServicesConfigFile,
};

const CONFIG_FILE_NAME: &str = "services.json";

pub fn config_file_path(app: &AppHandle) -> Result<PathBuf, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("无法解析应用数据目录：{error}"))?;

    Ok(app_data_dir.join(CONFIG_FILE_NAME))
}

pub fn ensure_config_file(app: &AppHandle) -> Result<PathBuf, String> {
    let path = config_file_path(app)?;
    ensure_config_file_at(&path)?;

    Ok(path)
}

pub fn load_config(app: &AppHandle) -> Result<ServicesConfigFile, String> {
    let path = ensure_config_file(app)?;
    load_config_from_path(&path)
}

pub fn save_config(
    app: &AppHandle,
    config: ServicesConfigFile,
) -> Result<ServicesConfigFile, String> {
    let path = config_file_path(app)?;
    save_config_to_path(&path, config)
}

fn ensure_config_file_at(path: &Path) -> Result<(), String> {
    if !path.exists() {
        write_config_file(path, &default_services_config())?;
    }

    Ok(())
}

fn load_config_from_path(path: &Path) -> Result<ServicesConfigFile, String> {
    ensure_config_file_at(path)?;

    let raw = fs::read_to_string(&path)
        .map_err(|error| format!("读取配置文件失败：{}，路径：{}", error, path.display()))?;

    let config: ServicesConfigFile = serde_json::from_str(&raw).map_err(|error| {
        format!(
            "配置文件 JSON 格式错误：{}，路径：{}",
            error,
            path.display()
        )
    })?;
    let normalized_config = normalize_config(config);

    validate_config(&normalized_config)?;

    if serde_json::to_value(&normalized_config).ok() != serde_json::from_str(&raw).ok() {
        write_config_file(&path, &normalized_config)?;
    }

    Ok(normalized_config)
}

fn save_config_to_path(
    path: &Path,
    config: ServicesConfigFile,
) -> Result<ServicesConfigFile, String> {
    let normalized_config = normalize_config(config);

    validate_config(&normalized_config)?;
    write_config_file(path, &normalized_config)?;

    Ok(normalized_config)
}

fn write_config_file(path: &Path, config: &ServicesConfigFile) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("创建配置目录失败：{}，路径：{}", error, parent.display()))?;
    }

    let content =
        serde_json::to_string_pretty(config).map_err(|error| format!("序列化配置失败：{error}"))?;

    fs::write(path, format!("{content}\n"))
        .map_err(|error| format!("写入配置文件失败：{}，路径：{}", error, path.display()))
}

fn normalize_config(mut config: ServicesConfigFile) -> ServicesConfigFile {
    let default_config = default_services_config();

    if config.schema_version == 0 {
        config.schema_version = default_config.schema_version;
    }

    if config.config_help.notice.is_empty() || config.config_help.fields.is_empty() {
        config.config_help = default_config_help();
    }

    if config.services.is_empty() {
        config.services = default_config.services;
        return config;
    }

    let mut known_ids = HashSet::new();
    config.services = config
        .services
        .into_iter()
        .map(|service| {
            known_ids.insert(service.id.clone());
            let default_service = default_config
                .services
                .iter()
                .find(|candidate| candidate.id == service.id)
                .cloned();

            match default_service {
                Some(default_service) => backfill_service(service, &default_service),
                None => service,
            }
        })
        .collect();

    config.services.extend(
        default_config
            .services
            .into_iter()
            .filter(|service| !known_ids.contains(&service.id)),
    );

    config
}

fn backfill_service(mut service: ServiceConfig, default_service: &ServiceConfig) -> ServiceConfig {
    if service.name.trim().is_empty() {
        service.name = default_service.name.clone();
    }
    if service.display_order == 0 {
        service.display_order = default_service.display_order;
    }
    if service.host.trim().is_empty() {
        service.host = default_service.host.clone();
    }
    if service.port == 0 {
        service.port = default_service.port;
    }
    if service.process_keyword.trim().is_empty() {
        service.process_keyword = default_service.process_keyword.clone();
    }
    if service.timeout_seconds == 0 {
        service.timeout_seconds = default_service.timeout_seconds;
    }
    if service.start_command.trim().is_empty() {
        service.start_command = default_service.start_command.clone();
    }
    if service.stop_command.trim().is_empty() {
        service.stop_command = default_service.stop_command.clone();
    }
    if service.restart_command.trim().is_empty() {
        service.restart_command = default_service.restart_command.clone();
    }
    service
}

fn validate_config(config: &ServicesConfigFile) -> Result<(), String> {
    if config.schema_version == 0 {
        return Err("配置校验失败：schemaVersion 必须大于 0".to_string());
    }

    if config.services.is_empty() {
        return Err("配置校验失败：services 不能为空".to_string());
    }

    let mut ids = HashSet::new();

    for service in &config.services {
        validate_service(service)?;

        if !ids.insert(service.id.clone()) {
            return Err(format!("配置校验失败：服务 id `{}` 重复", service.id));
        }
    }

    Ok(())
}

fn validate_service(service: &ServiceConfig) -> Result<(), String> {
    if service.id.trim().is_empty() {
        return Err("配置校验失败：服务 id 不能为空".to_string());
    }
    if service.name.trim().is_empty() {
        return Err(format!(
            "配置校验失败：服务 `{}` 的 name 不能为空",
            service.id
        ));
    }
    if service.host.trim().is_empty() {
        return Err(format!(
            "配置校验失败：服务 `{}` 的 host 不能为空",
            service.id
        ));
    }
    if service.port == 0 {
        return Err(format!(
            "配置校验失败：服务 `{}` 的 port 必须大于 0",
            service.id
        ));
    }
    if service.process_keyword.trim().is_empty() {
        return Err(format!(
            "配置校验失败：服务 `{}` 的 processKeyword 不能为空",
            service.id
        ));
    }
    if service.timeout_seconds == 0 {
        return Err(format!(
            "配置校验失败：服务 `{}` 的 timeoutSeconds 必须大于 0",
            service.id
        ));
    }
    if service.start_command.trim().is_empty() {
        return Err(format!(
            "配置校验失败：服务 `{}` 的 startCommand 不能为空",
            service.id
        ));
    }
    if service.stop_command.trim().is_empty() {
        return Err(format!(
            "配置校验失败：服务 `{}` 的 stopCommand 不能为空",
            service.id
        ));
    }
    if service.restart_command.trim().is_empty() {
        return Err(format!(
            "配置校验失败：服务 `{}` 的 restartCommand 不能为空",
            service.id
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    use super::*;

    fn temp_config_path(name: &str) -> PathBuf {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after unix epoch")
            .as_nanos();

        std::env::temp_dir()
            .join("service-control-center-tests")
            .join(format!("{name}-{now}"))
            .join(CONFIG_FILE_NAME)
    }

    #[test]
    fn creates_default_config_file() {
        let path = temp_config_path("creates-default");

        let config = load_config_from_path(&path).expect("default config should be created");

        assert!(path.exists());
        assert_eq!(config.schema_version, 1);
        assert_eq!(config.services.len(), 4);

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn saves_and_reloads_config_changes() {
        let path = temp_config_path("saves-reloads");
        let mut config = default_services_config();

        config.services[2].name = "Local MySQL".to_string();
        save_config_to_path(&path, config).expect("config should save");

        let reloaded = load_config_from_path(&path).expect("config should reload");
        assert_eq!(reloaded.services[2].name, "Local MySQL");

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn backfills_missing_known_service_fields() {
        let path = temp_config_path("backfills");
        fs::create_dir_all(path.parent().unwrap()).expect("test dir should be created");
        fs::write(
            &path,
            r#"{
              "schemaVersion": 1,
              "services": [
                {
                  "id": "mysql",
                  "name": "Custom MySQL"
                }
              ]
            }"#,
        )
        .expect("partial config should be written");

        let config = load_config_from_path(&path).expect("partial config should backfill");
        let mysql = config
            .services
            .iter()
            .find(|service| service.id == "mysql")
            .expect("mysql should exist");

        assert_eq!(mysql.name, "Custom MySQL");
        assert_eq!(mysql.port, 3306);
        assert_eq!(mysql.process_keyword, "mysqld");
        assert!(mysql.log_path.is_empty());

        let nginx = config
            .services
            .iter()
            .find(|service| service.id == "nginx")
            .expect("new default nginx service should be appended");
        assert_eq!(nginx.port, 80);
        assert_eq!(nginx.process_keyword, "nginx");

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn invalid_config_returns_clear_error() {
        let path = temp_config_path("invalid");
        fs::create_dir_all(path.parent().unwrap()).expect("test dir should be created");
        fs::write(&path, "{ invalid json").expect("invalid config should be written");

        let error = load_config_from_path(&path).expect_err("invalid json should fail");
        assert!(error.contains("配置文件 JSON 格式错误"));

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn invalid_service_fields_return_clear_error() {
        let path = temp_config_path("invalid-service");
        let config = ServicesConfigFile {
            schema_version: 1,
            config_help: default_config_help(),
            services: vec![ServiceConfig {
                id: "custom".to_string(),
                name: "Custom".to_string(),
                display_order: 1,
                host: "127.0.0.1".to_string(),
                port: 1234,
                process_keyword: "custom-process".to_string(),
                status_check_mode: crate::models::StatusCheckMode::ProcessAndPort,
                timeout_seconds: 1,
                working_directory: "/tmp".to_string(),
                start_command: String::new(),
                stop_command: "true".to_string(),
                restart_command: "true".to_string(),
                log_path: "/tmp/custom.log".to_string(),
                auto_scroll: true,
            }],
        };

        let error = save_config_to_path(&path, config).expect_err("invalid service should fail");
        assert!(error.contains("startCommand 不能为空"));

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}
