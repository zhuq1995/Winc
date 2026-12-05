# 执行计划：先移植窗口层无关的上游改进

## 0. 准备

- [x] 路线确认：分两步（先移植、后迁移），`merge/upstream-main` 保留作参考。
- [x] 保住试验分支的 F09–F15 回填：`git stash push -u -m "merge/upstream-main 回填（F09–F15）"` → `stash@{0}` 仍在。
- [x] `git switch -c feat/upstream-01970-port dev`，起点 `f8d350b`。

## 1. 语法与词法（`winc-syntax`）

- [x] `b1d61512` latexmkrc → Perl。
- [x] `d7fd618c` 日志文件高亮（新增 `lexer/log.rs`，`theme.rs` 补颜色键）。
- [x] `0890fa92` Astro 高亮与格式化工具识别。
- [x] `89862e7e` Liquid / Nunjucks 模板。→ 本轮未取：补丁依赖上游 `shell_integration` 模块拆分，登记为 E05。
- [x] 门禁：`cargo test -p winc-syntax` 63 通过。

## 2. 终端（`winc-pty`）

- [x] `6f5811fc` 自动加载项目 Python 环境。
- [x] 门禁：`cargo test -p winc-pty` 全绿（含 `--test windows` 5 通过）。

## 3. 发行脚本

- [x] `6050c459` Arch 依赖发行版安装脚本。
- [x] `e12dd4aa` Scoop / winget 与 MSI 修复。→ 本轮未取：fork 不发布这些渠道，登记为 E04。
- [x] `6ca408aa` Linux arm64 与 glibc 2.28。→ 本轮未取：fork 的 `release/linux` 与 `release/common` 已分叉且只构建 Windows，登记为 E03。
- [x] 门禁：`bash -n release/linux/arch/install-arch.sh`。

## 4. 编辑器能力

- [x] `00baa285` 选区格式化支持无 range 参数的工具。
- [x] `38febfeb` 组合 emoji 序列。
- [x] 门禁：`cargo test -p winc-editor` 442、`cargo test -p winc-core` 59、`cargo test -p winc-render` 98、`cargo test -p winc-app --lib` 809。

## 5. Git 设置

- [x] `d7f6831c` Git 程序设置与缺失说明；保留 fork 的暂存实现（`Git::stage`/`commit_status`/`check_partial_path`/`restore_worktree`）。`reaches` 门控未取，原因见 `merge-report.md` 第 5 节。
- [x] 门禁：`cargo test -p winc-app --lib`、`cargo test -p winc-editor`。

## 6. 收尾

- [x] `git diff --check`、`cargo fmt --all --check`、`cargo clippy --workspace --all-targets`。
- [x] `cargo test --workspace --no-fail-fast` 全绿（含此前基线失败的 `winc-pty --test windows`）。
- [x] 更新 `merge-report.md`：每条移植结果、排除清单（`60006a19`/`552b47c9`/`7107675f`/`991f499d`/`a7ee3d77`/85 个窗口层 feat）。
- [x] 更新 `fork-preservation.md` 顶部说明本轮路线调整，以及 `references/fork-features.md` 的「不合并的上游功能登记」。
- [x] 合回 dev：`70f943ce`（`--no-ff`），`feat/upstream-01970-port` 已删除；`merge/upstream-main` 与 `stash@{0}` 保留。

## 回滚点

| 阶段 | 回滚方式 |
| --- | --- |
| 单条移植失败 | `git checkout -- . && git clean -fd` 回到上一个提交 |
| 整批失败 | `git switch dev && git branch -D feat/upstream-01970-port` |

## 取代关系

本任务的窗口层移植结果保留在 dev 的历史中（`70f943ce` 起）。2026-12-06 起改以 `fcd78edf`（v0.2.441）为基线重做自有功能，取代本任务：见 `12-05-upstream-base-migration`。
