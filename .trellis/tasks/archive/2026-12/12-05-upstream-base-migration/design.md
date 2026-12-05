# 设计：迁移到上游 v0.2.441 基线并重做自有功能

## 1. 基线与分支

| 项 | 内容 |
| --- | --- |
| 新基线 | `fcd78edf`（`upstream/main`，v0.2.441）。`dev` 与它的合并基点是 `e7d6fefb`（v0.1.733） |
| 试验分支 | `feat/upstream-base`，`git switch -c feat/upstream-base fcd78edf`，在当前工作树操作以复用 `target/` |
| 基线提交 | 恢复工具文件与仓库级 fork 差异（§2）；`git diff fcd78edf <基线提交> -- crates` 为空 |
| 功能提交 | 每个 F 一个或多个提交（§4 顺序）；提交说明写 F 编号、落点、检查结果 |
| 合回 | `git switch dev && git merge --no-ff feat/upstream-base`；冲突全部按分支树解决（结果树 == 分支树），门禁 `git diff --stat feat/upstream-base dev` 为空、`git merge-base --is-ancestor fcd78edf dev` |

合回时 `dev` 的 `crates/winc-app`、`crates/winc-i18n`、`winc-render` 整体被分支树取代：`dev` 侧这些文件承载的是旧结构上的 F 实现，分支侧是同一批 F 在新结构上的实现，不存在「取上游丢 F」。

## 2. 基线提交内容

| 类别 | 处理 |
| --- | --- |
| 工具文件 | `git checkout dev -- .trellis .agents .pi AGENTS.md` |
| 品牌（E06） | `git checkout dev -- README.md README.zh-CN.md`；删除 `.github/FUNDING.yml` 与 `.github/assets/qq-group.jpg`（赞助入口） |
| 排除项 | 删除 E01 `.github/workflows/ci.yml`、E04 `.github/workflows/release-winget.yml` 与 `release/windows/winget.sh`、E09 `.github/workflows/{drafts,issue-triage,labels}.yml` 与 `.github/labels.json` |
| F20 | `release/windows/package.ps1` 与 `release/README.md` 取上游后重放 fork 的 2 行 + 6 行改动（若上游已覆盖则不重放）；`.cargo/config.toml` 的 `+crt-static` 随上游 |
| 许可证与版本 | `LICENSE` 两边相同；`NOTICE`、`VERSION`（0.2.441）取上游 |
| `.gitignore` | 取上游（上游跟踪 `.winc/run.json`） |

## 3. 结构映射（上游一窗口一 `App` → fork 单窗口多项目）

依据：[窗口层清单](../12-05-sync-upstream-02441/research/upstream-base-migration-inventory.md) §B、§E。

| 上游 `fcd78edf` | fork 落点 | F |
| --- | --- | --- |
| `Winc.windows: Vec<Slot{key, app, config_rev, active_at}>`，每个 `App` 在 `resumed` 创建系统窗口 | `windows` 即项目列表；`ApplicationHandler::resumed` 只对 `active` 调 `app.resumed`；`Winc::new_window` 创建 `App` 后不建窗，直接 `activate` | F01 |
| `Winc::activate` 只改 `active`/`active_at`/`lsp.focus` | 叠加 `take_window`/`put_window` 交接、`projects_reveal`、`refresh_shared`，保留 `lsp.focus(Some(key))` | F01 |
| `FrameState { renderer: Option<FrameRenderer>, fonts: FontSystem, display_link, … }`（`pub(in crate::app)`） | `Shell` 与 `take_window`/`put_window` 定义在 `crate::app::lifecycle::window`，`pub(crate)` 暴露给 `Winc`；`Shell { handle/window, renderer: FrameRenderer, window_input, traffic_lights, display_link, shell_state }` | F01 F16 F21 |
| `resumed` 步骤：`WindowInput::new` → `corners_supported` → `cloaked` → `Renderer::with_font_system` → `TrafficLights::new` → `sync_zoom` → `sync_window_corners` → … → `relayout` → `redraw` → `sync_window_input` → `set_visible` → fullscreen → display_link | `put_window` 接回后补 `sync_window_corners`、`sync_fullscreen`、`minimized`/`cloaked`/`corner_radii`，再 `relayout`/`redraw`/`sync_window_input`；`App::new` 的 `fonts` 取当前项目 `frame.fonts.clone()`，`themes` 取 `Template.themes` | F01 F16 F21 |
| `touch.window_input = WindowInput::new(&window)`（Windows） | `Shell.window_input` 随窗口交接：切走 `touch.window_input.take()`，接回 `put_window` 后 `sync_window_input()` | F21 |
| `Request::NewWindow(Option<PathBuf>)`/`NewWindowFile`/`RestoreWindow(PathBuf)` | 语义改为「新项目」，不建系统窗口；首个目录所在项目持窗 | F05 F08 |
| `Request::MoveToNewWindow(key, Handoff)` | 「移到新项目」：新建空白项目并 `adopt_documents` | F01 |
| `Request::DragOver`/`DropOn`、`window_at_cursor(except)`、`Shared.windows: Vec<(WindowKey, Weak<Window>)>` | 单窗口下 `refresh_shared` 只登记持窗项目，`window_at_cursor` 恒为 `None`，请求不产生 | — |
| `Quitting { asking, rest, agreed }`，`advance_quit` 逐窗口询问并等 `shared.lsp.running()` | 加 `Quitting.active`（退出发起项目）；`ask_to_quit(key)` 先 `activate(key)`；全部同意后 `activate(active)`；`ask_on_quit` 计算加 `quit_in_progress()` | F07 |
| `ask_before_close`/`close_confirmed`/`close_window_confirmed`/`finish_close`/`close_window_now`/`stage_closed_workspace` | `CloseRequest::CloseProject`；`request_close_window` 非 macOS 直接 `request_quit`；`finish_close` 的 `CloseProject` 分支置 `project_closed`；`deferred_close`/`defer_close`/`resume_deferred_close` 对接 `ask_before_close`/`close_confirmed` | F06 F07 F16 |
| `Winc::drop_closed`（全部隐藏时保留） | `settle_projects`：`retain(open)`，优先激活下一项，末项选上一项 | F06 |
| `open_targets -> Opened { problems, jumps, project }`、`restore_windows(&others)` | `Opened` 加 `projects: Vec<PathBuf>`；`restore_windows` 对每个 `others` 建后台项目并 `Request::Focus(first)`；`restore_folderless_project`（`backups/empty`） | F05 F08 |
| `remember_windows`（`session_key()`）、`exiting` | `others` = 非当前项目的 `session_key()`；`exiting` 当前项目最后保存，`State::last` = 退出发起项目 | F08 |
| `Shared`（上游含 `lsp`、`remote_project`、`clipboard_writes`…） | 整体采用上游，加回 `projects: RefCell<Vec<Project>>`；`refresh_shared` 重建 | F01 F04 |
| `Layout::compute(width, height, panel_width, …)`、`relayout` | 以 fcd78edf 的 `compute` 为底加 `projects_width` 参数与 `Layout.projects`；常量 `PROJECT_ROW/GAP/PAD`、`projects_max_scroll`；`theme.rs` `PROJECTS_WIDTH`；`view.rs` 画 `draw_projects` | F02 F04 |
| `input/mouse/{target,click,drag}.rs`、`mouse.rs`、`scroll/wheel.rs` | `regions.rs` 三函数；`hover_at` 先判 `project_at`；`layout.projects` → `Target::Blocked`；左键按下 `Drag::Project`/`Request::CloseProject`；松开 `Request::Focus`/`MoveProject`；`scroll_projects` | F02 F03 F06 |
| `app.rs`、`startup.rs` | `projects_hits/projects_close/projects_keys/projects_scroll/projects_reveal`、`deferred_close`、`project_closed`、`Hover::Project/ProjectClose`、`Drag::Project` | F01–F03 F06 F07 |
| `keymap/action.rs` | `Action::CloseProject`、`cmd-close-project` | F06 |
| `workspace/files.rs`、`editor/format.rs::save_with_notes`、`git/worktree.rs::confirm_remove_worktree`、`git/location_picker.rs` | `Pick::SaveAsClosing` 续接关闭；保存后 `resume_deferred_close`；后台项目走应用内确认；`open_folder(&place.path)` | F05 F07 |
| `macos/dialogs.rs::show_panel/alert(window, …)` | 后台项目需要 sheet 时先 `activate`，或借用持窗项目的 `system_window()` | F07 F16 |
| `State`（`last`/`otherWindows`/`sessions`/`places`，两边相同） | 不改 `winc-config` | F08 |

## 4. 提交顺序与依赖

```text
0 基线提交（§2）
1 winc-editor：F12 Entry.is_symlink/SYMLINK_MODE；F17 test_util::quiet + autocrlf fixture + quiet 包装
2 F11 部分暂存边界（依赖 1）：stages_by_hunk、picks.rs 守卫、app/diff.rs 提示、git-stage-partial-symlink、测试
3 F14 复制工作树名：context_menu、location 菜单、run.rs、git-location-copy-name、测试
4 F15 格式化作业号：format.rs、tests、snapshot
5 F09 补充：提交前后台重读状态、rollback_busy() 守卫；F12 补充：flip_staged、index_changed（核对上游改动检测后）
6 F17 app 侧：path_label（提交行路径 /）、snapshot/git.rs autocrlf
7 F01 核心：Shell 交接、activate、resumed 只为当前项目建窗、new_window 不建窗、Shared.projects、app.rs 字段、lib.rs 打开路由骨架、window/tests.rs；snapshot/windows.rs 测试骨架改单窗口
8 F02/F04 列表布局、绘制、滚动与命中；F03 拖拽排序；snapshot/projects.rs
9 F06 关闭项目；F07 提示归属、推迟关闭、退出协商；closing_the_shared_window_*
10 F08 现场与恢复：restore_folderless_project、restore_windows、remember/exiting 顺序；snapshot/workspace/session.rs
11 F21 WindowInput 交接；native_input.rs
12 F16 macOS 隐藏窗口、交接时终端焦点；terminal/tests.rs、events/tests.rs
13 F05 打开路由收尾：多目录、worktree、外部打开
14 F09–F18/F20 保留表核对与测试名修正
15 文档：fork-features.md、fork-maintenance.md、SKILL.md、spec
16 合回 dev、推送、归档旧任务
```

- 7 必须先于 8–13：它们都依赖 `Shell` 与项目列表字段。7 落地时上游 `snapshot/windows.rs` 的 27 个用例按单窗口语义分类：13 个同名用例改写为单窗口断言，`tabs_moved_to_a_new_window_*`（2）改写为「新项目」，`tree_items_dragged_*`（3）、`each_folder_reopens_at_the_window_frame_it_was_closed_with` 删除并在保留表登记，`closing_one_of_two_windows…`、`the_last_window_quits_when_set_to` 随 9 改写，其余保持。
- 1–6 与 7–13 互不依赖，可并行评审；每步门禁见执行计划。

## 5. 上游等价项（不重做）

| F | 依据（`fcd78edf`） | 保留表动作 |
| --- | --- | --- |
| F09 核心 | `CommitScope`（`state.rs:439-459`）、`commit_attempt`（`actions.rs:475`）`--all`、不弹确认 | 「上游等价」+ §4 第 5 步补充 |
| F10 | `== Some(true)` 三处（`startup.rs:21`、`switches.rs:73/195`、`staging.rs:224`）、`StageFile/GroupStage/DirStage`、`CommitRows::dir` | 「上游等价」；删 fork 键 `menu-commit-roll-back`、`git-rollback-index-detail` |
| F12 队列 | `StageJob`、`push/pump_staging`、`IndexText`、`sync_index_texts` 相同 | 「上游等价」+ 补充 |
| F13 | `BranchOp::CopyName`、`TagOp::CopyName`、忙碌可用、`set_clipboard(name,false)` | 「上游等价」，dev 测试按上游四组布局改写 |
| F16 非交接部分 | traffic lights、display link、`terminal.rs:608-609` 焦点解除 | 「上游等价」+ 交接部分归 §4 第 12 步 |
| F17 动画/首帧测试 | 上游 801a5d36/da2439ef 删除 | 删除 `the_refresh_button_spins…`、`typing_shows…`、`snapshot/animation.rs`，契约改写 |
| F18 | `ci.yml` 继续 E01 删除 | 新增 E09 |
| F20 | `release/windows/*` 全部上游文件，fork 无自有修改 | 契约更新：6 个 `winc-server-*`、`icons/`、ARM64 target |
| i18n 16 个旧上游键 | 上游替代键见非窗口层清单 §11 | 删除 |

## 6. 兼容与回滚

- 状态文件：`State` 结构不变；`otherWindows` 即后台项目列表，`last` 为退出发起项目。
- 旧构建读新状态文件无影响（键集不变）。
- 每个功能提交可单独 `git revert`；合回前 `dev` 不动；合回后整体可一次 revert。
