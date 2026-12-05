# 同步上游 v0.2.145：暂存归上游并移植可移植提交

## Goal

把 Git 暂存子系统整体换成上游 v0.2.145 实现并删除 fork 独有暂存改动；其余只移植不触碰窗口层的上游提交，保留 fork 单窗口多项目（F01–F08、F21）。先出合并报告，经确认后实施。

## Requirements

1. 暂存归上游
   - Git 暂存与取消暂存（整文件、整块、单行）采用上游 v0.2.145 的实现与行为。
   - 删除 fork 独有暂存改动：`stage_all_if_empty`、`restore_worktree`／`rollback_request`、`check_partial_path`、`directory_staging` 回归模块、四处「默认开启」判断。
   - 暂存区视图默认值跟随上游：`git.stagingArea` 缺省为关闭，显式 `true` 开启。
   - 上游提交视图自带的历史、仓库行、工作树、stash、AI 提交信息等随暂存子系统一并接入；与单窗口架构冲突的「新窗口打开」入口改为在 fork 当前窗口内切换项目。
2. 移植其他修改
   - 只移植不触碰窗口层、不依赖上游一窗口一 `App` 结构、不与 F01–F21 行为重叠的上游提交。
   - 上游 `v0.1.970..v0.2.145` 的 no-merge 提交按「可移植／依赖窗口结构／Git 暂存子系统／与自有功能重叠／排除登记」分类；每类给出清单与取舍。
   - 已登记排除项（E01–E05）不进入结果树：`.github/workflows/ci.yml` 保持删除，Linux 打包、Scoop／winget／MSI、Liquid／Nunjucks 不取。
3. 保留自有功能
   - 单窗口多项目（F01–F08、F21）的窗口与事件路由、项目列表、拖拽、关闭、提示归属、现场恢复、原生命中交接保持不变。
   - F13/F14 复制菜单、F15–F20 平台与发布行为保持；上游已有等价实现时按「完全一致」条件核对后再决定接管。
   - 删除暂存独有行为后，`fork-features.md` 的 F09–F12 改为「上游接管」，写明当前契约、入口、默认值与回归位置。

## Constraints

- 先报告后实施：合并报告经用户确认前只做只读调查。
- 保留 fork 单窗口多项目架构；上游窗口层提交本轮不取。
- 禁止对 `dev` rebase、force push；合并前工作区干净；显式路径暂存；保持 LF。
- `.github/workflows/ci.yml` 保持删除；`.trellis/`、`.agents/`、`.pi/` 随当前分支管理。
- 合并分支提交说明包含目标 SHA、取舍、触及的上游高频函数与 F 编号检查结果。

## Acceptance Criteria

- [ ] 暂存整文件、整块、单行与取消暂存走真实 Git 索引，行为与上游 v0.2.145 一致；fork 独有暂存实现与测试已删除。
- [ ] 暂存区默认关闭、显式 `true` 开启；四个默认值入口全部为上游语义，无残留 `!= Some(false)`。
- [ ] 本轮「可移植」提交在结果树中有对应实现；「依赖窗口结构」「排除」提交不在结果树中。
- [ ] F01–F08、F21 的源码、入口、默认值与回归测试结果与合并前基线一致；F13–F20 逐项核对并记录。
- [ ] `cargo fmt --all --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace --no-fail-fast` 通过；已知失败按基线比较。
- [ ] Windows 实际窗口检查：项目切换、终端连续输出、关闭与重启恢复、原生命中交接。
- [ ] `fork-features.md` 与相关 `.trellis/spec/backend/` 已更新，任务产物记录合并报告与功能保留表。

## Notes

- 目标：`upstream/main` = `4b821907`（v0.2.145）；合并前 dev = `091f8fb7`；合并基点 `e7d6fefb`（v0.1.733）。
- 上游仍是一窗口一 `App`（E02）；fork 的单窗口结构继续作为承载架构。
