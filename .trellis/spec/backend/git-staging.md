# Git 暂存与提交：跨层契约

改提交面板、暂存操作、回滚或 Git 差异基准前先读这一页。提交来源是真实 Git 索引；暂存区视图默认关闭，开启后以索引为准显示两组，未开启时用勾选式（`HEAD` ↔ 工作区）。

## 1. 适用范围

- `winc-editor::git` 的索引操作、工作区恢复与提交。
- `winc-app` 的改动分组、差异基准、确认归属、保存顺序与写操作队列。

## 2. 签名

```rust
impl Git {
    // crates/winc-editor/src/git.rs
    pub fn stage(&self, root: &Path, paths: &[PathBuf]) -> Result<String, String>;
    pub fn commit_status(&self, root: &Path, cancel: &Cancel) -> Result<Status, String>;

    // crates/winc-editor/src/git/commit.rs
    pub fn unstage(&self, root: &Path, paths: &[PathBuf]) -> Result<(), String>;
    pub fn discard_unstaged(&self, root: &Path, paths: &[PathBuf]) -> Result<(), String>;
    pub fn stage_content(
        &self, root: &Path, path: &Path, content: Vec<u8>,
    ) -> Result<(), String>;
    pub fn rollback(
        &self, root: &Path, paths: &[PathBuf], added: &[PathBuf],
    ) -> Result<(), String>;
    pub fn commit_with(
        &self, root: &Path, message: &str, options: CommitOptions,
    ) -> Result<String, String>;
}
```

`CommitOptions` 的字段为 `all`、`amend`、`sign_off`、`no_verify`；`all` 时命令加 `--all`，`amend` 时加 `--amend`。

应用层：

```rust
// crates/winc-app/src/app/git/commit/actions.rs
App::confirmed_commit(&mut self, root: &Path, request: CommitRequest);
App::git_rollback(&mut self, paths: Vec<PathBuf>, to: RollbackTo);

pub enum RollbackTo { Head, Index }

// crates/winc-app/src/app/git/commit/staging.rs
pub(super) enum StageJob {
    Add(Vec<PathBuf>),
    Remove(Vec<PathBuf>),
    Part { path: PathBuf, hunk: LineHunk, line: Option<StageLine>, on: bool },
}
```

`CommitRequest { sync: Option<bool>, confirmed: bool }` 携带推送／同步意图和确认状态。提交范围 `CommitScope::{Staged(usize), All(usize), Nothing}` 由 `CommitScope::of(status)` 给出。

## 3. 契约

- **默认值**：`Setting::GitStagingArea` 的开关状态取 `config.git_staging_area == Some(true)`；启动和新窗口不写入这一项，未设置时显示勾选式。设置页开关与提交面板菜单项读写同一个值。
- **行内入口**：组标题、文件行最右是 ＋／−（`CommitTarget::GroupStage`／`StageFile`），悬停时出现；暂存区没有回滚按钮（− 即撤回到更改区），整组回滚只在更改区。命中区域存在 `App::hits.commit`（`crates/winc-app/src/app/hits.rs`），不另建字段。
- **目录批量范围**：`CommitRows::dir(group, dir)`（`crates/winc-app/src/app/git/commit.rs`）取得当前组内的全部成员，包含折叠的子目录；复用 `App::stage_paths` 排队写入。已暂存组使用 −，更改与未跟踪组使用 ＋；浏览历史、勾选式与冲突目录不提供此按钮。绘制后的状态代次变化时拒绝旧命中，名称裁剪、悬停提示与鼠标移入按钮后的命中保持一致。
- **目录长名与固定行**：暂存按钮跟在展开后的目录全名之后；`CommitOverflow`（`crates/winc-app/src/app/git/commit/list.rs`：`row`、`version`、`y`、`spill`）保存写全名的那一行的溢出范围，列表内外的文字与按钮采用相同的展开进度和裁剪边界。按钮命中先于目录溢出命中；顶部固定目录按固定行的纵向范围裁剪，保留侧栏外按钮的横向命中。
- **行身份**由 `(仓库根目录, CommitGroup, 路径)` 组成。右键、多选、目录和空格键保留组身份，同一路径在两组分别提供暂存和取消暂存。整文件暂存处理工作区侧改名的两个路径，取消暂存处理索引侧改名的两个路径。
- **分组**：合并更改（有冲突时）／已暂存的更改（`staged.is_some()`）／更改（`unstaged.is_some()`）。未跟踪未忽略文件在「更改」，暂存区视图中不单独成组。
- **差异基准**：已暂存 = `HEAD` ↔ `index_content`，只读；更改 = `index_content` ↔ 当前文档或磁盘。`HEAD` 不变而 index 变化时也要刷新两侧。
- **比较类型**：`crates/winc-app/src/app/git/diffs.rs` 的 `DiffKind` 是唯一来源——`Unstaged`（暂存区↔工作区：更改组、`git_show_changes`、文件树预览）、`Staged`（`HEAD`↔暂存区：已暂存组，右侧只读）、`Whole`（`HEAD`↔工作区：勾选式与冲突中的文件）。`CommitState::hunk_inclusions(entry, view, kind)` 按它给出块／行的 `Pick`。行号栏改动标记与回滚以暂存区为基准（`LineChanges::staged`、`staged_fingerprint`、`staged_is`，基准内容先读 `index_content`、没有时读 `head_content`），界面写入暂存区后调用 `LineChanges::index_changed` 作废。
- **部分暂存状态**：`CommitState::hunk_inclusions(entry, view, kind)` 在暂存区视图用 `winc_core::diff::staged_picks(head, index, work, hunks)` 算出每段与每行的 `Pick`，缓存于 `IndexText { text, picks }`，缓存键为各段旧侧的行号集合。`App::sync_index_texts` 只读取打开着差异、且有已暂存内容的文件的暂存区文本，经 `Outcome::IndexText(root, path, version, Option<String>)` 回到 `CommitState::set_index_text`；`index_version` 变化或暂存尚未写完时丢弃结果。暂存区内容不是文本时该文件按整文件处理。
- **写入**：整文件暂存／取消暂存走 `Git::stage`／`Git::unstage`；部分暂存由 `winc_core::diff::stage`／`unstage` 算出新内容，`Git::stage_content` 用 `hash-object -w --stdin` 与 `update-index --add --cacheinfo` 写入，文件模式取自工作区。符号链接只按整文件暂存、取消暂存（`stages_by_hunk` 对 `entry.is_symlink` 返回 false）。
- **路径**：`crates/winc-editor/src/git/pathspec.rs` 的 `relative_all` 给每个路径加 `:(literal)`，`path_batches` 按 24 000 字节分批，适配 Windows 命令行长度。暂存、取消暂存、回滚与提交按字面路径操作，不额外拦截符号链接、普通目录或嵌套仓库。
- **回滚**：`RollbackTo::Index` 走 `Git::discard_unstaged`（`git restore --worktree --`，保留索引）；`RollbackTo::Head` 走 `Git::rollback`（已跟踪文件 `git restore --source=HEAD --staged --worktree`，新增文件从索引移除，工作区文件由调用方送废纸篓）。暂存区视图的「更改」用 Index，勾选式用 Head。单项未跟踪文件和暂存删除后同路径重建的工作区文件送废纸篓；目录和组动作按选中组取目标，「放弃所有更改」只收集受跟踪的未暂存改动。确认框绑定发起仓库、基准与候选集合，执行前重读目标状态。
- **保存**：勾选式与暂存区中的部分暂存直接读磁盘内容，暂存前不保存缓冲。`CommitScope::All` 时先保存所有受跟踪且未冲突文档的未保存修改；冲突文件先保存，再按磁盘内容检查冲突标记。保存失败或磁盘冲突时停止写索引。取消暂存只写索引。
- **提交**：暂存区非空时提交索引，执行 `git commit --file=- --cleanup=whitespace`；修改上次提交时加 `--amend`。暂存区为空且工作区有改动时范围是 `All`，按钮显示「提交全部」，执行 `git commit --all`，不弹暂存确认。范围是 `Nothing` 且没有冲突、其他仓库暂存内容时提示无可提交内容。修改上次提交、合并或变基暂停时只提交当前仓库；其他仓库有暂存内容时当前仓库只提交已暂存部分。提交按顺序提交当前仓库与其他仓库，其中一个失败就停下，已提交的保留；提交失败保留索引和提交草稿。
- **互斥**：由当前项目的暂存队列和提交、分支忙碌状态协调，同一时刻只运行一个写操作；写完后重读状态并调用 `sync_index_texts`。其他项目或终端对同一索引的写入可与当前项目的操作交错。
- **差异视图**：`crates/winc-app/src/view/diff.rs` 的 `draw_body(app, frame, view, parts, (scroll, shift), pos, edit, hits)` 接收上游折叠过渡 `(scroll, shift): (Scroll, Option<&FoldShift>)`，命中写入 `hits: &mut Vec<(Rect, DiffTarget)>`；`drawn_rows(view, body, (scroll, shift), pos, line_height)`。横向滚动沿用上游 `DiffHScroll`／`DIFF_HSCROLL`，两侧滑块由同一个滚动位置驱动。
- **文案**：`en-US` 与 `zh-CN` 成对增删；`winc-i18n` 的键一致与未使用消息测试必须保持通过。

## 4. 校验与错误

| 条件 | 结果 |
| --- | --- |
| 选择对应的内容已变化（保存、格式化、外部修改） | 返回选择已变化，刷新差异并提示重新选择；禁止回退为整文件暂存 |
| `index.lock` 被占用 | 返回 Git 的原因；index 不变 |
| 二进制、非 UTF-8、冲突条目 | 明确报错，部分操作不执行 |
| 符号链接或按普通文件检出的 `120000` 记录 | 只提供整文件暂存与取消暂存，不显示块／行操作（`git-stage-partial-symlink`） |
| 暂存目标从文件变为普通目录 | `:(literal)` 只防通配符；Git 仍按目录展开，目录内文件一并暂存 |
| 尚无首个提交时取消暂存 | `git rm --cached --force` 移除索引条目，工作区文件保留 |
| 暂存路径中仍有冲突标记 | 跳过该文件并提示 `git-commit-unresolved-conflicts`；提交前再检查磁盘内容 |
| 合并／拣选／还原进行中 | 部分操作不可用；提交使用当前 index |
| 提交被钩子或身份拒绝 | 保留 index 与提交信息，显示原因 |
| 项目关闭或换仓库时结果到达 | 按仓库根与请求编号丢弃，不写入当前项目 |
| 回滚目标的仓库、基准或候选范围变化，或目标正在保存 | 停止回滚并提示重新检查 |
| 提交、撤销确认的仓库改变，或撤销目标不再是 HEAD | 停止原操作 |

## 5. 情形

- 好的回滚案例。v1 已提交、v2 已暂存、磁盘为 v3，从「更改」回滚后磁盘与索引均为 v2，`HEAD` 仍为 v1（`RollbackTo::Index` 只改工作区）；提交后 `HEAD` 为 v2。
- 基准：只暂存一个文件的全部改动；其他已暂存文件保持原状。
- 坏：`git add` 委托给 shell 字符串拼接，路径里的 `[`、`*`、`?` 被当成通配符，连带暂存别的文件。

## 6. 必须的测试

- 提交只含索引：`crates/winc-app/src/app/snapshot/git/commit/staging.rs` 的 `only_the_staged_hunks_are_committed`、`only_the_staged_lines_are_committed`；终端暂存走磁盘内容：`crates/winc-app/src/app/snapshot/git/commit/names.rs` 的 `files_staged_in_the_terminal_commit_what_is_in_the_working_tree`。
- 部分暂存与取消：`a_file_edited_after_staging_is_partly_staged`、`identical_changes_are_staged_one_by_one`，以及 `crates/winc-editor/src/git/tests.rs` 的 `staging_records_edits_and_deletions_literally`。
- 分组与差异基准：`the_staging_view_groups_staged_changes_and_has_plus_and_minus`。
- 目录与标签页菜单：`the_tree_and_tab_menus_stage_and_roll_back_a_changed_file`。
- 终端暂存后勾选状态：`files_staged_in_the_terminal_show_as_checked_and_commit_the_index`。
- 提交范围与按钮：`the_commit_button_says_commit_all_until_something_is_staged`。
- 设置与菜单同一个开关：`the_staging_area_setting_and_the_menu_item_are_one_switch`。
- 符号链接：`symbolic_links_have_no_partial_staging_controls`；整文件操作由 `whole_staging_and_unstaging_preserve_the_link_mode_and_target` 覆盖。
- 其他仓库的暂存内容：`crates/winc-app/src/app/snapshot/git/commit/others.rs` 的 `staged_files_of_other_repositories_are_committed_alongside`。
- 路径字面：`whole_staging_and_unstaging_preserve_the_link_mode_and_target` 覆盖 `:(literal)` 与链接模式。
- 回滚基准：`restoring_the_worktree_uses_only_the_index_even_before_the_first_commit`。
- 撤销提交保留暂存：`undoing_a_commit_keeps_its_changes_staged`。

运行 `cargo test -p winc-editor --lib git::tests` 和 `cargo test -p winc-app --lib snapshot::git::commit`。测试仓库在 `git init` 后设置 `core.autocrlf=false`，不依赖本机全局配置。

## 7. 错误与正确写法

```rust
// 错误：只用路径当身份，同一文件的两组会互相覆盖。
row(&mut self, path: &Path)

// 正确：组与路径一起作为身份。
row(&mut self, group: CommitGroup, path: &Path)
```

```rust
// 错误：提交时把勾选内容加入 index，改变用户的暂存区。
command.args(["commit", "--only", "--"]).args(paths);

// 正确：提交真实 index，暂存由独立操作完成。
command.args(["commit", "--file=-", "--cleanup=whitespace"]);
```

```rust
// 错误：部分暂存失败后整文件暂存。
if stage_partial(..).is_err() { git.stage(root, &[path]).map(|_| ())?; }

// 正确：返回原因，刷新后让用户重新选择。
stage_partial(root, &path, &content)?;
```

```rust
// 暂存区视图的「更改」回滚，使用索引恢复工作区。
git.discard_unstaged(root, &paths)?;
// git.rollback(root, &paths, &added) 仅用于勾选式的 HEAD 回滚。
```
