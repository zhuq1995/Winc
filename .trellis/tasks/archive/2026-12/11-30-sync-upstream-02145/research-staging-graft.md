# 上游 v0.2.145 暂存子系统接入调查

- fork：`dev` @ `091f8fb7`（单窗口承载多个项目）
- 上游：`upstream/main` @ `4b821907`（v0.2.145，一窗口一个 App）
- 依据：`git show upstream/main:<path>`、`git diff dev upstream/main -- <path>`、`rg`。只读调查，未改动工作区。
- 文中行号均为该文件在所示版本中的行号。

## 0 结论

1. 上游暂存的算法核心只有两个文件：`crates/winc-core/src/diff/staging.rs`（`stage`/`unstage`，以及上游新增的 `take_hunk`/`drop_hunk`）与 `crates/winc-editor/src/git/commit.rs`（`unstage`/`stage_content`/`discard_unstaged`）。应用层的队列与状态更新集中在 `crates/winc-app/src/app/git/commit/staging.rs`，行表与「哪些段已暂存」在 `crates/winc-app/src/app/git/commit/state.rs`，行缓存与三种差异的选择在 `commit/list.rs` 与 `app/git/diffs.rs`。
2. fork 已有上游 staging.rs 依赖的全部底层设施：`spawn_git`（`crates/winc-app/src/app/git.rs:1074`）、`run_git_job`（`crates/winc-app/src/app/git/commit/actions.rs:1220`）、`git_refresh`（`git.rs:951`）、`CommitState::index_changed`（`commit/state.rs:134`）、`Pick::Lines`（`crates/winc-core/src/diff.rs:447`）。缺口是 4 个类型/缓存：`DiffKind`、`CommitState::index` + `IndexText`、`Outcome::IndexText`、`CommitRows::file_rows`。
3. fork 独有暂存改动 15 项，删除清单见 §3。
4. 上游具备：目录/组级 `+A −D` 汇总、已暂存/未暂存两组、同一路径两行、回滚未暂存改动。上游不具备：部分暂存的符号链接保护、目录与嵌套仓库的路径边界检查（§4）。
5. 最小方案分三组：A 组暂存本体 13 个文件（必做），B 组暂存视图回滚 5 个文件，C 组显示与信任 UI 4 个文件（可选）。单窗口适配点集中在 4 处（§5.4）。

## 1 上游 v0.2.145 的暂存功能边界

### 1.1 暂存核心（必需）

| 文件 | 关键函数（行号） | 职责 |
| --- | --- | --- |
| `crates/winc-core/src/diff/staging.rs` | `StageLine`(10)、`staged_picks`(22)、`stage`(48)、`unstage`(91)、`take_hunk`(127)、`drop_hunk`(158)、`covers`(180)、`touches`(188)、`carried`(199) | 纯文本：HEAD / 暂存区 / 工作区三份文本加一段改动，算出新的暂存区文本 |
| `crates/winc-core/src/diff.rs` | `pub use staging::{StageLine, drop_hunk, stage, staged_picks, take_hunk, unstage}`(623) | 对外导出 |
| `crates/winc-editor/src/git.rs` | `stage`(912) | `git add --all --`，按 `path_batches` 分批 |
| `crates/winc-editor/src/git/pathspec.rs` | `relative_all`(20)、`path_batches`(36)、`merge_folders`(58)、`nul_separated`(90)、`PATHS_PER_CALL`(12) | 路径参数统一加 `:(literal)`；超过 24 000 字节分批 |
| `crates/winc-editor/src/git/commit.rs` | `discard_unstaged`(15)、`rollback`(32)、`unstage`(125)、`added_lines`(150)、`born`(176)、`matches_index`(230)、`stage_content`(246)、`commit_with`(85) | 写暂存区的三条命令；`stage_content` 用 `hash-object -w --stdin --path=` + `update-index --add --cacheinfo` |
| `crates/winc-editor/src/git/history.rs` | `head_content`、`index_content` | 读两侧文本 |
| `crates/winc-app/src/app/git/commit/staging.rs` | 见 1.2 | 队列、前台先行更新、后台写入 |
| `crates/winc-app/src/app/git/commit/state.rs` | `hunk_inclusions`(112)、`index_text`(154)、`set_index_text`(159)、`index_changed`(165)、`staging_active`(178)、`build_rows`(342) | 每文件的段落状态、索引文本缓存、行表 |
| `crates/winc-app/src/app/git/commit.rs` | `CommitGroup::holds`(211)、`CommitRow`(228)、`CommitRows`(266)、`staging`(806)、`index`(860)、`set_staging`(981) | 分组、行缓存、开关 |
| `crates/winc-app/src/app/git/diffs.rs` | `DiffKind`(10)、`Target`(22)、`DiffTab`(62)、`prepare`(82)、`active_diff_kind`(241) | 「上次提交 / 更改 / 暂存的更改」三种差异的文本来源 |

### 1.2 提交视图 UI（暂存必需）

| 文件 | 关键函数（行号） |
| --- | --- |
| `crates/winc-app/src/app/git/commit/staging.rs` | `StageJob`(15)、`stage_paths`(39)、`stage_part`(75)、`toggle_split_part`(128)、`stage_split_part`(167)、`toggle_staging_area`(216)、`apply_staging_view`(223)、`stage_all`(238)、`stage_current_file`(253)、`git_change_items`(273)、`push_staging`(294)、`pump_staging`(310)、`staging_finished`(336)、`sync_index_texts`(366)、`index_text_arrived`(400)、`flip_staged`(419)、`write_part`(452) |
| `crates/winc-app/src/app/git/commit/list.rs` | `file_row`(25)、`commit_rows`(38)、`commit_rows_version`(48)、`toggle_commit_check`(68)、`commit_file_row_at`(99)、`set_commit_cursor`(111)、`commit_preferred_group`(118)、按组选 `DiffKind`(196-199)、`commit_dir_files`(251)、`toggle_commit_dir_selected`(275) |
| `crates/winc-app/src/app/git/commit/press.rs` | `StageFile`(276)、`DirRevert`(277)、`DirStage`(287)、`GroupStage`(299) |
| `crates/winc-app/src/app/git/commit/actions.rs` | `git_commit_resumed`(467)、`commit_attempt`(475)、`ask_rollback`(653)、`status_in`(671)、`confirm_commit_rollback`(687)、`confirm_rollback_to`(723)、`git_rollback`(755)、`poll_commit`(836) |
| `crates/winc-app/src/app/git/commit.rs` | `Outcome::Staged`(719)、`Outcome::IndexText`(728)、`Outcome::RolledBack`、`CommitRows::files`(288) |
| `crates/winc-app/src/app/diff.rs` | `diff_entry`(506)、`toggle_diff_hunk`(517)、`toggle_diff_line`(534)、`toggle_diff_part`(572) |
| `crates/winc-app/src/view/git/commit/row.rs` | 组行 `group_line_stats`(201)、目录行 `DirStage`(255)、文件行 `StageFile`(380)、`file_line_stats`(413) |
| `crates/winc-app/src/view/git/commit.rs` | `file_line_stats`(765)、`group_line_stats`(779)、`LineStatLayout`(801)、`StageFile`/`DirStage` 命中与图标(786、823-827) |

### 1.3 上层功能（暂存非必需）

| 模块 | 说明 |
| --- | --- |
| `app/git/commit/history.rs`、`view/git/commit/history.rs`、`history/card.rs` | 提交历史与卡片 |
| `app/git/commit/peek.rs`、`drawer.rs` | 储藏/历史预览、底部抽屉 |
| `app/git/commit/worktrees.rs`、`view/git/commit/worktrees.rs` | 工作树列表 |
| `app/git/commit/into.rs`、`generate.rs`、`strip.rs`、`view/git/commit/actions.rs` | fixup/squash、生成提交信息、行尾按钮排布与绘制（fork 在 `row.rs` 内联） |
| `app/git/combined.rs`、`view/git/combined/*` | 合并差异视图（fork 无） |
| `app/git/panel.rs`、`repo_list.rs`、`refresh.rs` | Git 日志面板、多仓库发现、定时补查 |
| `app/git/line_counts.rs` | 每文件增删行数统计（显示功能，见 §4.1） |
| `app/git/rewrite.rs`、`stepping.rs` | 变基重写、步进 |
| `app/git/form.rs`、`question.rs`、`blame.rs` | 表单、确认、逐行追溯 |

### 1.4 设置项与文案

| 项 | 位置 |
| --- | --- |
| 字段声明 | `crates/winc-config/src/config.rs:323`（`pub git_staging_area: Option<bool>`）、`crates/winc-config/src/config/fields.rs:792`（`bool_field!("stagingArea", git_staging_area)`） |
| 开关读写 | `crates/winc-app/src/app/settings/switches.rs:68`（`== Some(true)`）、`switches.rs:176`（写值）、`switches.rs:235`（`apply_staging_view()`） |
| 启动/新窗口 | `crates/winc-app/src/lib.rs:313-315` 只设 `flat`/`sort`；`crates/winc-app/src/winc.rs` 新窗口路径无 `set_staging` |
| 文案 | `crates/winc-i18n/locales/zh-CN/git.ftl:658`（`git-commit-group-staged = 暂存的更改`）、`git-diff-title-staged`、`git-stage-failed`、`git-rollback-nothing-unstaged`(359) |
| 快捷键 | 无默认绑定；`Action::GitStageAll`/`GitUnstageAll`/`GitStageFile`（`keymap/action.rs:225-229`）可在键位设置里绑定 |

## 2 fork dev 与上游的 API/结构差异

### 2.1 逐项

| 上游依赖 | 上游位置 | fork 现状 | 处置 |
| --- | --- | --- | --- |
| `DiffKind {Whole, Unstaged, Staged}` | `app/git/diffs.rs:10` | `Compare {Working, Staged, Head}`（`app/git.rs:133`），语义一一对应 | 二选一：给 `Compare` 加 `type` 别名并在 `staging.rs` 内改用 `Compare`（6 处）；或全局改名为 `DiffKind`（约 20 处，含 `DiffTab`/`prepare`/`hunk_inclusions`/`diff_compare`） |
| `CommitState::index: HashMap<PathBuf, IndexText>` | `commit.rs:860` | 无 | 必须移植：字段 + 默认值(1048) + `state.rs:154-162` 两个方法 |
| `IndexText { text, picks }` | `state.rs:427` | 无 | 必须移植（`picks` 缓存 `staged_picks` 的结果） |
| `Outcome::IndexText(root, path, version, text)` | `commit.rs:728` | 无（fork `Outcome::Staged` 在 `commit.rs:698`） | 必须移植：变体 + `poll_commit` 分派（上游 `actions.rs:942`） |
| `hunk_inclusions(entry, view, kind)` | `state.rs:112` | 有同名函数（`state.rs:112`），但只用 `Compare` 返回整体 `Pick`：`Working=>Skip`、`Staged=>Apply`、`Head=>[]` | 整函数替换（上游 38 行，含 `staged_picks` 与 `IndexText.picks` 缓存） |
| `CommitRows { heads, file_rows, files() }`、`push_files(files, group, depth)` | `commit.rs:266-291`、`state.rs:374` | `CommitRows`(`commit.rs:292`) 只有 `rows/group_rows/members/groups/dirs/states`；`push_files(files, depth)`(`commit.rs:360`) | 移植：`file_rows` 是 `list.rs:25 file_row` 与 `commit_file_row_at` 的前提；`files()` 提供「同一文件两组各一行」 |
| `commit_rows_version()` | `list.rs:48` | 无；fork 缓存键是 `(generation, layout)`（`list.rs:741-757`） | 可选；移植后行表缓存的失效条件与上游一致 |
| `stages_by_hunk` 不排除符号链接 | `state.rs:463` | 含 `!entry.is_symlink`（`state.rs:433`） | 保留 fork 条件（1 行），否则部分暂存会用 `stage_content` 改符号链接条目 |
| `stage` 分批、无路径校验 | `editor/git.rs:912-921` | `stage`(`git.rs:925`) 先 `check_index_paths`(`git.rs:543`)，再单次 `git add --all -- relative_all`(`git.rs:1395`) | 采用上游 `stage`；`check_index_paths` 保留为附加校验（1 行）或删除。分批函数从 `pathspec.rs` 取 |
| `stage_content` 只 `require_trust` | `editor/git/commit.rs:246-274` | 先 `check_partial_path`(`commit.rs:335`)，它做 `require_worktree_root`/`require_trust`/符号链接判断(`commit.rs:91-139`) | 二选一：保留 `check_partial_path`（fork 的路径/符号链接契约）或删除（上游行为） |
| `discard_unstaged` | `editor/git/commit.rs:15` | 无；fork 用 `restore_worktree`(`commit.rs:47`) + `rollback_status`(`commit.rs:65`) 达到同一效果 | B 组移植 |
| `RollbackTo {Head, Index}` | 见 `actions.rs:755-834` 的分支 | `Rollback {root, paths, worktree: Option<WorktreeRollback>}`（`actions.rs:15`）、`WorktreeRollback`(`actions.rs:22`) | B 组替换 |
| `repo_of(path)` | `app/git.rs:707` | 无 | 用 `self.git.root`（单窗口内提交视图只对应一个活动仓库）；其他仓库用 fork 现有 `other_stage_queue`/`other_staged_roots` |
| `status_in` | `actions.rs:671` | 无 | B 组移植（或内联进 `run_git_job` 读 `status`） |
| `git_trust_action` + `NoticeAction::TrustGitRepository` | `app/git.rs:1206-1215`、`lifecycle/notice.rs:33/94/300` | 无；fork 的 `NoticeAction`(`notice.rs:9-28`) 无信任项，但编辑器有 `require_trust`(`winc-editor/src/git/trust.rs:284`) | 用 `notify_with(NoticeKind::Error, message, action)`（`notice.rs:127`）替代，或移植完整信任 UI（C 组） |
| `spawn_git` 内 `git.trust_all(...)` | `app/git.rs:970-985` | `spawn_git`(`git.rs:1074-1085`) 同签名，无 `trust_all`；fork 无 `git_trust_all_repositories` 设置 | 不移植；信任状态由编辑器 `Git` 自带 |
| `drop_push_intent()` | `commit.rs:959-962` | 无方法，但有字段 `push_after`(`commit.rs:904`) | 1 行内联（`push_after=false`；fork 无 `sync_after`） |
| `CommitState::pending()` | `commit.rs:965` | 无 | 2 行新增（`busy || commit_queued.is_some() || todo_asked`） |
| `CommitState::commit_queued: bool` + `sync_after: bool` | `commit.rs:854/943` | `commit_queued: Option<CommitRequest>`(`commit.rs:825`)，`CommitRequest` 携带 `sync/confirmed/stage_all`(`commit.rs:673`) | 保留 fork 的 `Option<CommitRequest>`（改动面小），或改用上游两个布尔（需改 `actions.rs` 约 12 处） |
| `self.panel`/`repo_list`/`combined_tab`/`hits`/`overlays` | — | — | 上游 `commit/staging.rs`、`commit/list.rs` 对它们零引用（`rg` 无命中），无需移植 |
| `self.file_work` + `self.trash`（回滚移废纸篓） | `actions.rs:793-830` | 有：`workspace/file_work.rs:56`、`startup.rs:204` | 可直接复用 |

### 2.2 fork 已具备、无需移植的设施

| 设施 | 位置 | 上游用法 |
| --- | --- | --- |
| `spawn_git` | `app/git.rs:1074` | `staging_finished`/`pump_staging` 的 `run_git_job` |
| `run_git_job` | `commit/actions.rs:1220` | 同签名（上游 `actions.rs:1047`） |
| `git_refresh` / `git_refresh_status` | `app/git.rs:951/961` | `staging_finished` 尾部刷新 |
| `CommitState::index_changed` | `commit/state.rs:134` | 暂存后使差异重新比较 |
| `CommitState::staging_active`/`other_staging_active` | `commit/state.rs:147/152` | 提交等待暂存写完 |
| `Pick::{Apply, Skip, Lines}` | `winc-core/src/diff.rs:447` | `staged_picks`/`hunk_inclusions` |
| `save_dirty_documents` | `commit/actions.rs:710` | 分段暂存前保存（上游 `app/diff.rs:587`） |
| `settings_toggle` / `notify_with` / `flash` | `app/settings.rs:775`、`notice.rs:127/76` | 开关、错误提示 |
| `CommitRows::group_of`/`dir`/`members_state` | `commit.rs:313`、`commit.rs` 内 | 点击命中与勾选 |
## 3 fork 独有的暂存改动（要删除的）

| # | fork 项 | fork 位置 | 上游对应 |
| --- | --- | --- | --- |
| F1 | 暂存区视图默认开启：`app.config.git_staging_area != Some(false)`（4 处） | `crates/winc-app/src/lib.rs:249-251`、`crates/winc-app/src/winc.rs:945-947`、`crates/winc-app/src/app/git/commit/staging.rs:163-164`、`crates/winc-app/src/app/settings.rs:761` | `== Some(true)`（`app/settings/switches.rs:68`）；启动不设（`lib.rs:313-315`），新窗口也不设 |
| F2 | `Git::stage_all_if_empty`：仅当索引为空时 `git add --all` | `crates/winc-editor/src/git/commit.rs:140-172` | 无。上游空暂存区提交走 `git commit --all`：`CommitScope::All`(`state.rs:443`)、`commit_attempt` 的 `all`(`actions.rs:519`)、`CommitOptions{all,..}`(`actions.rs:554`) |
| F3 | `StageJob::AddAll` 变体与分派 | `app/git/commit/staging.rs:12-20`（枚举）、`staging.rs:301`（`AddAll => git.stage_all_if_empty(root)`） | `StageJob` 只有 `Add`/`Remove`/`Part`（`staging.rs:15-33`） |
| F4 | `stage_for_commit(request)`：把 `CommitRequest` 排入队列并追加 `AddAll` | `staging.rs:267-271` | 无；上游 `commit_attempt` 在暂存未写完时只置 `commit_queued = true`（`actions.rs:487-489`） |
| F5 | `CommitRequest { sync, confirmed, stage_all }` 与 `UserEvent::GitCommitConfirmed` 的「暂存全部并提交」确认流程 | `app/git/commit.rs:673-678`、`actions.rs:382-396`、`actions.rs:477-499`、`actions.rs:608-640`、`app.rs:264`、文案 `git.ftl:295-297` | 上游 `commit_queued: bool`(`commit.rs:854`) + `sync_after`(`commit.rs:943`)；无该确认对话框，文案 `git-commit-all-confirm*` 无上游对应 |
| F6 | `Git::check_partial_path`：`require_worktree_root` + `require_trust` + 符号链接判断（`:(literal)` status/ls-files） | `crates/winc-editor/src/git/commit.rs:91-139`；调用点 `commit.rs:335`、`app/git/commit/staging.rs:389/409` | 无。上游 `stage_content` 只 `require_trust`（`editor/git/commit.rs:246-248`），符号链接不在 `stages_by_hunk` 排除项（`state.rs:463`） |
| F7 | `Git::check_index_paths`：拒绝空路径、目录、嵌套仓库 | `crates/winc-editor/src/git.rs:543-587`；`stage:925`、`unstage`(`commit.rs:231`) | 上游 `stage` 直接分批 `git add`（`git.rs:912-921`）；`unstage` 直接 `git rm --cached`（`editor/git/commit.rs:125-147`） |
| F8 | `Git::restore_worktree`（`restore --worktree`） | `crates/winc-editor/src/git/commit.rs:47-62`；调用 `actions.rs:914` | `Git::discard_unstaged`(`commit.rs:15-30`) |
| F9 | `Git::rollback_status`（`status --porcelain=v2` 校验） | `crates/winc-editor/src/git/commit.rs:65-84`；调用 `actions.rs:918` | `App::status_in`(`actions.rs:671`) + 回滚前重新读状态 |
| F10 | `Rollback { root, paths, worktree: Option<WorktreeRollback> }`、`WorktreeRollback::from_entries`、`rollback_request`、`rollback_saving`、`rollback_busy` | `actions.rs:15-30`、`actions.rs:804`、`actions.rs:812`、`actions.rs:826-843`、`actions.rs:867-935`、`actions.rs:937-960`、`Outcome::RolledBack`(`commit.rs:694`) | `RollbackTo::{Head,Index}`、`ask_rollback`(653)、`confirm_commit_rollback`(687)、`confirm_rollback_to`(723)、`git_rollback`(755)、`Outcome::RolledBack(result,root)`；回滚未暂存用 `discard_unstaged`(`actions.rs:828`) |
| F11 | 目录暂存离屏测试 | `crates/winc-app/src/app/snapshot/directory_staging.rs`（635 行，测试 134/177/378/412/595）、`snapshot/directory_staging/save_and_commit.rs`（350 行）、`snapshot/mod.rs:22` | 上游无这两个文件；上游测试在 `snapshot/git/commit/staging.rs`（含 `the_staging_view_groups_staged_changes_and_has_plus_and_minus` 109、`stage_all_matches_the_changes_group` 599）与 `snapshot/git/commit/staging/split.rs`（81 行） |
| F12 | 部分暂存的符号链接保护与目录提示 | `commit/state.rs:433`（`!entry.is_symlink`）、`app/diff.rs:514-560`（symlink flash）、文案 `git.ftl:312`、`git.ftl:343` | 上游无：`stages_by_hunk` 只排除冲突、目录、已删除(`state.rs:463-469`)；`git.ftl` 无 `git-stage-partial-symlink`/`git-stage-directory-changed` |
| F13 | 暂存前保存未保存的缓冲：`stage_buffer`、`pending_git_save` | `staging.rs:208-228`；调用 `stage_paths`(`staging.rs:54-56`、`staging.rs:70-78`)、`stage_current_file`(`staging.rs:193-206`) | 上游只在分段暂存前保存：`app/diff.rs:587`（`save_dirty_documents`）；`stage_paths` 不保存（`staging.rs:39-73`） |
| F14 | `stage_all` 的判定不区分视图 | `staging.rs:177-190`：`on` → `!e.untracked() && e.staged != Some(Change::Deleted)` | `staging.rs:238-251`：暂存区视图用 `CommitGroup::Changes.holds(e,true)`，勾选式用 `!e.untracked()`，取消用 `e.staged.is_some()` |
| F15 | `stage_paths` 的提前返回与逐个更新 | `staging.rs:38`（`busy || branch.running` 直接返回）、`staging.rs:49-68`（`paths.contains` 线性查找、克隆条目再写回） | `staging.rs:39-73`：`HashSet<&PathBuf>` 查找、原地改 `status.entries`、`index.remove` |
| F16 | `flip_staged` 的分支差异 | `staging.rs:340-376` | `staging.rs:419-450`（整取上游即可） |
| F17 | `CommitGroup::Untracked` 在暂存区视图仍单独成组 | `commit.rs:214-225`（`Untracked => plain && entry.untracked()`） | `state.rs:211-218`：暂存区视图 `Untracked` 不显示，未跟踪文件并入「更改」 |
| F18 | `CommitRows` 无 `file_rows`，行缓存键为 `(generation, layout)` | `commit.rs:292-310`、`list.rs:741-757` | `commit.rs:266-291`、`list.rs:48` |

补充：F13 的 `pending_git_save` 还被 `save_dirty_documents` 之外的路径使用（`staging.rs:222`），删除前需确认调用点只有暂存。

## 4 上游是否已具备 fork 的这些行为

| 行为 | 上游证据 | 结论 |
| --- | --- | --- |
| 目录行尾 `+`/`-`（`DirStage`/`GroupStage`） | `CommitTarget::DirStage`(`view/git/commit/row.rs:255`)、`GroupStage`（同文件组行）、`press.rs:287/299` 的处理；行尾 `+A −D` 由 `group_line_stats`(`view/git/commit.rs:779`)、`file_line_stats`(765)、`LineStatLayout`(801) 绘制；测试 `the_staging_view_groups_staged_changes_and_has_plus_and_minus`(`snapshot/git/commit/staging.rs:109-190`) 断言「已暂存的更改」标题上的减号与文件行上的加号 | 具备，且比 fork 多出每行/每组增删行数汇总。fork 有 `DirStage`/`GroupStage` 按钮与点击（`view/git/commit/row.rs:350`、`press.rs:262-295`），无 `group_line_stats`/`file_line_stats`（`row.rs` 内只有 `draw_count_pill` 文件数徽标，`view/git/commit.rs:706/722`） |
| 已暂存/未暂存两组 | `CommitGroup::{Staged,Changes}`(`commit.rs:170-186`)、`holds`(211)、`build_rows`(342)；测试行断言 `[Group(Staged), File(1), Group(Changes), File(0)]`(`staging.rs:126-136`) | 具备。fork 也有两组（`commit.rs:170`、`state.rs:319`），差异在未跟踪文件的归属：上游暂存区视图把它并入「更改」（`state.rs:213-217`，测试 `untracked_files_stay_out_of_the_commit_until_staged` 193 行），fork 单独成组（`commit.rs:214-225`） |
| 同一路径两行分开 | `CommitRows::files()` 注释「两组都有内容的文件出现两次」(`commit.rs:288-291`)；`CommitRows::file_row(index, preferred)`(`list.rs:25`)、`commit_file_row_at`(99)；测试 `a_file_edited_after_staging_is_partly_staged`(`staging.rs:327`) 断言同一文件 `File(0)` 出现在两组 | 具备。fork 的 `build_rows` 逐组过滤也会出现两行，但缺 `file_rows`，按组定位行靠遍历（`list.rs:741` 附近） |
| 部分暂存的符号链接保护 | 无：`stages_by_hunk` 只排除冲突、目录、已删除(`state.rs:463-469`)；`prepare` 只拒绝目录与二进制(`diffs.rs:92/98/151`) | 不具备（fork 独有，见 F12） |
| 路径边界（目录、嵌套仓库、空路径） | 无：`stage` 直接分批 `git add`(`editor/git.rs:912-921`)，路径只加 `:(literal)`（`pathspec.rs:20-32`）；无嵌套仓库检查 | 不具备（fork 独有，见 F6/F7） |
| 回滚未暂存改动 | `RollbackTo::Index`(`actions.rs:714`)、`git_rollback` 的 `to == Index` 分类(`actions.rs:764`)、`discard_unstaged`(`actions.rs:828`)、`Git::discard_unstaged`(`editor/git/commit.rs:15`) | 具备；fork 以 `restore_worktree` + `rollback_status` 达到同一效果（F8/F9/F10） |
| 暂存区文本变化后重新比较已打开的差异 | `index_changed`(`state.rs:165`)、`Outcome::IndexText`(`commit.rs:728`)、`sync_index_texts`(`staging.rs:366`)、`index_text_arrived`(400) | 具备；fork 只有 `index_version`(`commit.rs:831`) 使整页重新比较（`app/git.rs:1354`），没有逐文件索引文本缓存 |
