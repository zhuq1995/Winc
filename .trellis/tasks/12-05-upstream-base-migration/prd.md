# 迁移到上游 v0.2.441 基线并重做自有功能 F01–F21

## Goal

以 `upstream/main` `fcd78edf`（v0.2.441）为仓库新基线，`crates/winc-app`、`crates/winc-i18n` 与 `cpui-render` 整体采用上游；fork 自有功能 F01–F21 按 `.agents/skills/winc-merge-upstream/references/fork-features.md` 在新基线上逐条重做成带测试的提交。全部回归通过后 `--no-ff` 合回 `dev`，此后上游同步改为常规三方合并。

## Background

- 12-05 任务的批次 A2 证实：230 条上游 `winc-app` 提交写在上游一窗口一 `App` 的结构上，fork 的 `winc-app`（v0.1.733 基线）逐 hunk 可迁移面只有 16%。按功能逐条移植在上游重写窗口层后不再可行。
- 用户决定（2026-12-05）：以上游为基础把自有功能移植过去；放弃「保留 fork 窗口结构」的登记（E02），改为「更换承载结构、行为与验收不变」。落地形式：先在试验分支完成 F01–F21 全部回归，再整体合回 `dev`。
- 只读调查：[窗口层清单](../12-05-sync-upstream-02441/research/upstream-base-migration-inventory.md)（fork 窗口层相对 `e7d6fefb` 约 +2100/−330，其中测试约 +1030；上游 `Winc` 同样是 `windows: Vec<Slot>`，每个 `App` 一个系统窗口）、[非窗口层清单](../12-05-sync-upstream-02441/research/upstream-base-nonwindow-inventory.md)（F09–F17、F18、F20、i18n 与 dev 独有测试文件的逐项核对）。

## Requirements

1. 基线提交
   - 分支 `feat/upstream-base` 从 `fcd78edf` 建，首个提交恢复 fork 仓库级差异：工具文件（`.trellis/`、`.agents/`、`.pi/`、根 `AGENTS.md`）、`README.md` 与 `README.zh-CN.md`（E06）、F20 的 `release/windows/package.ps1` 与 `release/README.md` 改动、排除项删除（E01 `ci.yml`、E04 `release-winget.yml` 与 `release/windows/winget.sh`、E06 `.github/FUNDING.yml`、新增 E09 上游仓库自动化 `drafts.yml`、`issue-triage.yml`、`labels.yml`、`labels.json`）。
   - E02 由本任务放弃；E03（Linux 打包）、E05（Liquid/Nunjucks）、E07（`cpui-render`）、E08（`winc-app` 侧基线距离）随新基线关闭，登记保留原条目并注明版本。
2. 自有功能重做
   - F01–F21 每条按清单的行为、入口、默认值、错误处理与平台边界实现；每条 F 对应一个或多个独立提交，提交说明写 F 编号、落点文件与检查结果。
   - 上游已有完全等价实现的项记「上游等价」并写明核对依据；功能相近或只覆盖一部分的保留 fork 实现。
   - 窗口层（F01–F08、F16、F21）在上游 `Winc` 上实现单窗口多项目：`Shell` 成对交接窗口句柄、`FrameRenderer` 与 Windows `WindowInput`；`resumed` 只为当前项目创建窗口；`Request::NewWindow` 的新建不创建系统窗口；`CloseProject` 关闭入口；退出协商保留上游 `Quitting.agreed` 并回到退出发起项目；`remember_windows` 用 `session_key()`。
   - 上游多窗口专属行为在单窗口下的映射：`MoveToNewWindow`（标签移到新窗口）映射为「移到新项目」；`DragOver`/`DropOn`（拖到另一窗口）与 `each_folder_reopens_at_the_window_frame_it_was_closed_with` 的多窗口部分在单窗口下不触发，不改写。
   - 非窗口层（F09–F15、F17）与 F18、F20 按非窗口层清单逐项核对后决定重做、等价或删除；fork 独有的 26 个 i18n 键随所属 F 处理。
3. 测试
   - 每条 F 的回归测试随实现落地；上游 `snapshot/windows.rs` 的 27 个多窗口用例按单窗口语义逐个改写、保留或删除，并在保留表写明。
   - Windows 原生专项：`project_switch_transfers_native_hit_test_updates`（F21）、`closing_the_shared_window_*`（F07/F08）必须实际运行通过。
4. 文档与登记
   - `fork-features.md`：全部 F 编号的定位改到新基线的文件与函数；E 登记按本任务更新；「已移植的上游提交」节改为新流程说明。
   - `fork-maintenance.md` 与 `SKILL.md`：上游同步改为「`git fetch upstream` → `git merge upstream/main` → 按 F 清单回归」；删除按功能逐条移植与阶段 0 镜像的流程。
   - `.trellis/spec/backend/window-projects.md` 按新基线符号重写；`git-staging.md` 等按核对结果更新。
5. 合回与收尾
   - `git merge --no-ff feat/upstream-base` 合回 `dev`；冲突解决原则是结果树等于分支树（`dev` 的 `winc-app`、`winc-i18n` 整体被取代），以 `git diff --stat feat/upstream-base` 为空作为门禁；`git merge-base --is-ancestor fcd78edf dev` 成立。
   - 推送 `dev` 与删除试验分支按授权执行。
   - 11-27、11-30、12-05 三个任务的剩余范围由本任务取代：在各任务 `implement.md` 记录后归档。

## Constraints

- 禁止对 `dev` rebase、force push 或硬重置；试验分支从 `fcd78edf` 建，`dev` 在合回前不动。
- 承载 F 实现的文件按 hunk 改动；只有确认不含 F 实现的文件才整文件取上游或整文件删除。
- 工具文件随当前分支管理，提交按显式路径暂存，保持 LF；临时仓库保持 LF。
- 网络命令与长任务按 AGENTS.md 命令纪律执行。
- 合回前工作区干净；每次提交前跑该 F 的门禁，每个阶段末跑全量门禁。

## Acceptance Criteria

- [ ] `feat/upstream-base` 的首个提交只含仓库级差异，`git diff fcd78edf <首个提交> -- crates` 为空。
- [ ] F01–F21 每条在 `fork-preservation.md` 有「新基线实现（文件、函数）／检查命令／结果」；上游等价项有逐项核对依据。
- [ ] `cargo fmt --all --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace --no-fail-fast` 通过；`cargo test -p winc-app -- --list` 含全部 F 测试；`cargo check --target x86_64-unknown-linux-musl -p winc-app --all-targets` 通过。
- [ ] Windows 原生专项（F07/F08/F21）实际运行通过；项目切换、终端连续输出、关闭与重启恢复按 F 清单逐项核对。
- [ ] `dev` 合回后 `git diff --stat feat/upstream-base dev` 为空，`git merge-base --is-ancestor fcd78edf dev` 成立；推送后远端 `dev` 与本地一致。
- [ ] `fork-features.md`、`fork-maintenance.md`、`SKILL.md`、`.trellis/spec/backend/` 已更新；11-27、11-30、12-05 已归档。
