use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceStatus {
    Running,
    Stopped,
    Error,
    Checking,
}

impl Default for ServiceStatus {
    fn default() -> Self {
        Self::Checking
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusCheckMode {
    ProcessAndPort,
}

impl Default for StatusCheckMode {
    fn default() -> Self {
        Self::ProcessAndPort
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationType {
    Refresh,
    Start,
    Stop,
    Restart,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationResult {
    Success,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceConfig {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub display_order: u32,
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default)]
    pub process_keyword: String,
    #[serde(default)]
    pub status_check_mode: StatusCheckMode,
    #[serde(default)]
    pub timeout_seconds: u64,
    #[serde(default)]
    pub working_directory: String,
    #[serde(default)]
    pub start_command: String,
    #[serde(default)]
    pub stop_command: String,
    #[serde(default)]
    pub restart_command: String,
    #[serde(default)]
    pub log_path: String,
    #[serde(default)]
    pub auto_scroll: bool,
}

impl Default for ServiceConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            display_order: 0,
            host: String::new(),
            port: 0,
            process_keyword: String::new(),
            status_check_mode: StatusCheckMode::ProcessAndPort,
            timeout_seconds: 0,
            working_directory: String::new(),
            start_command: String::new(),
            stop_command: String::new(),
            restart_command: String::new(),
            log_path: String::new(),
            auto_scroll: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigFieldHelp {
    pub field: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigHelp {
    pub notice: Vec<String>,
    pub fields: Vec<ConfigFieldHelp>,
    pub example_template: ServiceConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServicesConfigFile {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    #[serde(default = "default_config_help")]
    pub config_help: ConfigHelp,
    #[serde(default)]
    pub services: Vec<ServiceConfig>,
}

fn default_schema_version() -> u32 {
    1
}

pub fn default_config_help() -> ConfigHelp {
    ConfigHelp {
        notice: vec![
            "这个文件是 Service Control Center 的本机服务配置。可以直接修改 services 数组里的服务项，保存后回到应用点击刷新状态。".to_string(),
            "JSON 文件不能使用 // 或 /* */ 注释，所以说明集中放在 configHelp。configHelp 只用于阅读参考，应用运行时不会把它当作服务配置。".to_string(),
            "如果命令依赖特定安装目录，优先填写 workingDirectory，并让 startCommand/stopCommand 使用相对路径；如果不确定 PATH，命令里使用绝对路径更稳定。".to_string(),
        ],
        fields: vec![
            ConfigFieldHelp {
                field: "schemaVersion".to_string(),
                description: "配置文件结构版本，正常不要修改。".to_string(),
            },
            ConfigFieldHelp {
                field: "services".to_string(),
                description: "服务配置列表。每个对象对应首页上的一张服务卡片。".to_string(),
            },
            ConfigFieldHelp {
                field: "id".to_string(),
                description: "服务唯一标识，建议使用英文小写，例如 nacos、redis、mysql、nginx。已有服务不建议修改，否则状态缓存和路由会变成新服务。".to_string(),
            },
            ConfigFieldHelp {
                field: "name".to_string(),
                description: "界面显示的服务名称。".to_string(),
            },
            ConfigFieldHelp {
                field: "displayOrder".to_string(),
                description: "首页服务卡片排序，数字越小越靠前。".to_string(),
            },
            ConfigFieldHelp {
                field: "host".to_string(),
                description: "检测端口时使用的主机地址，本机服务通常填 127.0.0.1。".to_string(),
            },
            ConfigFieldHelp {
                field: "port".to_string(),
                description: "服务监听端口。状态刷新会检测这个端口是否正在监听。".to_string(),
            },
            ConfigFieldHelp {
                field: "processKeyword".to_string(),
                description: "进程匹配关键字。状态刷新会在本机进程列表中查找包含该关键字的进程。".to_string(),
            },
            ConfigFieldHelp {
                field: "statusCheckMode".to_string(),
                description: "状态检测方式。当前支持 process_and_port，表示同时检查进程关键字和端口。".to_string(),
            },
            ConfigFieldHelp {
                field: "timeoutSeconds".to_string(),
                description: "执行启动、停止命令时的超时时间，单位秒。命令较慢时可以调大。".to_string(),
            },
            ConfigFieldHelp {
                field: "workingDirectory".to_string(),
                description: "命令执行目录。例如 Nacos 可填安装目录 /Users/xxx/local/nacos，这样 ./bin/startup.sh 才能找到。可留空。".to_string(),
            },
            ConfigFieldHelp {
                field: "startCommand".to_string(),
                description: "点击启动按钮时执行的命令。可以是绝对路径命令，也可以配合 workingDirectory 使用相对路径。".to_string(),
            },
            ConfigFieldHelp {
                field: "stopCommand".to_string(),
                description: "点击停止按钮时执行的命令。".to_string(),
            },
            ConfigFieldHelp {
                field: "restartCommand".to_string(),
                description: "预留的重启命令配置，后续重启按钮会使用。".to_string(),
            },
            ConfigFieldHelp {
                field: "logPath".to_string(),
                description: "服务日志文件路径。后续日志查看功能会读取这个文件。可留空。".to_string(),
            },
            ConfigFieldHelp {
                field: "autoScroll".to_string(),
                description: "日志查看时是否自动滚动到底部。true 表示自动滚动，false 表示不自动滚动。".to_string(),
            },
        ],
        example_template: ServiceConfig {
            id: "example-service".to_string(),
            name: "示例服务".to_string(),
            display_order: 99,
            host: "127.0.0.1".to_string(),
            port: 12345,
            process_keyword: "example-process-keyword".to_string(),
            status_check_mode: StatusCheckMode::ProcessAndPort,
            timeout_seconds: 30,
            working_directory: "/Users/your-name/local/example-service".to_string(),
            start_command: "./bin/start.sh".to_string(),
            stop_command: "./bin/stop.sh".to_string(),
            restart_command: "./bin/stop.sh; sleep 2; ./bin/start.sh".to_string(),
            log_path: "/Users/your-name/local/example-service/logs/app.log".to_string(),
            auto_scroll: true,
        },
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceStatusSnapshot {
    pub service_id: String,
    pub status: ServiceStatus,
    pub process_matched: bool,
    pub port_listening: bool,
    pub checked_at: String,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandResult {
    pub success: bool,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u128,
    pub request_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecuteCommandRequest {
    pub command: String,
    pub working_directory: Option<String>,
    pub timeout_seconds: u64,
}

pub fn default_services_config() -> ServicesConfigFile {
    ServicesConfigFile {
        schema_version: 1,
        config_help: default_config_help(),
        services: vec![
            ServiceConfig {
                id: "nacos".to_string(),
                name: "Nacos".to_string(),
                display_order: 1,
                host: "127.0.0.1".to_string(),
                port: 8848,
                process_keyword: "nacos.nacos".to_string(),
                status_check_mode: StatusCheckMode::ProcessAndPort,
                timeout_seconds: 30,
                working_directory: String::new(),
                start_command: "./bin/startup.sh -m standalone".to_string(),
                stop_command: "./bin/shutdown.sh".to_string(),
                restart_command: "./bin/shutdown.sh; sleep 2; ./bin/startup.sh -m standalone"
                    .to_string(),
                log_path: String::new(),
                auto_scroll: true,
            },
            ServiceConfig {
                id: "redis".to_string(),
                name: "Redis".to_string(),
                display_order: 2,
                host: "127.0.0.1".to_string(),
                port: 6379,
                process_keyword: "redis-server".to_string(),
                status_check_mode: StatusCheckMode::ProcessAndPort,
                timeout_seconds: 20,
                working_directory: String::new(),
                start_command: "brew services start redis".to_string(),
                stop_command: "brew services stop redis".to_string(),
                restart_command: "brew services restart redis".to_string(),
                log_path: String::new(),
                auto_scroll: true,
            },
            ServiceConfig {
                id: "mysql".to_string(),
                name: "MySQL".to_string(),
                display_order: 3,
                host: "127.0.0.1".to_string(),
                port: 3306,
                process_keyword: "mysqld".to_string(),
                status_check_mode: StatusCheckMode::ProcessAndPort,
                timeout_seconds: 20,
                working_directory: String::new(),
                start_command: "brew services start mysql".to_string(),
                stop_command: "brew services stop mysql".to_string(),
                restart_command: "brew services restart mysql".to_string(),
                log_path: String::new(),
                auto_scroll: true,
            },
            ServiceConfig {
                id: "nginx".to_string(),
                name: "Nginx".to_string(),
                display_order: 4,
                host: "127.0.0.1".to_string(),
                port: 80,
                process_keyword: "nginx".to_string(),
                status_check_mode: StatusCheckMode::ProcessAndPort,
                timeout_seconds: 20,
                working_directory: "/opt/homebrew/etc/nginx".to_string(),
                start_command: "brew services start nginx".to_string(),
                stop_command: "brew services stop nginx".to_string(),
                restart_command: "brew services restart nginx".to_string(),
                log_path: "/opt/homebrew/var/log/nginx/error.log".to_string(),
                auto_scroll: true,
            },
        ],
    }
}
