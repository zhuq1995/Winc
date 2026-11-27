# 执行计划：先移植窗口层无关的上游改进

## 0. 准备

- [x] 路线确认：分两步（先移植、后迁移），`merge/upstream-main` 保留作参考。
- [ ] 保住试验分支的 F09–F15 回填：`git stash push -u -m "merge/upstream-main 回填（F09–F15）"`，记下 stash id。
- [ ] `git switch -c feat/upstream-01970-port dev`，确认起点 `f8d350b`。

## 1. 语法与词法（`winc-syntax`）

- [ ] `b1d61512` latexmkrc → Perl。
- [ ] `d7fd618c` 日志文件高亮（新增 `lexer/log.rs`，`theme.rs` 补颜色键）。
- [ ] `0890fa92` Astro 高亮与格式化工具识别。
- [ ] `89862e7e` Liquid / Nunjucks 模板。
- [ ] 门禁：`cargo test -p winc-syntax`，`cargo check -p winc-app --all-targets`。

## 2. 终端（`winc-pty`）

- [ ] `6f5811fc` 自动加载项目 Python 环境。
- [ ] 门禁：`cargo test -p winc-pty`（`--test windows` 既有失败），`cargo check -p winc-app --all-targets`。

## 3. 发行脚本

- [ ] `6050c459` Arch 依赖发行版安装脚本。
- [ ] `e12dd4aa` Scoop / winget 与 MSI 修复；`release-winget.yml` 的处理按 F19 记录（fork 不使用上游 CI）。
- [ ] `6ca408aa` Linux arm64 与 glibc 2.28。
- [ ] 门禁：`bash -n` 检查改动脚本；`cargo check -p xtask --all-targets`（若 `linux_baseline` 引入）。

## 4. 编辑器能力

- [ ] `00baa285` 选区格式化支持无 range 参数的工具。
- [ ] `38febfeb` 组合 emoji 序列。
- [ ] 门禁：`cargo test -p winc-editor`、`cargo test -p winc-core`、`cargo test -p winc-render`、`cargo test -p winc-app --lib`。

## 5. Git 设置

- [ ] `d7f6831c` Git 程序设置与缺失说明；保留 fork 的暂存实现（`Git::stage`/`commit_status`/`check_partial_path`/`restore_worktree`）。
- [ ] 门禁：`cargo test -p winc-app --lib`，`cargo test -p winc-editor`。

## 6. 收尾

- [ ] `git diff --check`、`cargo fmt --all --check`、`cargo clippy --workspace --all-targets`。
- [ ] `cargo test --workspace --no-fail-fast`，与基线（46 个 target 全绿，`winc-pty --test windows` 既有失败）比较。
- [ ] 更新 `merge-report.md`：每条移植结果、排除清单（`60006a19`/`552b47c9`/`7107675f`/`991f499d`/`a7ee3d77`/85 个窗口层 feat）。
- [ ] 更新 `fork-preservation.md` 顶部说明本轮路线调整，以及 `references/fork-features.md` 的「不合并的上游功能登记」。
- [ ] 提交并报告：`git rev-parse dev` 仍为 `f8d350b`，试验分支保留。

## 回滚点

| 阶段 | 回滚方式 |
| --- | --- |
| 单条移植失败 | `git checkout -- . && git clean -fd` 回到上一个提交 |
| 整批失败 | `git switch dev && git branch -D feat/upstream-01970-port` |
