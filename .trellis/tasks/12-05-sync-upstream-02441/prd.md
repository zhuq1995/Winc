# 同步上游 v0.2.441：先对齐独立 crate 基线再按功能移植

## Goal

把 `upstream/main` `fcd78edf`（v0.2.441）中不触碰 F01–F21、不依赖上游多窗口结构的改动带到 fork `dev`。独立 crate 先整体对齐基线（A 组取 v0.2.441，B 组取 `d970d730^`），再按功能逐条移植 `winc-app` 侧改动。整仓合并预演 141 个冲突文件且承载自有功能，本轮不采用。

## Requirements

1. 前置：独立 crate 基线对齐（阶段 0）
   - fork 独立 crate 的真实基线是 `e7d6fefb`，与 v0.1.970 相差 301 条提交；11-30 阶段 2–4 的逐条移植无法成立，其 crate 侧由本阶段覆盖，winc-app 侧并入本任务批次 A。
   - 不依赖渲染器的 crate（`winc-core`、`winc-editor`、`winc-pty`、`winc-backend`、`winc-config`、`winc-search`、`winc-server`、`winc-syntax`、`winc-vim`、`winc-watch`、`winc-version`、`winc-emoji`、新建 `winc-lsp`、`xtask`）整 crate 镜像到 `fcd78edf`。
   - 依赖渲染器的 crate（`winc-render`、`winc-preview`、`winc-typeset`）整 crate 镜像到 `d970d730^`；上游自 `d970d730` 起改用 crates.io `cpui-render`，fork 保留自己的 `winc-render`，此后的预览／排版改进登记为缺口。
   - fork 改动过的 crate 文件以 `e7d6fefb` 为基线三方合并，F17 `test_util.rs::quiet` 保留。
   - 镜像后 `winc-app` 的调用侧按上游同期 hunk 修正；承载 F 的文件只改调用侧。
2. 范围与分类
   - `v0.2.145..v0.2.441` 的 298 条非合并提交逐条分类：可移植／同文件迁就／依赖上游窗口结构／与自有功能重叠／排除登记，写入 `merge-report.md`。
   - 路径初分作为起点：A 类 48 条（只改独立 crate）、B 类 100 条（改 winc-app／i18n 但不碰 F 实现文件）、C 类 150 条（触碰 F 实现文件，含 17 条仅 CI／发布工作流）。
3. 移植顺序：A → B → C，每条上游提交单独落地并提交。
   - A 类：`winc-lsp` 新 crate 及其修复、`winc-editor`（goto 解析器、GBK、LaTeX）、`winc-syntax`（MATLAB、Nix）、`winc-preview`、`winc-pty`、`winc-typeset`。
   - B 类：编辑器命令、Git 参数处理与批量读取、LSP 编辑器侧（补全、语义 token、符号、导航）、i18n 键。
   - C 类：非窗口类优先（Git log／compare、分支菜单、终端 dock、主题、设置页、i18n），再 LSP 在 winc-app 内的接入；触碰 F 文件的 hunk 保留 fork 实现。
   - 依赖上游一窗口一 `App` 结构的提交暂缓并登记到 `fork-features.md` 的不合并登记：`d966bb1c` 标签移到新窗口、`b54f5000` 新窗口打开、`c4ac2ba0` 跨窗口共享语言服务器、`b34a24eb` Reload Window、`ef7c443e` Reload All／Restart。
4. 自有功能
   - F01–F21 的行为、入口、默认值与回归要求保持；本轮改动其实现文件时逐 hunk 决定并写入 `fork-preservation.md`。
   - F13：上游在 v0.2.145 已有 `BranchOp::CopyName`，本轮新增 `TagOp::CopyName`；核对菜单入口、可用条件、复制内容与 fork 契约，完全一致时改为「上游等价」并删除 fork 副本。
   - F14：上游无 `git-location-copy-name`，保留 fork 实现。
   - F09–F12：上游本轮未改 `commit/staging.rs`、`commit/state.rs`、`commit/actions.rs`、`winc-core/src/diff/staging.rs`、`winc-editor/src/git/commit.rs`、`pathspec.rs`，保持 11-30 阶段 1 结果。
5. 新 crate `winc-lsp`
   - 按上游接入 workspace 成员与依赖；其在 `winc-app` 内的接入属 C 类：取上游 `c4ac2ba0^` 的每 `App` 自持形态，落到 fork 的 `Project` 层级，跨窗口共享（`hub.rs`）不取。
   - 关闭项目、退出等待与窗口交接处的接入是 fork 独有行为，登记为 F22「语言服务器按项目持有」；设置默认值（`lsp.enabled`／`lsp.autoStart` 缺省关闭）与平台边界记入 `fork-features.md`。
6. CI／发布／品牌
   - `.github/workflows/ci.yml` 保持删除（E01）；`release/linux` 归 E03 不取。
   - `release-windows.yml` 与 `release/windows/*` 的 ARM64、静态 CRT、appcast 改动按 F20 核对后取舍，写入报告。
   - `e5a577a3` README 更名 CPUI 与 `29c77825` 赞助链接由用户决定，报告前不取。

## Constraints

- 先报告后实施：`merge-report.md` 与 `fork-preservation.md` 经用户确认前只做只读调查。
- 按功能移植：`git diff <sha>^ <sha> -- <path>... | git apply --reject --whitespace=nowarn`，不用 `cherry-pick`；整仓 `git merge` 不采用。
- 承载 F 实现的文件不整文件取上游；`checkout --theirs` 只用于确认不含 F 实现的文件。
- 禁止对 `dev` rebase、force push 或硬重置；实施前工作区干净；临时仓库保持 LF；推送按授权执行。
- `.trellis/`、`.agents/`、`.pi/` 随当前分支管理；提交按任务范围显式暂存路径。
- 移植分支 `feat/upstream-02441-port` 从 `dev` 建，检查通过后 `--no-ff` 合回 `dev`。

## Acceptance Criteria

- [ ] 11-30 阶段 2–4 已合回 `dev`，门禁通过。
- [ ] `merge-report.md` 覆盖 298 条提交的逐条分类；`fork-preservation.md` 覆盖 F01–F21 每行的合并前实现、目标上游处理、合并后实现与检查结果。
- [ ] 「可移植」「同文件迁就」提交在结果树中有对应实现；「依赖窗口结构」「排除」提交不在结果树中。
- [ ] F01–F21 的行为、入口、默认值与合并前基线一致；F13 结论与依据记录在保留表。
- [ ] `cargo fmt --all --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace --no-fail-fast` 通过；已知失败按基线比较并记录。
- [ ] `cargo test -p winc-app -- --list` 确认 F 功能测试被加载；musl `cargo check` 通过。
- [ ] Windows 实际窗口检查：项目切换、终端连续输出、关闭与重启恢复、原生命中交接（F07／F08／F21）。
- [ ] `fork-features.md`、`fork-maintenance.md` 与相关 `.trellis/spec/backend/` 已更新。
