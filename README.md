# mzxtoolbox · 便携工具箱

本地优先的便携软件管理器：登记散落在各处的绿色软件 / 便携应用，记录路径、版本与分类，一键启动并统计使用情况。全部数据以 JSON 明文保存在本机，不联网。

GUI 使用 [GPUI](https://gpui.rs)（Zed 的 GPU 加速 GUI 框架，纯 Rust 声明式视图）实现，不再依赖 WebView。

## 功能

- **仪表盘**：工具总数、累计启动、收藏数、占用空间；最近使用列表与分类分布。
- **工具库**：搜索（名称 / 路径 / 描述 / 标签）、分类筛选、排序（最近添加 / 名称 / 启动次数 / 最近使用）、工具卡片（启动、收藏、编辑、删除、打开所在位置）。
- **数据统计**：启动排行、分类构成、全量明细表。
- **设置**：导出 / 导入 JSON 备份、数据文件路径与应用信息。
- **便携启动**：支持“以管理员身份运行”（触发 UAC）；`tools/` 目录下的程序以相对路径存储，整目录迁移后仍然可用。

## 技术栈

| 层次 | 实现 |
| --- | --- |
| GUI | GPUI 0.3（`gpui` + `gpui_platform`） |
| 业务逻辑 | Rust：`service.rs`（工具增删改查、启动、导入导出） |
| 持久化 | `store.rs`：便携目录 `data/tools.json`，不可写时回退到 `%APPDATA%\mzxtoolbox` |
| 文件对话框 | `rfd`（系统原生打开 / 保存对话框） |

## 目录结构

```
Cargo.toml
src/
  main.rs          应用入口：窗口配置、键盘绑定
  app.rs           根视图：侧边栏、页头、页面路由、Toast、模态框调度
  text_input.rs    单行文本输入组件（支持 IME / 选区 / 剪贴板）
  ui.rs            通用控件：按钮、徽标、标签、统计卡片、进度条、空状态
  theme.rs         配色与渐变
  format.rs        体积 / 数字 / 时间格式化
  model.rs         数据模型
  store.rs         持久化
  service.rs       业务逻辑
  views/           仪表盘、工具库、数据统计、设置、工具卡片、表单与确认框
build-rust.bat     编译 release 可执行文件
bundle-app.bat     编译并打包 zip
```

## 构建与运行

需要 Rust stable（GPUI 跟踪最新稳定版）与 MSVC 工具链（含 Windows SDK）。

```bash
cargo run --release
```

或双击 `build-rust.bat` 生成 `target\release\mzxtoolbox.exe`；`bundle-app.bat` 会额外打包出 `mzxtoolbox_1.0.0_x64.zip`（内含 `mzxtoolbox.exe` 与空的 `tools\` 目录）。

## 数据文件

- 优先使用可执行文件同目录下的 `data\tools.json`（便携模式）。
- 该目录不可写时回退到 `%APPDATA%\mzxtoolbox\tools.json`；首次启动会自动迁移旧数据。
- 文件为 `{ app, version, exportedAt, tools: [...] }` 结构，也兼容裸数组；导出 / 导入使用同一格式。
