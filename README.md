# Service Control Center

本项目是一个运行在 macOS 上的本地服务管理工具，用于可视化管理 `Nacos`、`Redis`、`MySQL`、`Nginx` 的启动、停止、重启、状态查看、日志查看和基础配置。

## 第一版目标

- 提供清晰、轻量、启动快的 macOS 桌面工具
- 支持管理 `Nacos`、`Redis`、`MySQL`、`Nginx`
- 支持 `启动 / 停止 / 重启`
- 支持查看服务运行状态
- 支持查看服务日志
- 支持配置服务命令、端口、工作目录、日志路径

## 技术选型

- 桌面框架：`Tauri 2`
- 前端：`Vue 3 + TypeScript + Vite`
- 本机能力层：`Rust + Tauri Commands`
- 配置存储：本地 `JSON`

## 开发命令

```sh
npm install
npm run dev
npm run tauri dev
```

## 本地打包

生成 macOS `.app` 和 `.dmg`：

```sh
npm run tauri build
```

如果当前终端设置了自定义 `CARGO_TARGET_DIR`，并希望产物固定输出到项目目录，可使用：

```sh
CARGO_TARGET_DIR="$PWD/src-tauri/target" npm run tauri build
```

首版交付产物位置：

- `.app`：`src-tauri/target/release/bundle/macos/Service Control Center.app`
- `.dmg`：`src-tauri/target/release/bundle/dmg/Service Control Center_0.1.0_aarch64.dmg`

## 本地测试说明

应用内置一份基础配置，只包含通用的 `Nacos`、`Redis`、`MySQL`、`Nginx` 服务定义、默认端口、进程关键字和通用命令。首次启动应用时会在当前用户的应用数据目录生成自定义配置文件 `services.json`，后续在配置页修改的工作目录、启动命令、停止命令等都会写入这个文件。

macOS 下配置文件通常位于：

```sh
~/Library/Application Support/com.servicecontrolcenter.desktop/services.json
```

在终端用 `open` 打开时，**路径必须加引号**（中间含空格 `Application Support`），例如：

```sh
open "$HOME/Library/Application Support/com.servicecontrolcenter.desktop/services.json"
```

首页路径栏右侧 **「复制命令」** 会将一整行 `open "/完整路径/services.json"` 写入剪贴板，在终端 **粘贴后回车** 即可打开（无需再手动加引号）。

建议本地测试顺序：

1. 打开 `.app` 或安装 `.dmg` 后启动应用。
2. 确认首页可显示 `Nacos`、`Redis`、`MySQL`、`Nginx` 四个服务卡片和状态。
3. 进入配置页，确认基础命令、端口、进程关键字已生成。
4. 根据本机真实安装路径调整工作目录、`JAVA_HOME`、启动命令、停止命令等自定义项。
5. 保存配置后返回首页，刷新服务状态。
6. 分别验证启动、停止按钮和状态刷新。

分享给其他人使用时，只分发 `.app` 或 `.dmg`，不要把自己机器上的 `services.json` 一起分发。其他用户首次启动会生成自己的配置文件，再按他们的安装路径调整即可。

注意：GUI 应用不会自动继承终端的 shell profile。命令执行器已补齐常见 macOS PATH，但本机自定义命令仍建议使用绝对路径。

## 文档

- 开发计划：[docs/development-plan.md](docs/development-plan.md)
- 开发 TODO：[docs/development-todolist.md](docs/development-todolist.md)
- UI 参考：[docs/ui-reference/README.md](docs/ui-reference/README.md)
