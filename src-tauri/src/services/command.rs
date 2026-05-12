use std::{
    env,
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use crate::models::{CommandResult, ExecuteCommandRequest};

const SHELL_PATH: &str = "/bin/zsh";

pub fn execute_shell_command(request: ExecuteCommandRequest) -> CommandResult {
    let started_at = Instant::now();
    let request_id = generate_request_id();
    let timeout_seconds = request.timeout_seconds.max(1);

    if let Some(working_directory) = request.working_directory.as_deref() {
        let trimmed_directory = working_directory.trim();

        if !trimmed_directory.is_empty() && !Path::new(trimmed_directory).is_dir() {
            return CommandResult {
                success: false,
                exit_code: None,
                stdout: String::new(),
                stderr: format!("工作目录不存在或不可访问：{trimmed_directory}"),
                duration_ms: started_at.elapsed().as_millis(),
                request_id,
            };
        }
    }

    let mut command = Command::new(SHELL_PATH);
    command
        .arg("-f")
        .arg("-lc")
        .arg(&request.command)
        .env("PATH", command_path())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if let Some(working_directory) = request.working_directory.as_deref() {
        if !working_directory.trim().is_empty() {
            command.current_dir(Path::new(working_directory));
        }
    }

    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            return CommandResult {
                success: false,
                exit_code: None,
                stdout: String::new(),
                stderr: format!("命令启动失败：{error}"),
                duration_ms: started_at.elapsed().as_millis(),
                request_id,
            };
        }
    };

    let timeout = Duration::from_secs(timeout_seconds);

    loop {
        match child.try_wait() {
            Ok(Some(_status)) => {
                return collect_output(child, started_at, request_id, false);
            }
            Ok(None) if started_at.elapsed() >= timeout => {
                let _ = child.kill();
                return collect_output(child, started_at, request_id, true);
            }
            Ok(None) => thread::sleep(Duration::from_millis(20)),
            Err(error) => {
                let _ = child.kill();
                return CommandResult {
                    success: false,
                    exit_code: None,
                    stdout: String::new(),
                    stderr: format!("等待命令执行失败：{error}"),
                    duration_ms: started_at.elapsed().as_millis(),
                    request_id,
                };
            }
        }
    }
}

fn collect_output(
    child: std::process::Child,
    started_at: Instant,
    request_id: String,
    timed_out: bool,
) -> CommandResult {
    match child.wait_with_output() {
        Ok(output) => {
            let mut stderr = String::from_utf8_lossy(&output.stderr).to_string();

            if timed_out {
                if !stderr.is_empty() && !stderr.ends_with('\n') {
                    stderr.push('\n');
                }
                stderr.push_str("命令执行超时，进程已终止");
            }

            if output.status.code() == Some(127) {
                if !stderr.is_empty() && !stderr.ends_with('\n') {
                    stderr.push('\n');
                }
                stderr.push_str(
                    "命令不存在或 PATH 不包含该命令；GUI 环境不会自动加载 shell profile，请优先使用绝对路径或确认命令安装位置",
                );
            }

            CommandResult {
                success: output.status.success() && !timed_out,
                exit_code: output.status.code(),
                stdout: String::from_utf8_lossy(&output.stdout).to_string(),
                stderr,
                duration_ms: started_at.elapsed().as_millis(),
                request_id,
            }
        }
        Err(error) => CommandResult {
            success: false,
            exit_code: None,
            stdout: String::new(),
            stderr: format!("读取命令输出失败：{error}"),
            duration_ms: started_at.elapsed().as_millis(),
            request_id,
        },
    }
}

fn command_path() -> String {
    let default_paths = [
        "/opt/homebrew/bin",
        "/usr/local/bin",
        "/usr/bin",
        "/bin",
        "/usr/sbin",
        "/sbin",
    ];
    let mut paths = env::var("PATH")
        .unwrap_or_default()
        .split(':')
        .filter(|path| !path.trim().is_empty())
        .map(ToString::to_string)
        .collect::<Vec<_>>();

    for default_path in default_paths {
        if !paths.iter().any(|path| path == default_path) {
            paths.push(default_path.to_string());
        }
    }

    paths.join(":")
}

fn generate_request_id() -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or_default();

    format!("req_{millis}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn executes_successful_command() {
        let result = execute_shell_command(ExecuteCommandRequest {
            command: "printf hello".to_string(),
            working_directory: None,
            timeout_seconds: 2,
        });

        assert!(result.success);
        assert_eq!(result.exit_code, Some(0));
        assert_eq!(result.stdout, "hello");
        assert!(result.stderr.is_empty());
    }

    #[test]
    fn returns_failed_command_details() {
        let result = execute_shell_command(ExecuteCommandRequest {
            command: "printf failure >&2; exit 7".to_string(),
            working_directory: None,
            timeout_seconds: 2,
        });

        assert!(!result.success);
        assert_eq!(result.exit_code, Some(7));
        assert_eq!(result.stderr, "failure");
    }

    #[test]
    fn respects_working_directory() {
        let working_directory = std::env::temp_dir();
        let expected_directory = working_directory
            .canonicalize()
            .expect("temp dir should canonicalize");
        let result = execute_shell_command(ExecuteCommandRequest {
            command: "pwd".to_string(),
            working_directory: Some(working_directory.display().to_string()),
            timeout_seconds: 2,
        });

        assert!(result.success);
        assert_eq!(
            result.stdout.trim(),
            expected_directory.display().to_string()
        );
    }

    #[test]
    fn terminates_timed_out_command() {
        let result = execute_shell_command(ExecuteCommandRequest {
            command: "sleep 2".to_string(),
            working_directory: None,
            timeout_seconds: 1,
        });

        assert!(!result.success);
        assert!(result.stderr.contains("命令执行超时"));
        assert!(result.duration_ms < 1_800);
    }

    #[test]
    fn reports_missing_command_with_path_hint() {
        let result = execute_shell_command(ExecuteCommandRequest {
            command: "service-control-center-impossible-command".to_string(),
            working_directory: None,
            timeout_seconds: 2,
        });

        assert!(!result.success);
        assert_eq!(result.exit_code, Some(127));
        assert!(result.stderr.contains("命令不存在或 PATH 不包含该命令"));
    }

    #[test]
    fn reports_missing_working_directory() {
        let result = execute_shell_command(ExecuteCommandRequest {
            command: "pwd".to_string(),
            working_directory: Some("/tmp/service-control-center-impossible-directory".to_string()),
            timeout_seconds: 2,
        });

        assert!(!result.success);
        assert_eq!(result.exit_code, None);
        assert!(result.stderr.contains("工作目录不存在或不可访问"));
    }

    #[test]
    fn includes_common_gui_app_paths() {
        let path = command_path();

        assert!(path.contains("/opt/homebrew/bin"));
        assert!(path.contains("/usr/local/bin"));
    }
}
