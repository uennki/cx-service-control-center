# Service Control Center

运行在 macOS 上的本地服务管理桌面应用。用一块面板管理 **Nacos、Redis、MySQL、Nginx** 的启动、停止、重启，查看运行状态与日志，并在配置页里调整命令、端口、工作目录和日志路径。

## 应用截图

![Service Control Center 主界面（首页仪表盘）](src/assets/images/app.png)

---

## 功能概览

- **首页**：各服务卡片、状态、启动 / 停止 / 重启、状态刷新。
- **日志**：按服务查看日志输出。
- **配置**：编辑启动命令、停止命令、端口、进程关键字、工作目录、日志路径等；保存后写入本地配置。

---

## 使用细则

### 首次使用与配置文件

- 内置一套默认服务定义（名称、端口、进程关键字、通用命令）。**首次启动**会在当前用户下生成本地配置文件 `services.json`，之后在配置页的修改都会写进该文件。
- macOS 上路径一般为：

  `~/Library/Application Support/com.servicecontrolcenter.desktop/services.json`

- 在终端用 `open` 打开时，**路径必须加引号**（目录名含空格 `Application Support`），例如：

  ```sh
  open "$HOME/Library/Application Support/com.servicecontrolcenter.desktop/services.json"
  ```

- 首页路径栏旁的 **「复制命令」** 会复制一整行带引号的 `open "…/services.json"`，在终端 **粘贴回车** 即可打开，无需手改引号。

### 按本机环境调整

- 请在 **配置页** 按本机真实安装位置设置工作目录、`JAVA_HOME`（若需要）、启动 / 停止命令等；保存后回到首页刷新状态，再试启动 / 停止。
- GUI 应用 **不会继承** 你在终端里 `export` 的环境变量。执行器已尽量补齐常见 PATH；**自定义二进制或脚本请优先写绝对路径**，避免找不到命令。

### 分发与隐私

- 分发安装包时只发 **`.app` 或 `.dmg`**，**不要**把自己机器上的 `services.json` 一并给别人。他人首次运行会生成自己的配置，再各自改路径即可。

---

## 安装与运行

- **使用者**：安装 `.dmg` 或将 `.app` 拷到「应用程序」后，从启动台或 Finder 打开即可。
- **从源码开发 / 调试**（需已安装 Rust 与 Node）：

  ```sh
  npm install
  npm run tauri dev
  ```

- **本地打包**（生成 `.app` / `.dmg`）：

  ```sh
  npm run tauri build
  ```

  若环境变量里设置了自定义 `CARGO_TARGET_DIR`，又希望产物落在项目内，可使用：

  ```sh
  CARGO_TARGET_DIR="$PWD/src-tauri/target" npm run tauri build
  ```

  典型产物路径（版本号以实际为准）：

  - `src-tauri/target/release/bundle/macos/Service Control Center.app`
  - `src-tauri/target/release/bundle/dmg/Service Control Center_0.1.0_aarch64.dmg`
