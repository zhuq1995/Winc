# 上游基线迁移清单：非窗口层 fork 功能（F09–F18、F20、i18n、打包）落在 fcd78edf 上

| 项 | 值 |
| --- | --- |
| 当前分支 | `dev`（`0ff66018`） |
| 目标基线 | `fcd78edf`（upstream/main，v0.2.441） |
| 上一次移植基线 | v0.2.145 = `4b821907`（tag 对象 `f8b9055b`，2026-11-29） |
| 功能清单 | `.agents/skills/winc-merge-upstream/references/fork-features.md` |
| 窗口层（F01–F08、F16 交接、F21） | 另见 `upstream-base-migration-inventory.md`，本文只覆盖 F16 的 macOS 句柄与终端焦点 |
| 范围 | `crates/winc-app` 非窗口层、`crates/winc-editor` 的 F12/F17 差异、`crates/winc-i18n`、`.github`、`release/` |

行号约定：无前缀 = `dev` 工作树；`fcd78edf:path:N` = 该版本行号（`git show fcd78edf:<path>`）。diff 统计来自 `git diff --numstat dev fcd78edf -- <path>`，另注明的除外。

基线事实：`crates/winc-core/src/diff/staging.rs`、`crates/winc-editor/src/git/commit.rs`、`crates/winc-editor/src/git/pathspec.rs` 在 dev 与 `fcd78edf` 之间无差异。`crates/winc-editor` 其余差异 = F12（`git.rs` 0/4、`git/parse.rs` 5/23）+ F17（`test_util.rs` 0/14 及 `quiet(...)` 包装，各测试文件 1/1～10/15）+ 6 个上游已删的死文件（`document/encoding/tests.rs` 0/144、`editing/search/matcher.rs` 0/626、`git/proxy.rs` 0/263、`git/proxy/tests.rs` 0/144、`workspace/project_search/{matches,scan}.rs` 0/236、0/338）。

---

## 1. F09 真实索引提交 / CommitScope

### (a) dev 实现

| 文件 | 符号 | 说明 |
| --- | --- | --- |
| `crates/winc-app/src/app/git/commit/state.rs:449-470` | `CommitScope::{Staged(usize), All(usize), Nothing}`、`CommitScope::of(&Status)` | `All(changed)` 按未暂存条目数 `unstaged.is_some()` 计数 |
| `crates/winc-app/src/app/git/commit/actions.rs:344` | `confirm_commit_and_push` | → `git_commit_request(CommitRequest{sync:Some(false)})` |
| `actions.rs:361` | `confirm_commit_scope(root, request, scope)` | → `UserEvent::GitCommitConfirmed(root, request)` |
| `actions.rs:427/:434/:438` | `confirmed_commit` / `git_commit` / `git_commit_resume` | 入口 |
| `actions.rs:447-503` | `git_commit_request(&mut self, request: CommitRequest)` | busy→return；`staging_active()||other_staging_active()` → `commit_queued = Some(request)`；`rollback_busy()` :458；非暂存区视图：push/sync 未确认 → `confirm_commit_scope`，否则 `set_commit_follow_up` + `reformat_first(None)||check_todo_first()` 后 `git_commit_picked`；暂存区视图：**后台重读 `git.status`**，`Outcome::CommitStatus(result, root, request)` :502 |
| `actions.rs:511-521` | `set_commit_follow_up` / `clear_commit_follow_up` | 写 `push_after`/`sync_after` |
| `actions.rs:506` | `commit_with_status(root, request, status)` | 与上游 `commit_attempt` 同构的范围判定（`held`/`others`/`all`/`own`），`if !own && !all && others.is_empty()` 闪提示 |
| `actions.rs:712-818` | `ask_rollback` / `rollback_busy` :728 / `status_in` / `confirm_commit_rollback` / `confirm_rollback_to(paths, to: RollbackTo)` :787 / `git_rollback(paths, to)` :818 | F10 回滚 |
| `state.rs:250-258` | `expand_to(dir)` | dev 独有，用于 `app/git/log/tree.rs:160`（dev 独有文件） |
| `crates/winc-editor/src/git.rs` `Git::commit_status`、`git/commit.rs` `Git::commit_with` | — | 与 `fcd78edf` 相同 |

### (b) 上游 fcd78edf

| 项 | 上游位置 | 对比 |
| --- | --- | --- |
| `CommitScope` | `fcd78edf:crates/winc-app/src/app/git/commit/state.rs:439-459`：`All(tracked)` 按 `!e.untracked()` 计数 | 语义相同：有暂存→`Staged`；无暂存且有已跟踪改动→`All`；否则 `Nothing`。只有 `All(n)` 的 n 口径不同（影响确认文案中的数字） |
| 提交入口 | `fcd78edf:.../commit/actions.rs:380 confirm_commit_and_sync`、`:385 confirm_commit_then(sync)`（`git-commit-push-confirm-scope` 询问后 `UserEvent::GitCommitAndPush/GitCommitAndSync`）、`:459 git_commit`、`:467 git_commit_resumed`、`:475 commit_attempt` | `commit_attempt`：busy→return；`staging_active()||other_staging_active()` → `commit_queued = true`（**bool**）；`reformat_first()||check_todo_first()`；`if !staging() { return self.git_commit_picked() }`；使用**缓存的 `self.git.status`**；`CommitOptions{all, amend, sign_off, no_verify}` → `git.commit_with(root,&message,options)` :570；其他仓库循环 :579 |
| 推送/同步意图 | `CommitState::push_intent` + `drop_push_intent()`（`git_commit` :461-463、`git_commit_resumed` :469-471） | 上游把意图放在状态上，所以 `commit_queued: bool` 足够；dev 把意图装进 `CommitRequest{sync, confirmed}` |
| 不弹暂存确认 | `commit_attempt` 直接按 scope 走 `git commit --all` | 与 F09 契约一致 |

### (c) 补丁规模

`git diff --numstat dev fcd78edf`：`commit/actions.rs` 202/240、`commit/state.rs` 24/35；dev 相对 v0.2.145（`git diff --numstat 4b821907 dev`）：`actions.rs` 240/202、`state.rs` 35/24、`app/git/commit.rs` 231/253。

F09 核心（CommitScope、真实索引、`--all`、不弹确认）= 上游等价，补丁 0。dev 独有、可选重做的部分：

| 片段 | 行数（约） | 说明 |
| --- | --- | --- |
| 提交前后台重读状态（`git_commit_request` :483-502 + `Outcome::CommitStatus` + `poll_commit` :890 → `commit_with_status` :909） | +60 | 上游直接用缓存 `self.git.status`；bfe4afe9 为 STATUS_LIST 截断/外部索引变化加的保护 |
| `rollback_busy()` 守卫（fn :728-735，调用 :458、:788、`last.rs:111`、`menu.rs:89/:315`） | +12 | 回滚进行中不再发起提交/回滚 |
| `expand_to(dir)` | +9 | 只被 dev 独有的 `app/git/log/tree.rs` 使用；上游无日志树则不需要 |

### (d) 风险

- `All(n)` 的 n 口径不同：上游数 `!untracked()` 的条目，dev 数 `unstaged.is_some()` 的条目；有暂存改动时已走 `Staged`，差异只影响 `All` 确认文案中的数字。
- 去掉后台重读后，`CommitScope::of(status)` 依赖缓存状态的新鲜度；若接受上游行为，更新 F09 契约文案「提交取索引」的检查项即可。
- `commit_queued` 类型变化影响 `staging_finished`（见 F12）。

## 2. F10 暂存区默认关闭与 ＋／− 按钮

### (a)(b) `== Some(true)` 默认值位置

| 端 | 位置 | 操作符 |
| --- | --- | --- |
| dev | `crates/winc-app/src/app/git/commit/staging.rs:131` `apply_staging_view`：`let on = self.config.git_staging_area == Some(true);` | `== Some(true)` |
| dev | `crates/winc-app/src/app/settings.rs:763`（读 `Setting::GitStagingArea`）、`:833`（写 `Some(on)`） | `== Some(true)` |
| dev | `crates/winc-app/src/app/git/commit.rs:1010` `CommitState::new` → `staging: false`；`fn staging(&self)` :953 | 缺省关闭 |
| dev | `app/settings/adopt.rs:78` 调用 `apply_staging_view`；`winc.rs`、`lib.rs` **没有** `git_staging_area` 引用（任务描述中的「四处」不成立，dev 为 3 处） | — |
| fcd78edf | `fcd78edf:crates/winc-app/src/app/lifecycle/startup.rs:21` `let staging = config.git_staging_area == Some(true);`，`:230 git.commit.set_staging(staging)` | `== Some(true)` |
| fcd78edf | `fcd78edf:crates/winc-app/src/app/settings/switches.rs:73` 读 `Setting::GitStagingArea => self.config.git_staging_area == Some(true)`，`:195` 写 `Some(on)`，`:255-257` `if setting == GitStagingArea { self.apply_staging_view() }` | `== Some(true)` |
| fcd78edf | `fcd78edf:crates/winc-app/src/app/git/commit/staging.rs:216 toggle_staging_area` → `settings_toggle(Setting::GitStagingArea)`；`:223 apply_staging_view`（:224 `== Some(true)`） | `== Some(true)` |

两边都是 3 处、同一操作符、缺省关闭。winc-config：`config.rs:349 pub git_staging_area: Option<bool>`，`fields.rs:880 bool_field!("stagingArea", git_staging_area)`（相同）。

### UI 入口

| 项 | dev | fcd78edf |
| --- | --- | --- |
| `CommitTarget` | `app/git/commit.rs:502`：`StageFile(usize,bool)`、`GroupStage(CommitGroup)`、`DirStage(usize,bool)` :574 | `app/git/commit.rs:476 enum CommitTarget`：`StageFile(usize,bool)` :488、`GroupStage(CommitGroup)` :491、`DirStage(usize,bool)`、`OtherGroupStage`、`OtherDirStage`、`History(HistoryTarget)`、`StashDropAll`、`CollapseAll` |
| 行尾按钮 | `view/git/commit.rs:778 file_action_targets(app, group, index) -> [CommitTarget; 2]` | `view/git/commit/actions.rs:68 file_row_actions(app, group, index) -> RowActions`（:75 `(true, Some(Staged)) => &[open, StageFile(index,false)]`，:76 `(true,_) => &[revert, open, StageFile(index,true)]`），`:86 dir_row_actions`、`:97 group_row_actions`、`:147 other_dir_actions` |
| 目录批量 | `app/git/commit.rs:339 pub fn dir(&self, group, dir) -> &[usize]` | `fcd78edf:crates/winc-app/src/app/git/commit.rs:313 pub(crate) fn dir(&self, group, dir) -> &[usize]` |
| `stage_paths` | `commit/staging.rs:35` | `commit/staging.rs:39`（逻辑相同，dev 多一行 `self.git.changes.index_changed(touched…)`，见 F12） |
| 按键 | dev `press.rs`（`browse` 标志、`FileIn`） | `press.rs:15/58/287/311` 处理 `StageFile`/`GroupStage`/`DirRevert` |
| 菜单 | dev `menu.rs` | `menu.rs:136-137` `CommitChangeList`/`CommitStagingArea`，`:277-278` 切换 |
| 回滚 | `git_rollback(paths, to: RollbackTo)`，`RollbackTo::Index`→`discard_unstaged` | `actions.rs:15-20 enum RollbackTo { Head, Index }`，`git-rollback-confirm-detail-index`（`fcd78edf:crates/winc-i18n/locales/en-US/git.ftl:482`） |

### (c)(d) 结论

上游等价，补丁 0。`git diff --numstat dev fcd78edf`：`app/git/commit.rs` 259/233、`view/git/commit.rs` 被目录 `view/git/commit/{actions,history,worktrees}.rs` 取代。风险：dev 的悬停提示 `menu-commit-roll-back`（`view/workspace/panel.rs:998`）在上游改用 `git-commit-revert-folder` / `menu-git-roll-back-change`（`fcd78edf:crates/winc-app/src/view/workspace/panel.rs:1117-1128`），F10 文案需改键名。

## 3. F11 部分暂存边界

| 项 | dev | fcd78edf | 差异 / 需重做 |
| --- | --- | --- | --- |
| `stages_by_hunk` | `state.rs:477` `!entry.conflicted() && !entry.is_dir && !entry.is_symlink && staged != Deleted && unstaged != Deleted` | `state.rs:463-469` 无 `!entry.is_symlink` | +1 行，依赖 winc-editor `Entry.is_symlink` |
| `toggle_hunk` | `picks.rs:314`，:320 `if entry.is_symlink \|\| hunk >= all.len() { return; }` | `picks.rs:328` 只检查 `hunk >= all.len()` | +1 条件 |
| `toggle_line` | `picks.rs:344`，:351 `if entry.is_symlink { return; }` | `picks.rs:358` 只 `all.get(hunk)` | +2 行 |
| `toggle_diff_part` | `app/diff.rs:514`，`Compare::{Working,Staged,Head}`；:536-540 `if winc_backend::fs::is_symlink(&entry.path) { self.flash(t!("git-stage-partial-symlink", name)); return; }` | `fcd78edf:crates/winc-app/src/app/diff.rs:491 toggle_diff_part(hunk, line: Option<StageLine>)`：:502 `if !stages_by_hunk(&entry) { return; }`，:517 `let kind = self.active_diff_kind(); if kind != DiffKind::Whole { self.toggle_split_part(...); return; }` | 上游用 `DiffKind{Whole,Unstaged,Staged}` 替代 dev 的 `Compare`；需在 :502 之后加 5 行闪提示（或改为在 `toggle_diff_part` 入口统一提示） |
| 历史差异隐藏暂存控件 | `state.rs:113 hunk_inclusions(entry, view, compare)`：`Compare::Head => {}`，`_ if !self.staging \|\| !stages_by_hunk(entry) => Vec::new()`；`view/diff.rs:645`、`:1126 if !inclusions.is_empty()` | `state.rs:112 hunk_inclusions(entry, view, kind: DiffKind)`：`Whole => {}`，`Unstaged => vec![Pick::Skip; n]`，`Staged => vec![Pick::Apply; n]`；`view/diff.rs:794-797`、`:1315` | 等价 |
| 整文件暂存保留链接模式 | 上游 `stage`/`unstage`（`winc-core/src/diff/staging.rs` 相同） | 同 | 等价 |
| winc-editor 解析 | `git.rs` `Entry.is_symlink`（+4，文档「fork 独有：部分暂存不提供符号链接的块／行操作，依赖这一项（F12）」）；`git/parse.rs` `const SYMLINK_MODE: &[u8] = b"120000";`，`entry(path, from, xy, is_symlink)`，`modes.contains(&SYMLINK_MODE)` | 无 | numstat `git.rs` 0/4、`parse.rs` 5/23（−23 为 dev 的 `splitn` 重排 vs 上游 `nth(6)`/`nth(7)`）；净 +6/−2 |
| i18n | `git-stage-partial-symlink` en `git.ftl:387`、zh `git.ftl:310` | 无 | +2 |
| 测试 | `snapshot/git/commit/staging.rs:674 symbolic_links_have_no_partial_staging_controls` | 无 | +~40 |

`git diff --numstat dev fcd78edf`：`app/diff.rs` 256/175、`view/diff.rs` 294/130、`picks.rs` 90/90（相对 v0.2.145 为 45/45，其余为上游新增 `Checks`/`PickedCommit::push_whole`/`staged_deletion`）。

注意：F11 契约列出的测试 `whole_staging_and_unstaging_preserve_the_link_mode_and_target` 在 dev 的 `crates/` 下不存在（`grep -rln` 无结果），清单需删去或补写。

风险：上游 `DiffKind` 拆分视图（60006a19）下 `toggle_split_part` 走 `take_hunk(&index,&disk)` / `drop_hunk(&head,&index)`，符号链接在拆分视图中的块/行操作也要被 `stages_by_hunk` 拦住——加守卫后 `toggle_diff_part:502` 已覆盖。

## 4. F12 暂存队列与 IndexText

`git diff --numstat dev fcd78edf -- crates/winc-app/src/app/git/commit/{staging,state,list,press}.rs`：`staging.rs` 155（+131/−24 vs v0.2.145）、`state.rs` 24/35、`list.rs` 587（全部为上游新增 `CommitOverflow`/`commit_rows_version`/`active_commit_overflow`/`select_commit_file` 等，无 fork 逻辑）、`press.rs` 127（上游 `History`/`Worktrees`/`QuietRepositories` 取代 dev `browse` 标志）。

| 项 | dev | fcd78edf | 结论 |
| --- | --- | --- | --- |
| `StageJob::{Add,Remove,Part}`、`push_staging`（Add/Remove 合并）、`pump_staging` | `commit/staging.rs` | 同名同逻辑；上游 `Part` 多 `kind: DiffKind` | 等价 |
| `write_part` | `on ? stage(&index,&index,&disk) : unstage(&head,&index,&index)` | `(Whole,true)=>stage(&head,&index,&disk)`，`(Whole,false)=>unstage`，`(Unstaged,_)=>take_hunk(&index,&disk)`，`(Staged,_)=>drop_hunk(&head,&index)` | 上游等价 + 扩展 |
| `staging_finished` | `commit/staging.rs:242`，root 守卫 `if self.git.root.as_deref() != Some(root) { return; }`，`commit_queued: Option<CommitRequest>` → `git_commit_request(request)` | 同样 root 守卫；`drop_push_intent()`；`notify_with(NoticeKind::Error, …, git_trust_action)`；`commit_queued: bool` → `git_commit_resumed()` | 等价（意图载体不同，见 F09） |
| `CommitState::index: HashMap<PathBuf, IndexText>`、`sync_index_texts`、`index_text_arrived`（version + root + `!staging_active()`）、`index_version` | `state.rs`（`#[allow(dead_code)] index_text`） | 同 | 等价 |
| `flip_staged`（`staging.rs`，上游 :419-447） | stage：`(_, Change::Renamed) => Change::Renamed`，且 `if unstaged == Change::Renamed { touched.extend(entry.from.clone()) }`（改名一起暂存旧路径的删除）；unstage：`if staged == Change::Renamed { touched.extend(entry.from) }`（「仅暂存侧改名时一并取消原路径的暂存；工作区侧改名保留在磁盘上」） | stage 从不扩展 `from`；unstage 总是 `touched.extend(entry.from)` | **需重做** +~8 行（bfe4afe9） |
| `stage_paths` 末尾 | `self.git.changes.index_changed(touched.iter().cloned())`；`Changes::index_changed` 在 `app/git/changes.rs:214-220`（清 `bases`/`pending`/`marks`/`computing`） | 上游 `changes.rs` 无 `index_changed`（dev→fcd78edf `changes.rs` 239/126，改动检测已重构） | **需核对**：+1 调用 + 7 行函数，或确认上游改动检测在索引变化后自行失效 |

## 5. F13 复制分支名 — 上游等价

| 项 | dev | fcd78edf |
| --- | --- | --- |
| 枚举 | `app/git/branch.rs:42 BranchOp::CopyName` | `app/git/branch.rs:42 CopyName`；另有 `TagOp::CopyName` :84/:97/:108 |
| 分组 `GROUPS` | :50-55 五组，`[BranchOp::CopyName]` 单独末组 | :51-56 四组，`[Rename, CopyName, Delete]` 末组 |
| 文案 | `label` :67 `t!("git-branch-copy-name")` | 同；`fcd78edf:crates/winc-i18n/locales/en-US/git.ftl:124 git-branch-copy-name = Copy Branch Name`、`:128 git-tag-copy-name = Copy Tag Name` |
| 当前分支可用 | :323 `_ if branch.current => matches!(op, NewFrom \| Rename \| CopyName)` | :380-385 同 |
| Git 忙碌可用 | :340 `BranchOp::CopyName => true` | 同 |
| 执行 | :540 `BranchOp::CopyName => self.set_clipboard(name, false)` | :591-594 `self.flash(t!("git-branch-copied", name = name.as_str())); self.set_clipboard(name, false);` |
| 剪贴板 | `app/editor/editing.rs:455 set_clipboard(&mut self, text: String, whole_line: bool)`，`false` = 无换行 | 同签名 |

菜单入口、忙碌可用、复制真实名称、无换行、不切分支全部一致；上游多一条「已复制」闪提示。补丁 0；dev 的 `app/git/branch/tests.rs:115-149`（`branch_ops_are_grouped_with_separators`、`copy_branch_name_stays_enabled_while_busy`）需按上游四组布局改写（上游 `branch/tests.rs` 已在 801a5d36 删除）。

## 6. F14 复制工作树名 — fork 独有，上游无

dev：`app/input/context_menu.rs:141 MenuCommand::LocationCopyName`，:482 label `t!("git-location-copy-name")`；`context_menu/present.rs:704-718` `MenuTarget::Location(_, worktree)` 菜单 `vec![LocationNewWindow(true), LocationReveal(true), LocationCopyName(true)]` + Remove/Prune/Forget；`context_menu/run.rs:296-301` `LocationCopyName => { let name = winc_editor::git::repo_name(&path); self.set_clipboard(name, false); }`；测试 `app/git/location_picker/tests.rs:47`（`location_menu_copies_the_selected_worktree_name`）；i18n en `git.ftl:485`、zh `git.ftl:390`。引入提交 9007ce24（2026-11-11），bfe4afe9/50d77766 调整。

上游 `fcd78edf`：`context_menu/` = `checks.rs labels.rs menu_icon.rs menus.rs popup.rs present.rs run.rs tests.rs`；无 `LocationCopyName`、无 `location-copy`、无 `repo_name` 调用，只有 `MenuCommand::CopyFileName` :136。位置行菜单构造在 `fcd78edf:crates/winc-app/src/app/git/location_picker.rs:620 pub(in crate::app) fn location_row_menu(&self, path: &Path, worktree: Option<usize>) -> Vec<MenuEntry>`（prunable → `[LocationPrune, idle]`；否则 `[LocationNewWindow,true]`，`LocationReveal`（非远程），`LocationThisWindow`（非当前），`LocationMerge`，`LocationRemove`，`LocationForget`）；执行在 `run.rs:522-536 MenuTarget::Location(path, worktree)`。`winc_editor::git::repo_name(main: &Path) -> String` 上游仍存在（`fcd78edf:crates/winc-editor/src/git/worktree.rs:52`）。

重做补丁：`context_menu.rs` +3（变体 + label）、`location_picker.rs:620` +1（菜单项）、`run.rs` +4、i18n +1×2、测试 ~15 → **约 +25 行**。风险：上游位置行菜单由 `location_row_menu` 统一构造（dev 在 `present.rs`），插入点改变；`MenuTarget::Location` 带 `worktree: Option<usize>`，测试要同时覆盖主工作树与附属工作树。

## 7. F15 格式化作业号 — fork 独有

| 项 | dev `crates/winc-app/src/app/editor/format.rs` | fcd78edf 同文件 |
| --- | --- | --- |
| `Outcome` | :32 `(DocumentId, u64, Result<Formatted, FormatError>)` | :32 `(DocumentId, Result<Formatted, FormatError>)` |
| `FormatState` | `saving: HashMap<DocumentId, u64>` :70，`next_id: u64` :72，`fn next_id(&mut self) -> u64` :128，`saving_document(id)` :134 | 无 |
| `Running` | `job: u64` :91 | 无 |
| 发送 | `:530 let job_id = self.format.next_id()` … `:553 sender.send((id, job_id, result))` | 无 |
| 接收 | `:676 while let Ok((id, job, result)) = receiver.try_recv()`，`:683 while self.format.saving_document(id)` 阻塞等保存 | `:670 poll_formatting`：合并 `planning: Vec<(DocumentId, bool)>` 后 `while let Ok((id, result)) = receiver.try_recv() { self.formatting_done(id, result) }` |
| 匹配 | `:718 formatting_done(&mut self, id, job: u64, result)`：`.position(\|r\| r.id == id && r.job == job)` | `:696 formatting_done(&mut self, id, result)`：`.position(\|r\| r.id == id)`，仅靠 `sent` rope 比对防旧结果 |
| 审批 | `ToolAnswer.save_id: Option<u64>` :199；`:611-614` 保存请求记 save_id；`:646 answer_tool_choice` 守卫 `answer.save_id.is_none() \|\| answer.save_id != self.format.saving.get(&id)` | `ToolAnswer` :223 `{id, task, save, range}` 无 save_id |
| 测试 | `format/tests.rs:38 a_stale_format_result_is_discarded`（发 `(id, job-1, stale)`，断言 `formatting_count()==1`、文本不变）；`snapshot/editor/format.rs` | 上游 `format/tests.rs` 只有 helper（`wait_formatting` :9、`formats_on_save` :19、`plan_formatting` :25、`formatting_count` :43），无旧作业测试 |

引入提交 c27aeb3e（2026-11-10；`format.rs` 132/18、`format/tests.rs` 457/2）。`git diff --numstat dev fcd78edf`：`format.rs` 187/182、`format/tests.rs` 19/76、`snapshot/editor/format.rs` 73/127（上游新增 `a_tab_closed_while_its_tool_is_chosen_is_not_formatted`、`the_full_preview_edits_the_document` 等）。

重做补丁：`format.rs` ~36 处（净 +~40）、测试 +45 → **约 +85 行**。风险：要把 job/save_id 接到上游 `poll_formatting` 的 `planning` 合并逻辑与 `launch` 上；`answer_tool_choice` 的保存审批守卫要重新对上上游的 `save` 流程。

## 8. F16 macOS 窗口句柄（非交接部分）— 上游等价

| 项 | fcd78edf `crates/winc-app/src/app/lifecycle/window.rs` | 结论 |
| --- | --- | --- |
| traffic lights | `:78 place_traffic_lights()` 调用，fn `:308-312`（`(&self.window.handle, &self.link.traffic_lights)` + `crate::layout::set_traffic_lights_end`） | 等价 |
| 隐藏窗口判断 | `:88-90 self.link.shared.others() \|\| self.link.traffic_lights.is_some()`，`:104-107 (self.link.traffic_lights.as_ref()).is_none_or(TrafficLights::windowed)` | 等价 |
| 显示链接 | `:153-155 #[cfg(any(target_os = "macos", windows))] if let Some(link) = &mut self.frame.display_link` | 等价 |
| 全屏 / 菜单 | `:268-288` ⌃⌘F，`:1085-1105 show_window` macOS 分支，`:21 crate::macos::under_cursor(window)`，`:51 title_bar_double_click` | 等价 |
| 终端焦点 | `fcd78edf:crates/winc-app/src/app/terminal.rs:608-609 if self.focus.in_terminal() { self.focus = Focus::Editor; }`（dev `terminal.rs:507-508` 相同） | 等价 |
| 交接 | dev `window.rs:165-189 Shell { traffic_lights: take(), display_link: take() }` 与放回 | 属 F01/F21（另一位研究者） |

上游一窗一 `App`（E02），句柄随 `App.window.handle` 天然对应，无需补丁。macOS 模块上游：`macos/{accessibility(+tests), app_menu, dialogs, display_link, drag, files, folder_menu, install, pasteboard, recent_documents, text_input(+tests), updates, window, window_menu}.rs`（`accessibility.rs` 139/0、`window.rs` 140/24、`text_input.rs` 144/59 相对 dev）。

## 9. F17 测试可重复性（app 侧）

| 项 | dev | fcd78edf | 结论 |
| --- | --- | --- | --- |
| 提交列表路径 `/` | `app/git/commit.rs:249-256 path_label(path) -> Cow<str>`（`cfg!(windows) && label.contains('\\')` → 替换）；`state.rs:421 label: CommitRow::path_label(&label).into_owned()`；测试 `commit.rs:274-283 commit_row_labels_use_forward_slashes` | `state.rs:411 label: label.to_string_lossy().into_owned()`（`PathBuf` 拼接，Windows 下为 `src\libs`） | **需重做** +8 fn、+1 调用、+10 测试 |
| `core.autocrlf=false` | `app/snapshot/git.rs:86 \|\| !git(&["config","--local","core.autocrlf","false"])` | 无 | **需重做** +1 |
| Windows Git 静默 | `crates/winc-editor/src/test_util.rs::quiet`（+14）及 `quiet(...)` 包装 | 无 | **需重做**（crate-sync 手工合并项，已登记） |
| 刷新动画一圈 | `snapshot/git/commit.rs:1009 the_refresh_button_spins_for_at_least_one_turn`，`CommitState.refreshed: Option<Clock>`（`app/animation.rs:155 pub struct Clock`，`Clock::stopped(turn, turn/2)`） | 上游 7830d86c 引入（v0.2.145 `:1031` 仍用 `Instant::now()`/`checked_sub`），**801a5d36 删除**；fcd78edf `refreshed: Option<Instant>`（`commit.rs:922`），`Clock` 仍在（`animation.rs:178`，`stopped` :199） | 上游已删的测试 → 删除；保留需把 `refreshed` 改回 `Option<Clock>`（测试专用钩子） |
| Markdown 同步首帧 | `snapshot/preview/live.rs:591 typing_shows_the_final_layout_in_the_same_frame` | v0.2.145 `:633` 有，**da2439ef 删除**（`split_preview_follows_edits_and_scrolls` → `split_preview_follows_edits`）；fcd78edf 仍有 `edits_to_one_block_are_parsed_in_the_same_frame`（`live.rs:544`） | 上游已删 → 删除 |
| `snapshot/animation.rs` | 4 个动画测试（时钟冻结） | 801a5d36 删除（−544）；dev 副本比 v0.2.145 少 402 行 | 上游已删 → 删除 |

## 10. F18 CI 与 F20 打包

### .github

`git diff --stat dev fcd78edf -- .github` = 22 文件 +1509/−120。

| 文件 | dev | fcd78edf | 处理 |
| --- | --- | --- | --- |
| `workflows/ci.yml` | 无 | +255 | E01 保持删除 |
| `workflows/release-winget.yml` | 无 | +31 | E04 不取 |
| `workflows/drafts.yml` / `issue-triage.yml` / `labels.yml`、`labels.json`、`FUNDING.yml`、`assets/qq-group.jpg` | 无 | +190 / +225 / +45 / +299 / +2 / 二进制 | 上游仓库自动化（草稿发布、议题分诊、标签），fork 无对应需求 → 不取（需在排除表补 E 编号） |
| `workflows/release.yml` / `release-linux.yml` / `release-macos.yml` / `release-windows.yml` / `release-arch-repo.yml` / `release-tag.yml` / `cla.yml` | 有 | 151 / 73 / 27 / 53 / 11 / 3 / 98 行改动 | 随基线取上游 |
| `actions/build-setup/action.yml` | toolchain 硬编码 `1.99.1` | 从 `rust-toolchain.toml` 读 `channel` | 取上游 |
| `CONTRIBUTING.md`、`ISSUE_TEMPLATE/*`、`pull_request_template.md` | 有 | 62 / 40+3+15+28 / 3 | 取上游 |
| `workflows/commits.yml` | 有 | 无差异 | — |

### release/

`git diff --stat dev fcd78edf -- release` = 44 文件 +1238/−296。dev `release/windows/` = `conpty.ps1 installer.nsi installer.wxs package.ps1 path.ps1 portable-data-readme.txt sign.ps1 verify.ps1 winc winc.cmd`，与 v0.2.145 相同（aa83ec98 同步），**fork 没有自有修改** → F20 = 上游等价，补丁 0。

v0.2.145 之后上游对 `release/windows` 的提交：f710085c（2026-11-30 Windows ARM64：`package.ps1` 改为 `$targets` 表 `x86_64→windows-x64/WixArch x64/musl x86_64`、`aarch64→windows-arm64/arm64/musl aarch64`，产物名 `Winc-$version-$Platform`；`conpty.ps1` 新增 `-Target` ValidateSet 与 `win-arm64`/`arm64` 运行库；`verify.ps1` `$platform`）、389a63be（签名密钥与 drafts token 进 environment）、c47fb252（合并 ARM64 分支）、b0a57f6f（2026-12-01 appcast 测试传 target、feed 文档换行）、ff25b254（Jai 图标）。其他上游变化：服务器二进制从 2 个扩到 6 个（`winc-server-{Linux-x86_64,Linux-aarch64,Darwin-arm64,Darwin-x86_64,Windows-x86_64,Windows-aarch64}`）；`stage/icons/*.ico` 18 个文档图标（`c code config file go javascript json markdown markup project python rust script style table text typescript`）；`installer.nsi` +471（文件类型图标、App Paths 75d33726、`winc:` URL scheme 3dc10807）；`verify.ps1` 改为检查 App Paths（nsis→`HKCU`、msi→`HKLM`）、`.winc-project` ProgID `winc.WINC-PROJECT`、URL scheme 命令 `"$directory\winc.exe" "%1"`，并断言**不再**按类型添加右键菜单、不默认添加 `*\shell\winc`。

需同步更新 F20 契约（`fork-features.md` 「F20 本地 Windows 包」）：必需内容加 4 个 `winc-server-*` 与 `icons/`；`package.ps1 -Target` 与 `conpty.ps1 -Target` 支持 `aarch64-pc-windows-msvc`；`windows-packaging.md` 步骤其余仍有效（`RUNNER_TEMP/build-config.json`、`VIProductVersion` 四段、`MSYS2_ARG_CONV_EXCL='*'`）。

## 11. i18n fork 独有键（26 个，en-US / zh-CN 各一份，`fcd78edf` 的 locales 中一个都不存在）

| 键 | dev 使用处 | F | 上游 `fcd78edf` 等价 | 处理 |
| --- | --- | --- | --- | --- |
| `cmd-close-project` | `app/terminal.rs:596`、`keymap/action.rs:309` | F06 | 无（一窗一项目） | 随窗口层决定 |
| `terminal-close-project-confirm-one/many/detail` | `app/terminal.rs:576/579/595` | F06 | 无 | 随窗口层决定 |
| `workspace-projects-start-page` | `view/workspace/projects.rs:66` | F02 | 无 | 随窗口层决定 |
| `editor-open-with-default-app` | `view/editor.rs:110/158/185/226/230` | 窗口层/编辑器入口 | `MenuCommand::CopyFileName` 等存在，「默认应用打开」无对应键 | 随窗口层研究者确认 |
| `menu-commit-roll-back` | `view/workspace/panel.rs:998`（`GroupRevert` 悬停） | F10 | `git-commit-revert-folder`、`menu-git-roll-back-change`（`panel.rs:1117-1128`） | 删除（用上游键） |
| `git-rollback-index-detail` | `commit/actions.rs:802` | F10 | `git-rollback-confirm-detail-index`（`git.ftl:482`「Unstaged changes in tracked files are discarded and staged changes are kept; untracked files are moved to the trash」） | 删除（用上游键） |
| `git-change-popup-base` / `git-change-popup-not-in-index` | `view/git/changes.rs:71/73` | 上游旧功能 | 上游改动弹窗改为 `git-change-popup-not-saved` / `-not-in-head` / `-saved` / `HEAD · {oid}`（`fcd78edf:crates/winc-app/src/view/git/changes.rs:73-76`，基线改为「已保存文档」而非「索引」） | 删除（用上游键） |
| `git-commit-repository-clean` | `view/git/commit/others.rs:218/340` | 上游旧功能 | `git-commit-view-empty`（:536「Nothing to Commit」）+ `git-commit-empty-*`；安静仓库改到 `QuietRepositories` 组（`git-commit-group-quiet`） | 删除 |
| `git-ignore-done` / `git-ignore-failed` | `commit/ignore.rs:79/83` | 上游旧功能 | `git-op-ignore`（:91）+ `notify_with(NoticeKind::Error, …)` 通知框架 | 删除 |
| `git-location-copy-name` | `context_menu.rs:482` | F14 | 无 | **保留**（重做 F14） |
| `git-location-count` | `view/git/picker.rs:504` | 上游旧功能 | 上游位置选择器按仓库分组，`git-worktree-more`（:209「{n} more worktree…」）、`git-location-only-one`（:569） | 删除 |
| `git-location-new-worktree-in` | `app/git/location_picker.rs:379` | 上游旧功能 | `git-branch-picker-new-worktree`（:561「New Worktree」）、`git-branch-checkout-new-worktree`（:35） | 删除 |
| `git-stage-partial-symlink` | `app/diff.rs:538` | F11 | 无 | **保留**（重做 F11） |
| `git-stash-more-files` / `git-stash-no-files` | `view/git/commit/stash.rs:79`、`commit/stash.rs:207` | 上游旧功能 | `git-peek-more-files`（`view/git/commit/stash.rs:104`）、`git-stash-more`（:113「more stashes」）、`git-stash-too-many`（:67） | 删除 |
| `menu-form-base-current-branch` / `menu-form-base-current-commit` | `context_menu/present.rs:1006-1007` | 上游旧功能（提交表单基线菜单） | `menu-git-current-branch`（`menu.ftl:67`）、`git-commit-into-fixup/squash/pushed`（`git.ftl:618-620`，`commit/into.rs`） | 删除 |
| `menu-git-local-branches` / `menu-git-remote-branches` | `context_menu.rs:593-594` | 上游旧功能 | `menu-git-branches`（`menu.ftl:231`）、`menu-log-all-branches`（:201）、`git-branch-picker-*`（本地+远程同列表） | 删除 |
| `settings-git-system-proxy` / `-desc` | `layout/settings.rs:588/649` | 上游旧功能 | `Setting::SystemProxy`（`switches.rs:64` `!= Some(false)`，即缺省开启）；`settings-system-proxy`（`settings.ftl:244`）/ `settings-system-proxy-desc`（:408「Use the system proxy when no proxy environment variable is set」） | 删除；注意上游缺省 **开启**，fork 键名带 git- 但语义为全局 |
| `settings-keys-search-record` | `view/settings/keys.rs:63` | 上游旧功能 | `settings-keys-recording`（:493「Press a shortcut to find its command」）、`settings-keys-search`（:494） | 删除 |
| `settings-version-copied` | `app/settings.rs:702` | 上游旧功能 | `settings-version-info-copied`（:378「Copied version information」，复制版本+构建信息） | 删除 |

非窗口层 18 个键里，只有 `git-location-copy-name`（F14）与 `git-stage-partial-symlink`（F11）需要保留；其余 16 个都有上游替代键。`git diff --numstat dev fcd78edf -- crates/winc-i18n`：en `git.ftl` 165/23、`settings.ftl` 351/59、`commands.ftl` 152/4、`menu.ftl` 73/6、`workspace.ftl` 143/7、`terminal.ftl` 34/6；zh 对称；`src/locale.rs` 8/0。

## 12. dev 独有、`fcd78edf` 没有的 27 个 winc-app 文件

| 分类 | 文件（`crates/winc-app/src/`） | dev 引入提交 | 上游删除提交 | 处理 |
| --- | --- | --- | --- | --- |
| fork 独有行为的测试（窗口层，另一研究者） | `app/lifecycle/events/tests.rs`、`app/lifecycle/window/tests.rs`、`app/terminal/tests.rs`（`handoff_and_hiding_clear_terminal_focus_without_removing_tabs` :6，F16 终端焦点） | c27aeb3e | 从未存在 | 随窗口层 |
| 同上 | `app/snapshot/projects.rs`、`view/workspace/projects.rs` | 369b7d0a | 从未存在 | 随窗口层（F02） |
| 同上 | `app/snapshot/windows/native_input.rs` | bfe4afe9 | 从未存在 | 随窗口层（F21） |
| 上游测试、上游后删 | `app/editor/scrollbar/tests.rs` | f80b4805 | 801a5d36 | 删除 |
| 同上 | `app/preview/images/viewport/tests.rs` | 54387078（共享） | 801a5d36 | 删除 |
| 同上 | `app/setup/tests.rs` | a5d1c29f（共享） | 801a5d36 | 删除 |
| 同上 | `app/snapshot/animation.rs` | f80b4805 | 801a5d36 | 删除（F17 动画测试钩子随之消失） |
| 同上 | `app/snapshot/editor/whitespace.rs` | ab230649（共享） | da2439ef | 删除 |
| 同上 | `app/snapshot/shots/icons.rs`、`shots/sidebar.rs` | f80b4805 | da2439ef | 删除 |
| 同上 | `app/status/motion/tests.rs` | f80b4805 | 801a5d36（−167）+ da2439ef（余 21） | 删除 |
| 同上 | `app/terminal/strip/tests.rs` | f80b4805 | 801a5d36 | 删除 |
| 同上 | `app/workspace/picker/tests.rs` | f80b4805 | 4a501925（重构快速跳转） | 删除 |
| 同上 | `app/workspace/recent/tests.rs` | 4481c6ab（共享） | 801a5d36 | 删除 |
| 同上 | `app/workspace/tab_drag/tests.rs` | f80b4805 | 801a5d36 | 删除 |
| 同上 | `app/workspace/tool_fold/tests.rs` | f80b4805 | da2439ef | 删除 |
| 同上 | `app/workspace/tree_label/tests.rs` | 19b00c54（共享） | 801a5d36 | 删除 |
| 同上 | `frame_log/tests.rs` | f01d28bf（共享） | 801a5d36 | 删除 |
| 同上 | `view/diff/tests.rs` | a73d85b2（共享） | 801a5d36 | 删除 |
| 同上 | `view/editor/area/line/tests.rs` | f80b4805 | 801a5d36 | 删除 |
| 同上 | `view/editor/glyphs/tests.rs` | ab230649（共享） | 801a5d36 | 删除 |
| 同上 | `view/editor/minimap/tests.rs` | 29f6ebef（共享） | 801a5d36 | 删除 |
| 同上 | `view/workspace/sidebar/tests.rs` | 614e8ea4（共享） | 801a5d36 | 删除 |
| 上游测试被重写/迁移 | `app/git/tests.rs` | f80b4805 | 60006a19（拆分暂存/未暂存差异时重写） | 删除（dev 比 v0.2.145 多 19 行） |

`git diff --stat 4b821907 dev -- <20 个上游后删文件>`：13 个与 v0.2.145 完全相同；`snapshot/animation.rs` 少 402 行（dev 更旧），`git/tests.rs` +19、`editor/whitespace.rs` 6、`shots/icons.rs` 11、`shots/sidebar.rs` 5、`frame_log/tests.rs` 36、`glyphs/tests.rs` 53 为上游在 fork 基线后的修改。结论：20 个文件都不是 fork 独有测试，全部随上游删除；只有 7 个窗口层相关文件留给窗口层研究者。

---

## 结论

| F | 上游等价 | 需重做补丁（+行数） | 删除 |
| --- | --- | --- | --- |
| F09 真实索引 / CommitScope | `CommitScope`（`state.rs:439-459`）、`commit_attempt`（`actions.rs:475`）`--all`、不弹确认、`commit_with` | 可选：提交前后台重读状态 ~60、`rollback_busy()` 守卫 ~12、`expand_to` 9（仅当日志树保留） | dev `CommitRequest{sync,confirmed}` 载体（上游 `push_intent`） |
| F10 暂存区默认关闭、＋／− | 3 处 `== Some(true)`（`startup.rs:21`、`switches.rs:73/195`、`staging.rs:224`）、`StageFile`/`GroupStage`/`DirStage`、`CommitRows::dir`（:313）、`RollbackTo::Index` | 0 | `file_action_targets`、键 `menu-commit-roll-back`/`git-rollback-index-detail` |
| F11 部分暂存边界 | `toggle_diff_part`/`hunk_inclusions`/历史隐藏 | winc-editor `is_symlink`+`SYMLINK_MODE` ~+6/−2；`stages_by_hunk` +1；`picks.rs` +3；`app/diff.rs` 闪提示 +5；i18n +2；测试 ~40 → **约 +57** | — |
| F12 暂存队列 / IndexText | `StageJob`、`push/pump_staging`、`staging_finished`、`IndexText`、`sync_index_texts` 全部相同 | `flip_staged` 改名细节 ~8；`changes.index_changed` 调用 +1（函数 +7，需先核对上游改动检测） → **约 +9～16** | `commit_queued: Option<CommitRequest>` → `bool` |
| F13 复制分支名 | `BranchOp::CopyName`、`TagOp::CopyName`、忙碌可用、`set_clipboard(name,false)`、`git-branch-copy-name` | 0（dev 测试按上游四组布局改写） | — |
| F14 复制工作树名 | 无 | `context_menu.rs` +3、`location_picker.rs:620` +1、`run.rs` +4、i18n +2、测试 ~15 → **约 +25** | — |
| F15 格式化作业号 | 无（只按 `DocumentId` 匹配） | `format.rs` ~+40、测试 +45 → **约 +85** | — |
| F16 macOS 句柄 / 终端焦点 | traffic lights、display link、`terminal.rs:608-609` 焦点解除全部已有 | 0（交接部分归窗口层） | dev `Shell` 交接（另一位研究者） |
| F17 可重复测试 | 上游已删动画/首帧测试 | `path_label` +19、autocrlf +1、`quiet` +14（winc-editor） → **约 +34** | `the_refresh_button_spins…`、`typing_shows…`、`snapshot/animation.rs` |
| F18 CI | — | 0（`ci.yml` 继续 E01 删除） | `drafts/issue-triage/labels.yml`、`labels.json`、`FUNDING.yml`、`qq-group.jpg`、`release-winget.yml` 不取（补排除编号） |
| F20 Windows 包 | `release/windows/*` 全部上游文件，fork 无自有修改 | 0；更新 F20 必需内容清单（4 个 `winc-server-*`、`icons/`、ARM64 target） | — |
| i18n 26 键 | 16 个非窗口层键有上游替代（见 §11） | 保留 `git-location-copy-name`、`git-stage-partial-symlink` | 其余 18 个非窗口层键删除；6 个窗口层键随窗口层 |
| 27 个独有测试文件 | 20 个为上游后删（801a5d36/da2439ef/4a501925/60006a19） | 0 | 20 个删除；7 个窗口层文件随窗口层 |

重做顺序（在 `fcd78edf` 上按依赖排列）：

1. 直接采用 `fcd78edf`：F09 核心、F10、F12 队列、F13、F16 macOS、F18（排除项不变）、F20、i18n 16 个替代键、20 个上游已删测试。
2. winc-editor：F12 `Entry.is_symlink` / `SYMLINK_MODE`（F11 的前置，crate-sync 手工合并已登记）与 F17 `test_util::quiet`。
3. F11 app 侧：`stages_by_hunk`、`picks.rs` 两处守卫、`app/diff.rs::toggle_diff_part` 闪提示、i18n、`symbolic_links_have_no_partial_staging_controls`。
4. F12 补充：`flip_staged` 改名细节；核对上游 `changes.rs` 后决定是否加 `index_changed`。
5. F09 补充（可选）：后台重读状态与 `rollback_busy()`，移植到 `commit_attempt`/`git_commit_resumed`；`expand_to` 视日志树去留。
6. F15 作业号：独立模块，接到上游 `poll_formatting`/`launch`/`answer_tool_choice`。
7. F14 复制工作树名：`location_row_menu` + `run.rs` + i18n + 测试。
8. F17 app 侧：`path_label`、autocrlf fixture；放弃动画/首帧测试。
9. 文档：更新 `fork-features.md` 的 F09/F10/F11（删不存在的测试名）/F12/F13/F16/F17/F18（新排除项）/F20 契约与 `windows-packaging.md`。
