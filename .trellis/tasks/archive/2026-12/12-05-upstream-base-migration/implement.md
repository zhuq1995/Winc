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
- [x] 2.5 F21：`Shell.window_input` 交接、`put_window` 后 `sync_window_input()`；`snapshot/windows/native_input.rs`。门禁：`cargo test -p winc-app --lib project_switch_transfers_native_hit_test_updates`。
  结果：`project_switch_transfers_native_hit_test_updates` 在 Windows 上实际运行并通过。
- [x] 2.6 F16：macOS `hide_window`、交接时终端前台焦点解除；`terminal/tests.rs`、`events/tests.rs`。门禁：`cargo test -p winc-app --lib handoff_and_hiding_clear_terminal_focus`（Windows 只编译）。
  结果：`app/terminal/tests.rs` 重新接入（`handoff_and_hiding_clear_terminal_focus_without_removing_tabs` 在 Windows 上运行通过，隐藏部分仅 macOS 编译）；`hide_window` 仅 macOS 编译。`app/lifecycle/events/tests.rs` 需要真实事件循环与窗口，dev 中就是未声明 `mod` 的孤儿文件，本轮同样不接入，登记为原有缺口。
- [x] 2.7 F05：多目录参数、转发、`MoveToNewWindow` → 新项目；`location_picker.rs::open_folder`。门禁：`cargo test -p winc-app --lib snapshot::windows`。
  结果：多目录参数经 `Opened.projects` → `open_projects`；`launched`/`opened`/`open_targets`/`open_remote` 用上游签名（`Launch { targets, diffs, merges, token }`、`cli::Target`、`instance::absolute`、diff/merge 参数），目录按 fork 规则各占一个项目；「移到新窗口」不取，文件树的「在新窗口中打开」改为在新的空项目中打开。`snapshot::windows` 24 个通过。
- [x] 2.8 阶段门禁：全量 + F07/F08/F21 原生专项 + musl check + `cargo test -p winc-app -- --list` 核对 F 测试名。
  结果（Windows，`target/baseline/stage2-gates.log`）：`cargo fmt --all --check` 通过；`cargo clippy --workspace --all-targets` 无警告；`cargo test --workspace --no-fail-fast` 2523 passed / 4 failed / 34 ignored，4 个失败与 0.4 的基线失败相同（测试 PATH 中找不到 git）；`cargo check --target x86_64-unknown-linux-musl -p winc-app --all-targets` 通过（仅 `system.rs` 的 `libc::time_t` 弃用警告，上游既有）。F 测试名核对：`snapshot::windows` 24 个通过（`closing_a_wait_window_closes_its_tabs_and_exits`、`closing_and_reopening_the_macos_window_keeps_projects_and_tabs` 仅 macOS 编译）、`snapshot::projects` 14 个、`snapshot::windows::native_input::project_switch_transfers_native_hit_test_updates` 1 个（Windows 实际运行）、`window::tests` 2 个、`terminal::tests` 2 个、`git::worktree::tests` 3 个、`snapshot::workspace::session` 33 个。提交 `8779d137`（窗口层代码）。

## 阶段 3 收尾

- [x] 3.1 保留表：`fork-preservation.md`——F01–F21 每行新基线实现（文件:行）与检查结果；F09/F13 上游等价依据；E10/E11 删除项、随 E02 不带的多窗口用例、原有缺口（events/tests.rs、4 个基线失败）登记。核对中发现提交前的 `save_dirty_documents` 没有等格式化（dev 有），已补回（F15）。
- [x] 3.2 文档：`fork-features.md`（定位基线、E02/E03/E05/E07/E08 状态、新增 E09–E11、F01/F02/F05/F06/F07/F09/F10/F13/F15/F17/F20 实现与契约、已移植节改为历史说明）、`fork-maintenance.md`（基线迁移条目、窗口层承载结构）、`SKILL.md`（建议方案与 3.8 基线迁移流程）、`windows-packaging.md`（与 `package.ps1` 核对，无需改）、`.trellis/spec/backend/window-projects.md`、`git-staging.md`（`DiffKind`、`hunk_inclusions`、`CommitOverflow`、`draw_body` 签名）。
- [x] 3.3 reviewer 子代理只读评审分支相对 `fcd78edf` 的全部提交。结果：两条高严重度已修（`save_with_notes` 失败时清除 `deferred_close`、结束后 `resume_deferred_close`；`cancel_format`/`cancel_all_formatting` 清除 `saving`），两条中严重度已修（后台项目上的推迟关闭先经 `Request::Focus` 要回窗口，`put_window` 再恢复），其余为按设计或上游措辞，不改。门禁：`cargo clippy -p winc-app --all-targets` 无警告，`cargo test -p winc-app --lib` 928 passed / 4 failed（基线既有）。
- [x] 3.4 合回：合并提交 `2857da37`（`git read-tree --reset -u feat/upstream-base` 使索引等于分支树）。门禁：`git diff --stat feat/upstream-base dev` 为空；`git merge-base --is-ancestor fcd78edf dev` 成立；合回后全量门禁（`target/baseline/stage3-merge-gates.log`）：fmt EXIT=0、clippy 无警告、`cargo test --workspace --no-fail-fast` 2523 passed / 4 failed（基线既有）/ 34 ignored、musl check 通过。
- [x] 3.5 删除已合入 dev 的分支：`feat/upstream-base`、`feat/upstream-02441-port`、`feat/upstream-02145-staging`。`merge/upstream-main`（da601852，未合入 dev）与 `stash@{0}`「merge/upstream-main 回填（F09–F15）」保留，等用户决定。推送 `dev` 等用户授权（`origin/dev` 在 `0ff66018`，本地 dev 领先 1288 个提交，绝大多数是随基线进入的上游历史；fork 自己的提交见 `git log --oneline fcd78edf..dev`，共 99 个）。
- [x] 3.6 11-27、11-30、12-05 的 `implement.md` 已记录取代关系，四个任务 `task.py archive --no-commit` 后一并提交；journal 记录见 `.trellis/workspace/zhuq/journal-1.md`。

## 回滚点

- 每步一个提交；单步失败在该步内 `git checkout -- <path>` 回退。
- 阶段失败在 `feat/upstream-base` 上回退到上一阶段末尾；`dev` 在 3.4 前不动。
