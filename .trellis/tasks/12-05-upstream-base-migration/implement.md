# 执行计划

每步完成后跑该步的门禁；每个阶段末跑全量门禁并提交。实施由主会话完成（本机子代理无法运行 cargo），评审用 `trellis-check`/reviewer 子代理只读核对。

门禁命令：

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace --no-fail-fast
cargo test -p winc-app -- --list | rg '<测试名>'
cargo check --target x86_64-unknown-linux-musl -p winc-app --all-targets
cargo test -p winc-app --lib project_switch_transfers_native_hit_test_updates
cargo test -p winc-app --lib closing_the_shared_window_
```

## 阶段 0 准备

- [x] 0.1 提交本任务产物与两份研究报告到 `dev`；`task.py start 12-05-upstream-base-migration`。
- [x] 0.2 `git switch -c feat/upstream-base fcd78edf`；核对 `git status` 干净、`git rev-parse HEAD` = `fcd78edf`。
- [x] 0.3 基线提交：`git checkout dev -- .trellis .agents .pi AGENTS.md README.md README.zh-CN.md`；删除 E01/E04/E06/E09 文件；`release/windows/package.ps1`、`release/README.md` 重放 fork 改动；提交「chore: 以 v0.2.441 为基线并恢复 fork 仓库级差异」。
  - 门禁：`git diff fcd78edf HEAD --stat -- crates` 为空；`git ls-files .trellis .agents .pi | wc -l` 与 dev 一致。
- [x] 0.4 基线全量门禁：fmt、clippy、`cargo test --workspace --no-fail-fast`（日志 `target/baseline/test-v02441-base.log`，记录 passed/failed 作为新基线）；musl check。
  - 结果：提交 `773985d5`；fmt/clippy 通过；基线日志里 4 个 winc-app 用例在 Windows 失败（`git_repository_log::repository_log_uses_the_selected_tree_root`、`workspace::watch::{git_status_rechecks_recover_missed_notifications, deleting_the_repository_removes_the_commit_view, focus_rechecks_git_with_a_live_local_watcher}`）：上游测试用 `Formatter` 的 `PATH` 固定为 `/usr/bin:/bin:/usr/sbin:/sbin`（`startup.rs::formatter`），`spawn_git` 用同一个 Shell 找 `git`，Windows 上找不到 → 「未找到 Git」。上游 CI 只在 Unix 运行这些用例。musl check 留到阶段 2 末尾。
  - 上游已知差异：`.cargo/config.toml` 的 `+crt-static` 使 MSVC 测试静态链接；首次全量编译较久，后台运行。

## 阶段 1 非窗口层（依赖少、补丁小）

- [x] 1.1 winc-editor F12/F17：`crates/winc-editor/src/git.rs` 加 `Entry.is_symlink`；`git/parse.rs` 加 `SYMLINK_MODE` 与解析；`test_util.rs::quiet`、`git/tests/fixtures.rs` autocrlf、各测试 `quiet(...)` 包装。门禁：`cargo test -p winc-editor`。
- [x] 1.2 F11：`app/git/commit/state.rs::stages_by_hunk`、`picks.rs` 两处 `is_symlink`、`app/diff.rs` 提示、`git-stage-partial-symlink` 双语、测试 `symbolic_links_have_no_partial_staging_controls`。门禁：`cargo test -p winc-app --lib snapshot::git`。
- [x] 1.3 F14：`MenuCommand::LocationCopyName`、位置菜单、`run.rs`、`git-location-copy-name` 双语、`location_menu_copies_the_selected_worktree_name`。门禁：`cargo test -p winc-app --lib location_picker`、`cargo test -p winc-i18n`。
- [x] 1.4 F15：`app/editor/format.rs` 作业号（`next_id`、`Running.job`、`Outcome`、`save_id`）、`a_stale_format_result_is_discarded`、snapshot。门禁：`cargo test -p winc-app --lib format`。
- [x] 1.5 F09 补充与 F12 补充：提交前后台重读状态、`rollback_busy()`；核对上游 `changes.rs` 的改动检测后决定 `index_changed`；`flip_staged`。门禁：`cargo test -p winc-app --lib snapshot::git::commit`。
- [x] 1.6 F17 app 侧：`CommitRow::path_label` 与 `commit_row_labels_use_forward_slashes`、`snapshot/git.rs` autocrlf。门禁：`cargo test -p winc-app --lib commit_row_labels`。
- [x] 1.7 阶段门禁 + 提交（每步一个提交）。提交：`3f2547d5`（winc-editor F12/F17）、`b793cb73`（F11）、`943dd589`（F14）、`5289a8f3`（F15）、`f386700c`（F12 改名翻转 + 行号栏以暂存区为基准）、`c0468cc0`（F17 app 侧）。clippy 无警告；`cargo test -p winc-app -p winc-editor` 1484 passed / 4 failed（即 0.4 的 4 个基线失败）；`cargo test -p winc-i18n` 9 passed。
  - 未重做：F09 补充项「提交前后台重读状态」「`rollback_busy()`」不在 F09 契约内，保留表登记为未重做；F15 的关闭流程接入（`deferred_close`/`resume_deferred_close`）在 2.3 完成。

## 阶段 2 窗口层

- [x] 2.1 F01 核心：`lifecycle/window.rs` 的 `Shell`/`take_window`/`put_window`/`take_window_state`/`put_window_state`/`has_window`/`projects_width`；`winc.rs` 的 `Project`、`Shared.projects`、`activate` 交接、`resumed` 只为当前项目建窗、`new_window` 不建窗、`refresh_shared`；`app.rs`/`startup.rs` 字段；`lib.rs` `Opened.projects`；`window/tests.rs` 两个交接测试；`snapshot/windows.rs` 骨架改单窗口。门禁：`cargo check --workspace --all-targets`、`cargo test -p winc-app --lib snapshot::windows`、`window::tests`。
  结果：31 个窗口层文件按 base `e7d6fefb` / ours `fcd78edf` / theirs `dev` 三方合并（`git merge-file`），69 处冲突按 `research/upstream-base-migration-inventory.md` 的结构映射逐个取上游或 fork；`Shell`/`ShellState` 与交接函数在 `app/lifecycle/window.rs`（`Shell.renderer: FrameRenderer`，`lifecycle.rs` 的 `FrameRenderer` 别名改为 `pub(crate)`），`Winc::activate` = 上游（`lsp.focus`、`activations`、`active_at`）+ fork 的 `take_window`/`put_window`/`wake_window`/`projects_reveal`；`Quitting` 用上游 `{asking, rest, agreed}` 加 fork 的 `active`。上游「标签移到新窗口」整套删除（`Action::MoveToNewWindow`、`MenuCommand::MoveToNewWindow`、`tab_windows.rs`、`tab_menu` 的 `movable` 参数、`cmd-move-to-new-window`、`workspace-move-saving-*`）；`Request::NewWindowFile(PathBuf)` 在 fork 中表示「新建一个空项目并在其中打开文件」（`open_tree_entry_in_new_window`）。`window::tests` 2 个通过；`snapshot::windows` 24 个通过（另有 2 个仅 macOS 编译）。
- [x] 2.2 F02/F04/F03：`layout.rs`、`theme.rs`、`view.rs`、`view/workspace/projects.rs`、`input/mouse/{regions,target,click,drag}.rs`、`mouse.rs`、`scroll/wheel.rs`、`workspace-projects-start-page`；`snapshot/projects.rs`。门禁：`cargo test -p winc-app --lib snapshot::projects`、`layout::tests`、`winc::tests::project_names`。
  结果：`view/workspace/projects.rs`、`snapshot/projects.rs`、`snapshot/windows/native_input.rs` 取 dev 版并按上游 API 修正（`rect_clipped` 参数顺序、`Font::ui`、`OffscreenRenderer`）；`keyboard.rs` 恢复 `cancel_drag_on_escape`；上游 `layout/tests.rs` 中把整批布局测试移走（上游新位置），fork 只加过 `Layout::compute` 首参，取上游。`snapshot::projects` 14 个通过。
- [x] 2.3 F06/F07：`closing.rs`（`CloseProject`、`request_close_project`、`defer_close`/`resume_deferred_close`、非 macOS `request_close_window` → `request_quit`）、`winc.rs`（`close_project`、`settle_projects`、`Quitting.active`、`advance_quit`、`ask_to_quit`、`quit_in_progress`）、`events.rs`、`files.rs::Pick::SaveAsClosing`、`format.rs::save_with_notes`、`worktree.rs::confirm_remove_worktree`、`keymap/action.rs`、`cmd-close-project`、`terminal-close-project-confirm-*`；`snapshot/windows.rs` 的关闭/退出用例、`worktree/tests.rs`。门禁：`cargo test -p winc-app --lib closing_`、`cargo test -p winc-app --lib worktrees_are_created_removed_and_pruned`。
  结果：`Pick::SaveAsClosing` 不重做——上游用 `closing.continuation` 区分「另存为后继续关闭」，fork 只在取消或保存失败且 `continuation` 存在时清 `deferred_close`；上游新增的关闭前确认（`confirm_close`）在用户发起的入口询问：`ask_quit`（上游原文）、`request_close_window`（macOS 临时窗口问 `CloseWindow`，非 macOS 问 `Quit` 后 `request_quit`）；`finish_close` 的 `CloseProject` 臂加 `leave_lsp()`；上游「窗口中是项目时把「关闭目录」改名为「关闭项目」」的改名块删除，`MenuCommand::CloseProject` 在 fork 专指 F06（标签 `menu-close-project`，映射 `Action::CloseProject`，项目菜单在 `action_available` 时列出）；`keymap/action/list.rs` 的 `ACTIONS` 加 `CloseProject`；`confirm_remove_worktree` 去掉上游的「没有窗口时直接移除」回退（无窗口的项目也要确认）；`terminal-close-project-confirm-*` 三条双语键补回 `terminal.ftl`。`closing_*` 与 `worktree::tests` 3 个通过。
- [x] 2.4 F08：`restore_folderless_project`、`restore_windows`、`remember_windows`、`exiting` 顺序、`is_blank`/`blank_window`、`session.rs::new_window`；`snapshot/workspace/session.rs`。门禁：`cargo test -p winc-app --lib snapshot::workspace::session`、`folderless_backups_restore_beside_the_last_folder`。
  结果：`restore_windows` 复用空白开始页项目，其余目录各发 `Request::NewWindow(Some(folder))`，最后 `Focus(first)`；`Self::is_blank` 取 dev 版；`Opened.projects` 由 `open_targets` 收集已打开的目录，`run()` 在 `winc.add` 后调用 `restore_folderless_project` 与 `open_projects`。`snapshot::workspace::session` 33 个通过（含上游新增的 `confirm_close_asks_before_quitting_or_closing_the_window`）。

## 阶段 3 收尾

- [ ] 3.1 保留表：F01–F21 每行填新基线实现与检查结果；上游等价项写依据；删除的上游多窗口用例与 fork 测试登记。
- [ ] 3.2 文档：`fork-features.md`（定位、E 登记、F17/F20 契约、已移植节）、`fork-maintenance.md`、`SKILL.md`、`windows-packaging.md`、`.trellis/spec/backend/window-projects.md`、`git-staging.md`。
- [ ] 3.3 reviewer 子代理只读评审分支相对 `fcd78edf` 的全部提交。
- [ ] 3.4 合回：`git switch dev`、`git merge --no-ff feat/upstream-base`，冲突按分支树解决；门禁：`git diff --stat feat/upstream-base dev` 为空、`git merge-base --is-ancestor fcd78edf dev`；合回后再跑一次全量门禁。
- [ ] 3.5 推送 `dev`、删除试验分支与 `feat/upstream-02441-port`、`feat/upstream-02145-staging`、`merge/upstream-main`；核对远端。
- [ ] 3.6 11-27、11-30、12-05 的 `implement.md` 记录取代关系后 `task.py archive`；journal；最终报告。

## 回滚点

- 每步一个提交；单步失败在该步内 `git checkout -- <path>` 回退。
- 阶段失败在 `feat/upstream-base` 上回退到上一阶段末尾；`dev` 在 3.4 前不动。
