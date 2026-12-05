# 批次 A2–C2b 的 `winc-app` 侧可行性

范围：`v0.2.145`（`4b821907`）..`fcd78edf`（v0.2.441），`crates/winc-app` 与 `crates/winc-i18n`。基线为阶段 0 完成后的分支 `feat/upstream-02441-port`。

## 1. 结论

| 项 | 数值 |
| --- | --- |
| 范围内非 merge 提交 | 298 |
| 其中触碰 `winc-app`／`winc-i18n` | 234 |
| 这些提交的文件改动（去重后按提交计） | 2382 |
| 文件改动可直接 `git apply --check` | 387（16.3%） |
| 文件改动无法应用 | 1995（83.7%） |
| 整条提交全部文件可应用 | 4（已全部落地） |
| 部分文件可应用 | 116 |
| 无任何文件可应用 | 114 |
| 无法应用的 506 个文件：fork 中不存在 | 196 |
| 无法应用的 506 个文件：存在但内容已分叉 | 310 |

逐条数据：`research/winc-app-apply-matrix.txt`（每行 `可应用文件数 失败文件数 sha 主题`）；逐文件明细：`research/winc-app-apply-files.txt`。

## 2. 阻塞原因

- fork 的 `winc-app` 停在 v0.1.733 基线上再叠加自有功能：`git diff --numstat HEAD <tag> -- crates/winc-app` 给出 v0.1.733 = 156 文件／10 774 行、v0.1.970 = 557 文件／88 183 行、v0.2.145 = 697 文件／133 402 行、`fcd78edf` = 790 文件／179 033 行。
- 上游在 `v0.1.733..v0.2.145` 之间已把 `winc-app` 改成一窗口一 `App` 结构并迁到 `cpui-render`，新增 273 个文件、修改 414 个（`git diff --name-status HEAD v0.2.145 -- crates/winc-app`）。
- 本范围的 298 条提交写在那套结构之上：LSP（`app/lsp*`、`view/lsp.rs`）、SSH、通知队列、设置页拆分、命令面板表、窗口生命周期等都按新结构组织。
- 因此逐提交 `git apply` 的可迁移面只有 16%，且这 16% 多数是新增文件或测试，缺少调用侧与结构支撑。阶段 0 只覆盖独立 crate；`winc-app` 侧的基线缺口属于 E02（上游一窗口一 `App` 结构），与 11-27、11-30 阶段 2–4 卡在同一处。

## 3. 已落地（全部可应用提交）

| 上游提交 | 内容 | 结果 |
| --- | --- | --- |
| `2db8198c` | 开始页「克隆仓库」入口（`app/workspace/session.rs`、`view/workspace/start.rs`、快照测试） | `cargo test -p winc-app --lib workspace::session` 22 passed |
| `a72d3ad6` | 搜索替换引用正则组 `\1` 的界面侧测试；实现已在阶段 0 的 `winc-search`／`winc-editor` 中 | `cargo test -p winc-app --lib app::snapshot::workspace::search` 20 passed |
| `8d2afb17` | Linux/X11 停靠栏图标（新模块 `lifecycle/window_icon.rs`，unix 条件） | `cargo check -p winc-app --all-targets` 通过；Windows 不编译该模块 |
| `8bf787b7` | macOS 显示链接测试跳过不刷新屏幕 | macOS 条件测试，Windows 不编译 |

`release/linux/winc.desktop` 属 E03，不取；`Cargo.lock` 的 `png` 条目已是工作区依赖。

## 4. 其余改动的可行路径

| 方案 | 内容 | 前置 | 代价 |
| --- | --- | --- | --- |
| A 迁移 `winc-app` 到上游结构 | `winc-app` 对齐 v0.2.441（一窗口一 `App` + `cpui-render`），把 F01–F08、F21 重做为上游结构上的补丁；之后本范围提交按上游提交逐条落地 | 用户放弃 E02；11-27 改为承载该迁移 | 大：`winc-app` 480 个文件重写，自有功能重新实现并回归 |
| B 保持 E02，登记缺口 | `winc-app` 停留在当前基线；本范围 `winc-app` 侧改动登记为 E08，不再移植；仅保留独立 crate 的同步（阶段 0 已交付） | 无 | 后续上游 `winc-app` 功能（LSP、SSH、Git 面板、通知等）不再进入 fork |
| C 逐功能人工改写 | 只挑报告 2.x 的 feat 条目，把上游 hunk 按 fork 结构改写（如 Git log 过滤、emoji 面板快捷键、符号缩进、Vim 启动配置） | 无 | 中：每条 0.5–2 天；共 116 条部分可应用、约 73 条无需补齐上游缺失模块 |

`research/winc-app-apply-files.txt` 的 `OK:`／`NO:` 行按提交列出可应用与不可应用文件，方案 C 用它挑单条。

## 5. 不受影响的结论

- 阶段 0（独立 crate 对齐 v0.2.441，B 组到 `d970d730^`）与门禁结果不变：2443 passed / 0 failed，fmt、clippy、musl 检查通过。
- F01–F21 行为不变：本轮没有改动 `winc-app` 的结构、窗口层或 F 实现文件。
