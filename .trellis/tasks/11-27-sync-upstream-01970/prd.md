# 同步上游 v0.1.970（先移植、后迁移）

## Goal

按「先移植、后迁移」路线处理上游 `upstream/main` `b16b8282`（v0.1.970，415 个提交）：本轮只把与窗口层无关的上游改进移植到 `dev` 线上，自有单窗口多项目架构保持不变；单窗口多项目迁移到上游新结构另立任务单独设计。

整仓合并试验分支 `merge/upstream-main` 保留作参考，不合回 `dev`。

## 基线

| 项 | 值 |
| --- | --- |
| 目标 `target` | `b16b8282` v0.1.970（`upstream/main`） |
| 合并前 dev `old_dev` | `f8d350b` |
| 合并基点 | `e7d6fefb` |
| 规模 | 1149 文件、+106172 / −45931、54 个冲突文件 |
| 上游功能提交 | 101 个 `feat:`，其中 16 个不触及窗口层文件 |
| 当前 VERSION | 0.1.733 |
| 调查报告 | `merge-report.md`（同一任务目录） |

## Requirements

- R1 本轮工作分支从 `dev` 建立（`feat/upstream-01970-port`），不整仓合并 `b16b8282`；`dev` 在交付前保持不动。
- R2 移植范围取自 `merge-report.md` 的「可移植」清单：上游改动不依赖上游窗口/输入/布局结构，且不与 F01–F21 的既有实现冲突。
- R3 排除项按 `merge-report.md` 与 `references/fork-features.md` 的「不合并的上游功能登记」执行：`ci.yml` 保持删除；上游一窗口一 `App` 结构不进入本轮；依赖该结构的 85 个 `feat` 不在本轮移植。
- R4 F01–F21 的现有实现保持不变；本任务不因移植删改自有功能的代码、入口或默认值。
- R5 每个移植提交独立可编译、通过 `cargo test -p winc-app --lib`，最终通过 `git diff --check`、`cargo fmt --all --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace --no-fail-fast`。
- R6 `.github/workflows/ci.yml` 在结果树中保持删除；`.github/workflows/release-windows.yml` 保留。
- R7 每条移植记录上游提交 SHA、取舍、触碰的修改点与检查结果；无法移植的项记入 `merge-report.md` 的排除清单，写明原因与后续归宿。

## Constraints

- 禁止对 `dev` rebase、force push；不推送，除非用户另行授权。
- 保持 LF；只暂存本次任务涉及路径。
- 上游实现只有在行为、入口、默认值、失败处理与自有功能逐项一致时才替换自有实现；其余情况保留自有实现。
- 移植过程中发现某项自有功能会因此消失或降级，停止该条移植并回到报告。

## Acceptance Criteria

- [x] 本轮移植项逐条有上游 SHA、落地位置与检查结果（实际运行／只编译／静态定位／待验证）——见 `merge-report.md` 第 2、5 节。
- [x] `cargo test --workspace --no-fail-fast` 全部通过，无新增失败。
- [x] F10 四处默认值、F13/F14 复制菜单、F09/F11/F12 暂存行为在结果树中与 `dev` 一致（本轮未触碰这些文件，`directory_staging` 25 通过）。
- [x] `merge-report.md` 的排除清单写明未移植项及归宿（迁移任务 / 长期不合并）。
- [x] `git rev-parse dev` 等于 `f8d350b`；整仓合并的 `merge/upstream-main`（`da601852`）保留在本机作参考，未合回 dev。

## Out of Scope

- 把单窗口多项目（F01–F04、F06–F08、F21）迁移到上游 `Slot`/`WindowKey` 结构。
- 合并 `upstream/dev` 新增的 87 个提交。
- 推送、发布签名、安装包安装验证。
