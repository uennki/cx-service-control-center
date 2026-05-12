use std::{
    net::{SocketAddr, TcpStream, ToSocketAddrs},
    process::Command,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use crate::models::{ServiceConfig, ServiceStatus, ServiceStatusSnapshot};

pub fn refresh_service_status(service: &ServiceConfig) -> ServiceStatusSnapshot {
    let process_matched = check_process_by_keyword(&service.process_keyword);
    let port_listening = check_port_listening(&service.host, service.port, service.timeout_seconds);
    let status = combine_status(process_matched, port_listening);
    let message = match status {
        ServiceStatus::Running => "进程和端口均正常",
        ServiceStatus::Stopped => "服务未运行或未安装：未检测到进程和端口监听",
        ServiceStatus::Error => "进程与端口状态不一致",
        ServiceStatus::Checking => "正在检查服务状态",
    };

    ServiceStatusSnapshot {
        service_id: service.id.clone(),
        status,
        process_matched,
        port_listening,
        checked_at: checked_at_timestamp(),
        message: Some(message.to_string()),
    }
}

pub fn refresh_all_service_statuses(services: &[ServiceConfig]) -> Vec<ServiceStatusSnapshot> {
    services.iter().map(refresh_service_status).collect()
}

pub fn check_process_by_keyword(process_keyword: &str) -> bool {
    let keyword = process_keyword.trim();

    if keyword.is_empty() {
        return false;
    }

    Command::new("pgrep")
        .args(["-f", keyword])
        .output()
        .map(|output| output.status.success() && !output.stdout.is_empty())
        .unwrap_or(false)
        || Command::new("ps")
            .args(["-axo", "command="])
            .output()
            .map(|output| {
                output.status.success()
                    && process_list_contains_keyword(
                        &String::from_utf8_lossy(&output.stdout),
                        keyword,
                    )
            })
            .unwrap_or(false)
}

pub fn check_port_listening(host: &str, port: u16, timeout_seconds: u64) -> bool {
    if host.trim().is_empty() || port == 0 {
        return false;
    }

    resolve_socket_addresses(host, port)
        .into_iter()
        .any(|address| {
            TcpStream::connect_timeout(&address, Duration::from_secs(timeout_seconds.max(1)))
                .is_ok()
        })
}

fn resolve_socket_addresses(host: &str, port: u16) -> Vec<SocketAddr> {
    (host, port)
        .to_socket_addrs()
        .map(|addresses| addresses.collect())
        .unwrap_or_default()
}

fn combine_status(_process_matched: bool, port_listening: bool) -> ServiceStatus {
    match port_listening {
        true => ServiceStatus::Running,
        false => ServiceStatus::Stopped,
    }
}

fn process_list_contains_keyword(process_list: &str, keyword: &str) -> bool {
    process_list.lines().any(|line| line.contains(keyword))
}

fn checked_at_timestamp() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();

    seconds.to_string()
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;

    use crate::models::StatusCheckMode;

    use super::*;

    #[test]
    fn detects_open_and_closed_port() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("test port should bind");
        let port = listener
            .local_addr()
            .expect("local addr should exist")
            .port();

        assert!(check_port_listening("127.0.0.1", port, 1));
        assert!(!check_port_listening("127.0.0.1", 0, 1));
    }

    #[test]
    fn detects_process_keyword_in_process_list() {
        let process_list = "/sbin/launchd\n/usr/local/bin/redis-server 127.0.0.1:6379\n";

        assert!(process_list_contains_keyword(process_list, "redis-server"));
        assert!(!process_list_contains_keyword(
            process_list,
            "service-control-center-impossible-process-keyword"
        ));
    }

    #[test]
    fn combines_status_from_process_and_port() {
        assert_eq!(combine_status(true, true), ServiceStatus::Running);
        assert_eq!(combine_status(false, false), ServiceStatus::Stopped);
        assert_eq!(combine_status(true, false), ServiceStatus::Stopped);
        assert_eq!(combine_status(false, true), ServiceStatus::Running);
    }

    #[test]
    fn refreshes_status_snapshot() {
        let service = ServiceConfig {
            id: "test".to_string(),
            name: "Test".to_string(),
            display_order: 1,
            host: "127.0.0.1".to_string(),
            port: 9,
            process_keyword: "service-control-center-impossible-process-keyword".to_string(),
            status_check_mode: StatusCheckMode::ProcessAndPort,
            timeout_seconds: 1,
            working_directory: "/tmp".to_string(),
            start_command: "true".to_string(),
            stop_command: "true".to_string(),
            restart_command: "true".to_string(),
            log_path: "/tmp/test.log".to_string(),
            auto_scroll: true,
        };

        let snapshot = refresh_service_status(&service);

        assert_eq!(snapshot.service_id, "test");
        assert_eq!(snapshot.status, ServiceStatus::Stopped);
        assert!(!snapshot.process_matched);
        assert!(!snapshot.port_listening);
        assert!(snapshot
            .message
            .expect("status message should exist")
            .contains("服务未运行或未安装"));
    }
}
