# 设计：暂存子系统改接上游实现并移植其余改动

## 1 目标与边界

- 暂存子系统的实现、状态与行为以 `upstream/main` @ `4b821907`（v0.2.145）为准；fork 独有的暂存加固与默认值按 [merge-report.md](merge-report.md) §3 删除，例外是 `crates/winc-app/src/app/git/commit/state.rs:433` 的 `!entry.is_symlink` 一行。
- 其余上游改动按 A 类 96 条提交移植，B 类（依赖一窗口一 App）不取。
- fork 的 F01–F08、F21（单窗口承载多个项目、窗口交接、系统关闭退出）不动。

## 2 暂存改接的结构

上游把暂存拆成三层，fork 缺的是第三层（应用层状态）所需的数据结构：

| 层 | 位置 | 改动 |
| --- | --- | --- |
| 纯文本算法 | `crates/winc-core/src/diff/staging.rs` | 已在 fork 中，无需改（上游多 `take_hunk`/`drop_hunk`，随上游一并取） |
| 命令层 | `crates/winc-editor/src/git/commit.rs`、`crates/winc-editor/src/git.rs`、`crates/winc-editor/src/git/pathspec.rs` | 取上游 `stage`/`stage_content`/`unstage`/`discard_unstaged`，删 `restore_worktree`/`rollback_status`/`check_partial_path`/`check_index_paths`/`stage_all_if_empty` |
| 应用层 | `crates/winc-app/src/app/git/commit/{staging,actions,list,press}.rs`、`commit.rs`、`commit/state.rs`、`app/git/diffs.rs` | 取上游队列与状态更新，补四个缺失结构 |

### 2.1 四个缺失结构

| 结构 | 作用 | 落地方式 |
| --- | --- | --- |
| `IndexText { text, picks }` | 每文件暂存区文本与已暂存段落缓存 | 新增 `crates/winc-app/src/app/git/commit/state.rs`，`CommitState::index: HashMap<PathBuf, IndexText>` |
| `CommitState::index_text`/`set_index_text`/`index_changed` | 读写缓存并触发重新比较 | 在 `commit/state.rs` 增加，`index_changed` fork 已有，改为按路径失效 |
| `Outcome::IndexText(root, path, version, text)` | 后台写完暂存区后把新文本送回前台 | `crates/winc-app/src/app/git/commit.rs` 加变体，`poll_commit` 分派 |
| `CommitRows::file_rows` + `files()` | 同一路径两组各一行的行定位 | `commit.rs` 的 `CommitRows`，`list.rs` 的 `file_row`/`commit_file_row_at` 依赖 |

`DiffKind` 不新增类型：fork 的 `Compare` 与上游 `DiffKind` 语义一一对应，在 `app/git/diffs.rs` 加 `pub use` 别名，`staging.rs` 内用别名，避免 20 处改名。

### 2.2 数据流

1. 用户点击暂存 → `CommitTarget::{StageFile,DirStage,GroupStage}`（`press.rs`）算出路径
2. `stage_paths`/`stage_part` 先把结果写进当前 `status.entries`（前台先行），再 `push_staging(StageJob::{Add,Remove,Part})`
3. `pump_staging` 在有可见活动时只处理一个作业，其余排队；作业通过 `run_git_job` + `spawn_git` 执行
4. 完成后 `Outcome::IndexText` 回送索引文本 → `index_text_arrived` 写缓存并失效差异；`Outcome::Staged` 触发 `git_refresh`
5. 提交等待 `staging_active()` 为假时才发出 `git commit`

### 2.3 删除清单与替代

按 `research-staging-graft.md` §3 的 F1–F18 逐项删除；用户可见行为变化见 `merge-report.md` §3。回滚未暂存改动改走 `RollbackTo::{Head,Index}` + `discard_unstaged` + `status_in`。

## 3 移植 A 类提交

按 `research-commit-classification.md` §5 的 11 批；每批内按提交顺序应用，每条落地后 `cargo check -p <crate>`。第 5 批（语法 DFA，15 条）整组不可拆，需同时改 5 处调用点（`crates/winc-app/src/app/git/changes.rs`、`crates/winc-app/src/shell_integration/registry.rs`、`crates/winc-app/src/view/editor/places.rs`、`crates/winc-app/src/view/workspace/search_dialog.rs` 与安装器文件关联）。第 11 批的 #51、#55 依赖 B 类 API，暂缓。

## 4 许可证

取 `be2eb96c`：`LICENSE`、`NOTICE`、根 `Cargo.toml` 的 `license`、`VERSION`（`0.2.145`）、设置页页脚（`crates/winc-app/src/layout/settings.rs` 的 `footer` 与 `SETTINGS_FOOTER_GAP`、`crates/winc-app/src/layout/settings/about.rs`、`crates/winc-app/src/app/snapshot/settings.rs` 的测试）与双语文案。

## 5 取舍

| 决定 | 原因 |
| --- | --- |
| 不新增 `DiffKind` 类型，用 `Compare` 别名 | 两类型字段与语义一致，改名会波及 20 处且无收益 |
| 保留 `!entry.is_symlink` | 删除后部分暂存会改写符号链接目标，属数据损坏面 |
| `CommitState::commit_queued` 保留 fork 的 `Option<CommitRequest>` | 改动面 12 处 → 0 处，且 `CommitRequest` 携带的 `confirmed` 不影响上游行为 |
| 回滚未暂存改走上游 `discard_unstaged` | 与上游一致；fork 的 `restore_worktree` 是同一条 `git restore --worktree` |
| 暂存区视图默认关闭 | 用户决定，与上游一致 |
