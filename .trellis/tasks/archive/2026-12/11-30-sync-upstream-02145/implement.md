# 执行计划

每步完成后跑该步的门禁；任一阶段结束跑全量门禁并单独提交。

## 阶段 1 暂存改接 + 许可证

分支：`feat/upstream-02145-staging`（从 `dev` 建）。

- [x] 1.1 数据层：`crates/winc-app/src/app/git/commit/state.rs` 加 `IndexText`、`CommitState::index`/`index_text`/`set_index_text`；`crates/winc-app/src/app/git/commit.rs` 的 `CommitState` 加字段与默认值、加 `Outcome::IndexText`。
  - 门禁：`cargo check -p winc-app`
- [x] 1.2 行表：`CommitRows` 加 `file_rows`/`files()`/`push_files(files, group, depth)`；`crates/winc-app/src/app/git/commit/list.rs` 加 `file_row`/`commit_file_row_at`，`press.rs` 的命中改用它们。
  - 门禁：`cargo check -p winc-app`
- [x] 1.3 暂存队列：以 `upstream/main:crates/winc-app/src/app/git/commit/staging.rs` 为基准重写 fork 文件，保留 `!entry.is_symlink` 一行；`app/git/diffs.rs` 加 `DiffKind` 别名。
  - 门禁：`cargo check -p winc-app`
- [x] 1.4 命令层：取上游 `crates/winc-editor/src/git/commit.rs` 的 `stage_content`/`unstage`/`discard_unstaged`，删 `restore_worktree`/`rollback_status`/`check_partial_path`/`stage_all_if_empty`；`crates/winc-editor/src/git.rs` 删 `check_index_paths`，取 `crates/winc-editor/src/git/pathspec.rs` 的分批。
  - 门禁：`cargo check -p winc-editor`
- [x] 1.5 回滚：`crates/winc-app/src/app/git/commit/actions.rs` 的 `Rollback`/`WorktreeRollback` 换成 `RollbackTo::{Head,Index}`、`ask_rollback`/`confirm_rollback_to`/`git_rollback`/`status_in`。
  - 门禁：`cargo check -p winc-app`
- [x] 1.6 删除 fork 独有：`CommitRequest.stage_all` 与「暂存全部并提交」确认、`StageJob::AddAll`、`stage_for_commit`、`stage_buffer`/`pending_git_save`、`crates/winc-app/src/app/snapshot/directory_staging.rs` 与 `directory_staging/save_and_commit.rs` 及其 `mod` 声明。
  - 门禁：`cargo check -p winc-app`、`cargo test -p winc-app -- --list | rg directory`
- [x] 1.7 默认值：`crates/winc-app/src/app/git/commit/staging.rs`、`crates/winc-app/src/app/settings.rs:761`、`crates/winc-app/src/winc.rs:947`、`crates/winc-app/src/lib.rs:251` 四处改 `== Some(true)`；启动与新窗口不再 `set_staging`。
  - 门禁：`rg -n 'git_staging_area' crates | rg -v 'Some\(true\)'`
- [x] 1.8 测试：用 `upstream/main` 的 `crates/winc-app/src/app/snapshot/git/commit/staging.rs` 与 `staging/split.rs` 覆盖 fork 的 `directory_staging` 测试位；补 `IndexText` 与 `file_rows` 的单元测试。
  - 门禁：`cargo test -p winc-app -- no_fail`
- [x] 1.9 许可证：取 `be2eb96c` 的 `LICENSE`、`NOTICE`、根 `Cargo.toml`、`VERSION`（`0.2.145`）、设置页页脚与双语文案。
  - 门禁：`cargo test -p winc-app -- settings`、`cargo test -p winc-config`
- [x] 1.10 文档与记录：重写 `.trellis/spec/backend/git-staging.md`，更新 `.agents/skills/winc-merge-upstream/references/fork-features.md`（F09–F12 状态改「上游等价」或「删除」），写 `fork-preservation.md`。
- [x] 1.11 全量门禁：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace --no-fail-fast` 全部通过（1966 passed / 0 failed）。与 `target/baseline/test.log` 相比少 27 项，全部对应被删功能：25 项 `app::snapshot::directory_staging`、2 项 `git::tests` 路径与符号链接拦截。Windows 实机核对待人工执行。提交。

## 阶段 2 A 类第 1–4 批

2026-12-05：第 1 批执行到第 8 条时发现 fork 独立 crate 的基线是 `e7d6fefb` 而非 v0.1.970（见 `research-baseline-gap.md`），依赖缺口的提交无法单独落地。用户决定改由 `12-05-sync-upstream-02441` 阶段 0 整 crate 对齐基线；本阶段 2–4 的 crate 侧随之覆盖，winc-app 侧并入 12-05 批次 A。第 1 批已落地的 6 条提交（分支 `feat/upstream-02145-port`）内容都包含在 v0.2.441 中，分支已删除。

- [ ] 2.1 第 1 批 11 条（独立 crate 单点），每条 `cargo check -p <crate>`。
- [ ] 2.2 第 2 批 12 条（终端/工作区/滚动），注意 `crates/winc-editor/src/document.rs` 顺序。
- [ ] 2.3 第 3 批 4 条（PDF），全在 `crates/winc-preview/src/pdf/**`。
- [ ] 2.4 第 4 批 7 条（渲染字体），与 fork emoji 自绘同文件，逐条手工合并。
- [ ] 2.5 全量门禁 + 提交。

## 阶段 3 A 类第 5 批（语法 DFA）

- [ ] 3.1 取 #24、#23、#13–#21 与 `xtask/src/syntax/**`，删旧 lexer。
- [ ] 3.2 同步 5 处调用点（B 类 #22 的调用侧）与安装器文件关联。
- [ ] 3.3 取 #198、#202、#209、#128，补 fork 的 Astro/日志/latexmkrc 三条识别。
- [ ] 3.4 全量门禁 + 提交。

## 阶段 4 A 类第 6–11 批

- [ ] 4.1 第 6 批 13 条（typeset/Markdown）、第 7 批 7 条（find）、第 8 批 4 条（主题，#143/#126 成对）。
- [ ] 4.2 第 9 批 5 条（设置页）、第 10 批 3 条（Vim）、第 11 批 12 条（#51/#55 暂缓）。
- [ ] 4.3 全量门禁 + 提交 + 合回 `dev`。

## 回滚点

每个阶段一个提交；阶段内单步失败时 `git checkout -- <path>` 回到该步之前，不跨阶段累积未完成改动。

## 取代关系

阶段 2–4 已并入 `12-05-sync-upstream-02441`，后者又由 `12-05-upstream-base-migration`（以 `fcd78edf` 为基线重做自有功能，2026-12-06）取代。
