# 执行计划：同步上游 v0.2.441

固定值：`old_dev` = 11-30 阶段 2–4 合回后的 `dev` HEAD（建分支时记录）；`target` = `upstream/main` `fcd78edf`（v0.2.441）。

## 0. 前置

- [ ] 0.1 确认 11-30 阶段 2–4 已按 `.trellis/tasks/11-30-sync-upstream-02145/implement.md` 2.x–4.x 合回 `dev`，门禁通过；记录当时 `dev` HEAD。
- [ ] 0.2 工作区干净：`git status --short --branch` 无输出。

## 1. 研究与报告（只读，确认前不改代码）

- [ ] 1.1 固定范围：`git rev-parse HEAD`、`git fetch upstream --prune`、`git rev-list --left-right --count HEAD...upstream/main`、`git log --no-merges --oneline v0.2.145..fcd78edf | wc -l`（期望 298）。
- [ ] 1.2 逐提交分类表写入 `research/commit-tiers.md`：每条 `sha`、主题、触碰 crate、A／B／C 路径初分、最终判定（可移植／同文件迁就／依赖窗口结构／与自有功能重叠／排除）、备注。生成命令：

  ```bash
  git log --no-merges --reverse --pretty='%h %s' v0.2.145..fcd78edf
  git show --stat --format= <sha>          # 逐条查看触碰文件
  ```

- [ ] 1.3 按 `.agents/skills/winc-merge-upstream/references/merge-report.md` 写 `merge-report.md`：范围、上游功能清单、自有功能影响面（逐 F：本轮是否改实现文件、上游等价、风险、保留方式）、冲突范围（仅记录整仓预演结果与不采用的原因）、验证方案、建议方案。
- [ ] 1.4 写 `fork-preservation.md`：F01–F21 每行的合并前实现与测试、目标上游处理、合并后实现与检查结果、状态；E01–E05 登记；新增暂缓项（`d966bb1c`、`b54b5000`、`c4ac2ba0`、`b34a24eb`、`ef7c443e`）。
- [ ] 1.5 F13 契约核对：对照 fork `BranchOp::CopyName` 与上游 `upstream/main:crates/winc-app/src/app/git/branch.rs` 的菜单入口、可用条件、复制内容；结论写入保留表。
- [ ] 1.6 C2 研究：列出上游 LSP 在 `app.rs`／`lifecycle/*`／`input/*` 的挂载字段与生命周期函数，映射到 fork `Project`／`Request::CloseProject`／`deferred_close`；写入 `design.md` 第 4 节。
- [ ] 1.7 两个待决项征询用户：`e5a577a3` README 更名 CPUI 与 `29c77825` 赞助链接；`release-windows.yml`／`release/windows/*` 的 ARM64、静态 CRT、appcast 取舍。
- [ ] 1.8 **评审门**：向用户报告 `merge-report.md` 结论与建议方案，确认后进入第 2 步。

## 2. 建分支

- [ ] 2.1 `git switch -c feat/upstream-02441-port dev`；记录 `old_dev`。
- [ ] 2.2 基线：`cargo test --workspace --no-fail-fast 2>&1 | tee target/baseline/test-02441.log`。

## 3. 批次 A（独立 crate）

- [ ] 3.1 A1 `winc-lsp`：`git diff --name-status v0.2.145 fcd78edf -- crates/winc-lsp` 确认全部为新增后 `git checkout fcd78edf -- crates/winc-lsp`；取 `Cargo.toml` workspace 成员与 `Cargo.lock` 对应 hunk；`cargo test -p winc-lsp`。
- [ ] 3.2 A2 其余 A 类（48 条减 A1）：按 `research/commit-tiers.md` 顺序逐条 `git diff <sha>^ <sha> -- <path>... | git apply --reject --whitespace=nowarn`，`.rej` 手工落地；每条 `cargo test -p <crate>`。
- [ ] 3.3 A 批门禁：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace --no-fail-fast`，与 `target/baseline/test-02441.log` 比对。
- [ ] 3.4 更新保留表中独立 crate 相关行；提交。

## 4. 批次 B（winc-app／i18n 非区）

- [ ] 4.1 B1 编辑器命令与视图；B2 Git 参数处理与批量读取；B3 LSP 编辑器侧。每条只取不重叠 hunk；i18n 新键双语同时落地。
- [ ] 4.2 每批门禁同 3.3；F 相关行记入保留表；提交。

## 5. 批次 C（触碰 F 文件）

- [ ] 5.1 C1 非窗口类：Git log／compare、分支菜单、终端 dock、主题、设置页、i18n。逐 hunk：F 所在 hunk 保留 fork，其余取上游；每条记录取与不取的 hunk。
- [ ] 5.2 C2 LSP 在 winc-app 的接入：按 1.6 的映射落到 `Project` 层级；不取跨窗口共享；关闭项目时 shutdown。
- [ ] 5.3 每批门禁同 3.3；`cargo test -p winc-app -- --list` 确认 F 功能测试被加载；F07／F08／F21 专项回归（实际窗口关闭、进程退出、重启恢复、原生命中交接）。
- [ ] 5.4 `cargo check --target x86_64-unknown-linux-musl -p winc-app --all-targets`。
- [ ] 5.5 **评审门**：逐个核对报告里「可移植」「同文件迁就」提交在结果中有对应实现；「依赖窗口结构」「排除」不在结果树中；向用户报告 F01–F21 结果。

## 6. 交付

- [ ] 6.1 更新 `.agents/skills/winc-merge-upstream/references/fork-features.md`（F 行、已移植清单、不合并登记）、`fork-maintenance.md`、相关 `.trellis/spec/backend/`。
- [ ] 6.2 `git switch dev && git merge --no-ff feat/upstream-02441-port`；提交说明含目标 SHA、取舍、触碰的高频函数、F 编号与检查结果。
- [ ] 6.3 按授权推送；检查远端结果后报告。
- [ ] 6.4 任务产物记录：`merge-report.md`、`fork-preservation.md`、`research/commit-tiers.md`、门禁日志路径；journal 追加条目。

## 回滚点

- 每条上游提交一个本地提交：`git revert <local-sha>`。
- 批次失败：在 `feat/upstream-02441-port` 回退到上一批末尾；`dev` 不动。
- 合回后整体回退：`git revert -m 1 <merge-sha>`。
