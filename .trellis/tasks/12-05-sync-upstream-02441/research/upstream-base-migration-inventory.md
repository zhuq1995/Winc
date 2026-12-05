# 上游基线迁移清单：fork 窗口层（F01–F08、F16、F21）落在 fcd78edf 上

| 项 | 值 |
| --- | --- |
| fork 窗口层基线 | `e7d6fefb`（v0.1.733，`crates/winc-app` 的真实合并基线） |
| 当前分支 | `dev`（`0ff66018`） |
| 目标基线 | `fcd78edf`（upstream/main，v0.2.441） |
| 旧实验 | `da601852`（`merge/upstream-main`，v0.1.970 整仓合并）+ `stash@{0}`（`770e0ca1`） |
| 功能清单 | `.agents/skills/winc-merge-upstream/references/fork-features.md` |
| 规范 | `.trellis/spec/backend/window-projects.md` |

行号约定：无前缀 = `dev` 工作树；`fcd78edf:path:N` / `e7d6fefb:path:N` = 该版本的行号。所有行号来自 `rg -n` / `git show <rev>:<path>`，diff 统计来自 `git diff --numstat`。

祖先关系：`git log dev..e7d6fefb` 为空、`e7d6fefb..dev` 82 条；`dev..fcd78edf` 1271 条、`fcd78edf..dev` 82 条；`da601852` 已在 `dev` 内（`2ba302fb` Merge branch 'merge/upstream-main' into dev，2026-11-16）。

---

## A. fork 窗口层相对 e7d6fefb 的差异

### A.1 逐文件 numstat（`git diff --numstat e7d6fefb dev -- <窗口层文件>`）

合计 34 文件 **+2486 / −404**。其中 `app/editor/format.rs`（110/23，F15 + 上游移植）、`app/git/worktree.rs`（40/49）、`app/workspace/files.rs`（37/23）、`app/lifecycle/events.rs`（23/13）、`app/workspace/session.rs`（34/8）、`theme.rs` 的 `TokenKind::Warning/Separator`、`SETTINGS_FOOTER_GAP`、`view/workspace/panel.rs`（6/1）为上游移植或 F15，不属于窗口层；扣除后窗口层约 **+2100 / −330**，测试约 **+1030**。

| 文件 | +/− | fork 新增构造 | F |
| --- | --- | --- | --- |
| `crates/winc-app/src/winc.rs` | 380/191 | `Project` L104-113；`ShellState` L115-128；`Shell` L130-150；`Request::MoveProject(WindowKey, usize)` L94、`Request::CloseProject(WindowKey)` L96；`Shared::projects` L238；`Quitting{active, asking, rest}` L271-279；`restore_folderless_project` L350；`restore_windows`（复用空白项目）L380；`quit_in_progress` L512；`advance_quit`（结束后切回 `active`）L525；`ask_to_quit`（先 `activate`）L587；`refresh_shared`（重建 `projects`）L612；`open_projects` L701；`window_for` L766；`is_blank` L780；`activate`（交接 `Shell`）L803；`close_project` L826；`move_project` L835；`settle_projects` L846；`new_window`→项目 L882；`project_for` L900；`add_project` L922；`remember_windows`（`editor.root()`）L961；`resumed` 只给当前项目建窗 L987；`exiting` 当前项目最后保存 L1070；`project_label` L1082 | F01 F04 F05 F06 F07 F08 F16 F21 |
| `crates/winc-app/src/winc/tests.rs` | 32/0 | `active_for_test`、`set_active`、`settle_for_test`、`apply_request_for_test`、`launched_for_test`、`window_for_test`、`move_project_for_test`、`remember_windows_for_test` | 测试 |
| `crates/winc-app/src/app.rs` | 48/9 | `projects_hits: Vec<(Rect, WindowKey)>` L842；`projects_close` L844；`projects_keys: Vec<WindowKey>` L846；`projects_scroll: f32` L848；`projects_reveal: bool` L850；`deferred_close: Option<CloseRequest>` L922；`project_closed: bool` L924；`Hover::Project(WindowKey)` L542、`Hover::ProjectClose(WindowKey)` L544；`Drag::Project { key, start_y, from, drop }` L731-737 | F01 F02 F03 F06 F07 |
| `crates/winc-app/src/app/lifecycle/startup.rs` | 7/0 | 上述 7 个字段的初始化 | F01 |
| `crates/winc-app/src/app/lifecycle/window.rs` | 168/12 | `projects_width` L68；`has_window` L77；`take_window_state` L82；`put_window_state` L119；`take_window` L151；`put_window` L178；`wake_window` L223；macOS `hide_window` L242 | F01 F02 F16 F21 |
| `crates/winc-app/src/app/lifecycle/window/tests.rs` | 108/0 | `shell_handoff_preserves_frame_controls_modifiers_and_clears_preedit` L16；`shell_handoff_applies_current_appearance_to_the_configured_named_theme` L67 | 测试 F01 F16 |
| `crates/winc-app/src/app/lifecycle/closing.rs` | 86/20 | `CloseRequest::CloseProject` L24；`request_quit`（`closing_pending`/`save_pending` 时 `defer_close(Quit)`）L79；`request_close_window`（非 macOS 直接 `request_quit`）L93；`closing_pending` 含 `deferred_close == Some(Quit)` L115；`request_close_project` L138；`defer_close` L149；`resume_deferred_close` L159；`finish_close` 的 `CloseProject` 分支 L355；`close_window_now` L397 | F06 F07 F16 |
| `crates/winc-app/src/app/lifecycle/events.rs` | 23/13 | `CloseConfirmed(false)` 时 `deferred_close = None`；其余为上游移植 | F07 |
| `crates/winc-app/src/app/lifecycle/backup.rs` | 1/0 | 仅 `#[cfg(target_os = "macos")]` | — |
| `crates/winc-app/src/lib.rs` | 19/7 | `open_targets(editor, args) -> (Vec<String>, Vec<PathBuf>)` L297；`open_targets` 返回的目录进 `projects` L162；`others` 仅无目标且非 one-off 时读 L188；`restore_folderless_project` L273；`open_projects` L276；`restore_windows(&others)` L277 | F05 F08 |
| `crates/winc-app/src/main.rs` | — | 不存在；可执行入口是 `crates/winc/src/main.rs`（8 行，两个版本相同） | — |
| `crates/winc-app/src/layout.rs` | 47/6 | `Layout::projects: Rect` L38；`compute(width, height, projects_width, panel_width, shown, search_rows, picker_rows, gutter_width, status_height)` L106；`PROJECT_ROW = 30.0`、`PROJECT_GAP = 2.0`、`PROJECT_PAD = 6.0` L265-267；`projects_max_scroll(count, height)` L269 | F02 |
| `crates/winc-app/src/layout/tests.rs` | 10/9 | `compute` 多传 `projects_width` | F02 |
| `crates/winc-app/src/theme.rs` | 7/0 | `pub const PROJECTS_WIDTH: f32 = 190.0;` L658 | F02 |
| `crates/winc-app/src/view.rs` | 3/0 | `if layout.projects.w > 0.0 { workspace::projects::draw_projects(app, frame); }` | F02 |
| `crates/winc-app/src/view/workspace.rs` | 1/0 | `pub mod projects;` | F02 |
| `crates/winc-app/src/view/workspace/projects.rs` | 146/0 | 新文件：`const PAD: f32 = 8.0`；`draw_projects(app: &mut App, frame: &mut Frame<'_>)` L13 | F02 F04 |
| `crates/winc-app/src/app/input/mouse/regions.rs` | 32/0 | `project_list_at(x, y) -> bool` L7；`project_rows_current() -> bool` L15；`project_at(x, y) -> Option<Hover>` L24 | F02 |
| `crates/winc-app/src/app/input/mouse/target.rs` | 16/1 | `hover_at` 先判 `project_at` L199-205；`target_at` 对 `l.projects` 返回 `Target::Blocked` L280-283；`dragged_project()` 时 `Hover::None` L190；`CursorIcon::Grabbing` L819 | F02 F03 |
| `crates/winc-app/src/app/input/mouse/click.rs` | 36/0 | 左键 `project_list_at` → `Drag::Project` 或 `Request::CloseProject` L29-66 | F02 F03 F06 |
| `crates/winc-app/src/app/input/mouse/drag.rs` | 64/0 | `PROJECT_DRAG_THRESHOLD: f32 = 4.0` L10；`project_drag_gap(key, from, start_y, dragging) -> Option<usize>`；`update_project_drag() -> bool` | F03 |
| `crates/winc-app/src/app/input/mouse.rs` | 29/0 | 左键松开：`Drag::Project` → `Request::Focus` / `Request::MoveProject` L52-77；滚轮缩放后 `update_project_drag()` L126-132 | F03 |
| `crates/winc-app/src/app/scroll/wheel.rs` | 28/0 | `scroll_projects(dy)` L159；`scroll_by_wheel` 对 `layout.projects` 的前置分支 L212-225 | F02 |
| `crates/winc-app/src/keymap/action.rs` | 7/4 | `Action::CloseProject` L41；`t!("cmd-close-project")` L309；`"Close Project"` L532；`Group::File` L739；`ACTIONS` L1105 | F06 |
| `crates/winc-app/src/app/workspace/files.rs` | 37/23 | `Pick::SaveAsClosing(DocumentId)` L23；L754/786/828/855/876/903 按 `SaveAsClosing` 续接关闭 | F07 |
| `crates/winc-app/src/app/editor/format.rs` | 110/23 | `save_with_notes` 完成后 `resume_deferred_close`，失败清除推迟关闭 | F07 F15 |
| `crates/winc-app/src/app/git/worktree.rs` | 40/49 | `open_worktree(i, new_window)` L120；`confirm_remove_worktree` 后台项目走应用内确认 L406 | F05 F07 |
| `crates/winc-app/src/app/git/location_picker.rs` | 1/1 | `self.switch_folder(&place.path)` → `self.open_folder(&place.path)` | F05 |
| `crates/winc-app/src/app/workspace/session.rs` | 34/8 | `new_window` L428 = `self.link.shared.request(Request::NewWindow(folder))`；其余为上游移植（`CloneRepository`、`places`、`State::update` 三参） | F05 |
| `crates/winc-app/src/windows/jump_list.rs` | 2/1 | 上游移植 | — |
| `crates/winc-i18n/locales/{en-US,zh-CN}/workspace.ftl` | 1/0 ×2 | `workspace-projects-start-page`（en L472 / zh L391） | F04 |
| `crates/winc-i18n/locales/{en-US,zh-CN}/commands.ftl` | 1/0 ×2 | `cmd-close-project`（L32） | F06 |
| `crates/winc-app/src/app/snapshot/mod.rs` | 14/0 | `mod projects;` L30（其余为上游移植） | 测试 |
| `crates/winc-app/src/app/snapshot/projects.rs` | 356/0 | 见 A.2 | 测试 |
| `crates/winc-app/src/app/snapshot/windows.rs` | 294/25 | 见 A.2 | 测试 |
| `crates/winc-app/src/app/snapshot/windows/native_input.rs` | 151/0 | 见 A.2 | 测试 F21 |
| `crates/winc-app/src/app/snapshot/workspace/session.rs` | 156/3 | 见 A.2 | 测试 F06 F05 |
| `crates/winc-app/src/app/git/worktree/tests.rs` | 33/0 | 见 A.2 | 测试 F07 |
| `crates/winc-app/src/app/lifecycle/one_off/tests.rs` | 0/0 | 相对 e7d6fefb 无差异（`closing_the_stdin_tab_stops_reading` 两边都有） | — |

`Shell` 与 `ShellState` 的定义（`crates/winc-app/src/winc.rs`）：

```rust
#[derive(Clone, Copy)]
pub(crate) struct ShellState {
    pub frame: Option<winc_config::WindowFrame>,
    pub controls: bool,
    pub modifiers: winit::keyboard::ModifiersState,
    pub option_side: (bool, bool),
    pub mouse: (f32, f32),
    pub cursor_inside: bool,
    pub cursor_icon: winit::window::CursorIcon,
    pub dark: bool,
}

pub(crate) struct Shell {
    pub state: ShellState,
    pub window: Arc<winit::window::Window>,
    pub renderer: Renderer,                                   // winc_render::Renderer
    #[cfg(target_os = "macos")]
    pub traffic_lights: Option<crate::macos::TrafficLights>,
    #[cfg(target_os = "macos")]
    pub display_link: Option<crate::macos::DisplayLink>,
    #[cfg(windows)]
    pub display_link: Option<crate::windows::DisplayLink>,
    #[cfg(windows)]
    pub window_input: Option<crate::windows::WindowInput>,    // F21
    pub occluded: bool,
}
```

关键签名（dev）：

```rust
// crates/winc-app/src/app/lifecycle/window.rs
pub(crate) fn projects_width(&self) -> f32                               // L68
pub(crate) fn has_window(&self) -> bool                                   // L77
pub(in crate::app) fn take_window_state(&mut self) -> crate::winc::ShellState   // L82
pub(in crate::app) fn put_window_state(&mut self, state: crate::winc::ShellState, focused: bool) // L119
pub(crate) fn take_window(&mut self) -> Option<crate::winc::Shell>         // L151
pub(crate) fn put_window(&mut self, shell: crate::winc::Shell)             // L178
pub(crate) fn wake_window(&mut self)                                      // L223
// crates/winc-app/src/winc.rs
fn is_blank(app: &App) -> bool                                            // L780
fn blank_window(&self) -> Option<WindowKey>                               // L793
fn activate(&mut self, key: WindowKey) -> bool                            // L803
fn close_project(&mut self, key: WindowKey)                               // L826
fn move_project(&mut self, key: WindowKey, index: usize)                  // L835
fn settle_projects(&mut self)                                             // L846
fn new_window(&mut self, folder: Option<PathBuf>, token: Option<String>)  // L882
fn project_for(&mut self, folder: Option<PathBuf>) -> Option<WindowKey>   // L900
fn add_project(&mut self, template: Template, mut editor: Editor) -> WindowKey // L922
fn quit_in_progress(&self) -> bool                                        // L512
fn advance_quit(&mut self) -> bool                                        // L525
fn ask_to_quit(&mut self, key: WindowKey)                                 // L587
pub(crate) fn open_projects(&mut self, folders: Vec<PathBuf>)             // L701
pub(crate) fn restore_folderless_project(&mut self)                       // L350
// crates/winc-app/src/app/lifecycle/closing.rs
pub(crate) fn request_close_project(&mut self)                            // L138
fn defer_close(&mut self, request: CloseRequest)                          // L149
pub(in crate::app) fn resume_deferred_close(&mut self)                    // L159
fn finish_close(&mut self, request: CloseRequest)                         // L355
// crates/winc-app/src/lib.rs
pub(crate) fn open_targets(editor: &mut Editor, args: &cli::Args) -> (Vec<String>, Vec<PathBuf>) // L297
```

`activate` 的交接逻辑（`crates/winc-app/src/winc.rs:803-825`）：

```rust
let shell = self.active_key().and_then(|active| self.by_key(active)).and_then(App::take_window);
self.active = Some(key);
self.refresh_shared();
let app = self.by_key(key).expect("项目已经检查过");
app.projects_reveal = true;
match shell { Some(shell) => app.put_window(shell), None => app.wake_window() }
```

### A.2 编码契约的测试

| 文件 | 用例（dev 行号） | 覆盖 |
| --- | --- | --- |
| `app/snapshot/projects.rs` | L17 `the_project_list_only_takes_room_with_more_than_one_project`；L33 `the_list_draws_a_row_for_every_project`；L58 `clicking_a_project_switches_to_it`；L80 `dragging_a_project_moves_it`；L113 `winc_with_projects(count) -> (Winc, WindowKey)`；L141 `project_rows_and_close_buttons_do_not_respond_under_modals`；L180 `clicking_a_project_dismisses_the_picker_without_switching`；L196 `escape_cancels_a_pressed_or_dragged_project`；L216 `releasing_a_project_outside_the_list_discards_the_drop`；L239 `releasing_a_project_after_its_row_changes_discards_the_drop`；L260 `scrolling_during_a_project_drag_updates_the_drop`；L285 `narrowing_the_project_viewport_ignores_old_hit_areas`；L311 `closing_a_project_leaves_the_others_alone`；L328 `closing_the_last_project_leaves_it_on_the_start_page`；L344 `projects_with_the_same_folder_name_show_their_parent` | F01 F02 F03 F04 F06 |
| `app/snapshot/windows.rs` | L50 `closing_and_reopening_the_macos_window_keeps_projects_and_tabs`；L80 `closing_a_wait_window_closes_its_tabs_and_exits`；L96 `closing_a_window_without_a_folder_asks_about_unsaved_files`；L127 `closing_the_shared_window_preserves_projects_and_tabs_for_restart`；L184 `closing_the_shared_window_waits_for_background_project_confirmation`；L208 `first_quit_prompt_blocks_project_changes_until_cancelled`；L235 `quitting_one_window_quits_all_of_them`；L251 `cancelling_in_one_window_calls_the_whole_quit_off`；L286 `opening_a_folder_that_another_window_has_open_switches_to_that_window`；L312 `opening_another_folder_follows_the_new_window_setting`；L340 `launch_opens_each_directory_and_preserves_projects_that_are_not_blank`；L374 `closing_a_project_selects_and_reveals_its_neighbor`；L394 `dropped_on_the_dock_icon_open_in_the_window_that_has_them_or_the_current_one`；L425 `settings_changed_in_one_window_reach_the_others`；L441 `settings_written_back_keep_what_was_edited_in_the_file_meanwhile`；L466 `files_cut_in_one_window_are_moved_when_pasted_in_another`；L475 `files_go_to_the_innermost_window_that_contains_them`；L495 `other_windows_are_remembered_at_quit_and_reopened_at_launch`；L542 `folderless_backups_restore_beside_the_last_folder`；L591 `files_cut_in_one_window_move_into_another_windows_folder`；L620 `a_window_busy_with_another_question_is_asked_again_after_it`；L646 `unsaved_files_already_backed_up_do_not_need_asking_at_quit`；L678 `a_drawn_title_bar_has_window_buttons_and_resize_edges`；L748 `the_title_bar_setting_applies_at_once`；L768 `windows_share_one_background_layer` | F01 F05 F06 F07 F08 F16 |
| `app/snapshot/windows/native_input.rs` | L59 `project_switch_transfers_native_hit_test_updates`（Windows；L17 `native_hit(window, zoom, rect) -> u32`，L35 `verify_controls`） | F21 F07 |
| `app/lifecycle/window/tests.rs` | L16 `shell_handoff_preserves_frame_controls_modifiers_and_clears_preedit`；L67 `shell_handoff_applies_current_appearance_to_the_configured_named_theme` | F01 F16 |
| `app/snapshot/workspace/session.rs` | `close_project_entries_work_with_one_project` L408；`standalone_folder_does_not_offer_close_project`；`extra_folders_on_the_command_line_open_as_separate_projects` | F06 F05 |
| `app/git/worktree/tests.rs` | `removing_a_worktree_from_a_project_without_a_window_still_requires_confirmation` | F07 |
| `app/lifecycle/one_off/tests.rs` | 无 fork 差异 | — |
| `winc/tests.rs` | 测试辅助：`app`、`keys`、`project_names`、`active_for_test`、`set_active`、`settle_for_test`、`apply_request_for_test`、`launched_for_test`、`window_for_test`、`move_project_for_test` L74、`remember_windows_for_test` L79 | — |

孤立文件：`crates/winc-app/src/app/lifecycle/events/tests.rs`（497 行）引用不存在的 `App::renderer` 字段，父模块没有 `mod tests`，不参与编译；e7d6fefb 与 fcd78edf 都没有这个目录（来源 `374aa776` / `c27aeb3e` / `bf24243f`）。迁移时不带走。

### A.3 按 F 编号归组

| F | 实现文件（dev） | 上游对应物是否存在（见 B） |
| --- | --- | --- |
| F01 单窗口与交接 | `winc.rs`（`Shell`/`ShellState`/`activate`/`is_blank`/`blank_window`/`resumed`）、`window.rs`（`has_window`/`take_window`/`put_window`/`take_window_state`/`put_window_state`/`wake_window`/`projects_width`）、`app.rs` 字段、`startup.rs` | 否：上游每个 `App` 自建窗口，`FrameState.renderer` 为 `pub(in crate::app)` |
| F02 列表布局与输入 | `layout.rs`、`layout/tests.rs`、`theme.rs::PROJECTS_WIDTH`、`view.rs`、`view/workspace/projects.rs`、`regions.rs`、`target.rs`、`wheel.rs` | 否 |
| F03 拖拽排序 | `app.rs::Drag::Project`、`drag.rs`、`mouse.rs`、`click.rs`、`Request::MoveProject`、`move_project` | 否 |
| F04 名称与标记 | `Project`、`project_label`、`refresh_shared`、`projects.rs`、`workspace-projects-start-page` | 否 |
| F05 打开目录与 worktree | `lib.rs::open_targets`、`winc.rs::open_projects/restore_windows/open_targets/window_for/project_for`、`worktree.rs::open_worktree`、`location_picker.rs`、`session.rs::new_window` | 部分：`Request::NewWindow`、`window_for`、`open_targets` 存在，语义不同 |
| F06 项目关闭 | `Request::CloseProject`、`close_project`、`settle_projects`、`CloseRequest::CloseProject`、`request_close_project`、`finish_close`、`Action::CloseProject`、`cmd-close-project` | 否 |
| F07 提示归属与退出 | `closing.rs`（`deferred_close` 等）、`advance_quit`（`Quitting::active`）、`ask_to_quit`、`quit_in_progress`、`request_close_window`、`events.rs`、`files.rs::Pick::SaveAsClosing`、`format.rs::save_with_notes`、`worktree.rs::confirm_remove_worktree` | 部分：`Quitting.agreed`、`unsaved_on_quit`、`ask_before_close`/`close_confirmed`/`close_window_confirmed` 为上游新增结构 |
| F08 现场与备份 | `remember_windows`、`restore_windows`、`restore_folderless_project`、`is_blank`、`lib.rs`、`winc-editor/src/backup.rs`（`Backups::new(root, None)` → `backups/empty`，两版相同） | 部分：`remember_windows` 存在（用 `session_key()`） |
| F16 平台窗口 | `window.rs::hide_window`、`Shell` 携带 traffic lights / display link、`request_close_window` 非 macOS 走 `request_quit` | 上游 `request_close_window` → `ask_before_close(CloseWindow)` |
| F21 原生命中句柄 | `Shell::window_input`、`take_window`/`put_window` 的 `touch.window_input`、`target.rs::sync_window_input`（上游既有，`e7d6fefb:…/target.rs:12`、`fcd78edf:…/target.rs:15`） | 否（交接部分） |

---

## B. fcd78edf 在对应位置的结构

### B.1 文件存在性

| dev 文件 | fcd78edf | 说明 |
| --- | --- | --- |
| `crates/winc-app/src/winc.rs` | 有（1347 行） | 多出 `mod theme_watch`（L8，`winc/theme_watch.rs`）；无 `Shell`/`ShellState`/`Project`/`projects` |
| `crates/winc-app/src/winc/tests.rs` | 有 | 内容不同 |
| `crates/winc-app/src/app.rs` | 有 | `App` L764-927；`palette: Arc<Palette>` L797；无 `projects_*`、`deferred_close`、`project_closed` |
| `crates/winc-app/src/app/hover.rs` | 有 | `pub enum Hover` L7（dev 在 `app.rs` L446） |
| `crates/winc-app/src/lib.rs` | 有（554 行） | `open_targets -> Opened` L409；`Opened` L394 |
| `crates/winc-app/src/main.rs` | 无 | 入口 `crates/winc/src/main.rs` |
| `crates/winc-app/src/layout.rs` | 有 | `compute` 无 `projects_width` 参数（L119-128） |
| `crates/winc-app/src/view/workspace/projects.rs` | 无 | — |
| `crates/winc-app/src/app/lifecycle/window.rs` | 有（1147 行） | 无 `take_window`/`put_window`/`has_window`/`wake_window`/`projects_width`/`shared_glyphs`；多 `title_bar_double_click` L45、`finish_hiding` L105、`fonts()` L175、`sync_fullscreen` L254、`toggle_fullscreen` L270、`place_terminal_dock` L648、`overlay_area` L757、`declare_base(&mut Renderer)` L812、`prepare_frame` L824、`draw_scrolled(&mut FrameRenderer)` L848、`focus_window` L1070 |
| `crates/winc-app/src/app/lifecycle/window/tests.rs` | 无 | — |
| `crates/winc-app/src/app/lifecycle/closing.rs` | 有（655 行） | `CloseRequest` 无 `CloseProject`；新增 `ask_before_close` L126、`close_confirmed` L152、`last_window_quits` L163、`close_window_confirmed` L173、`stage_closed_workspace` L451、`quit_abandoned` L655、`restart` L93 |
| `crates/winc-app/src/app/lifecycle/events.rs` | 有 | 新增 `focus_changed` L483、`notice_focus_from_input` L518、`unsaved_on_quit` L998；`resumed` L16-299 |
| `crates/winc-app/src/app/lifecycle/startup.rs` | 有 | `App::new(editor, proxy, bench, config, fonts: FontSystem, themes: Arc<Themes>)` L10；`for_test` L416；`for_test_with` L425 |
| `crates/winc-app/src/app/lifecycle/backup.rs` | 有 | `restore_at_launch` L433、`adopt_restored` L505、`back_up_for_quit` L801、`keep_no_backups` L834、`quit_backups` L841、`leave_backups_on_disk` L862 |
| `crates/winc-app/src/app/lifecycle.rs` | 有 | `FrameState` L32、`TextMetrics` L58、`Opening` L87（无 `glyphs_from`）、`AppLink` L100 |
| `crates/winc-app/src/app/workspace/session.rs` | 有 | `open_folder` L53、`open_folder_in(path, new_window, never_ask)` L136、`open_folder_now` L192、`restore_launch_group` L286、`remember_workspace` L426、`save_session` L459、`remember_session` L479、`reload_state` L625、`state_stored` L645、`new_window` L688（同样 `Request::NewWindow(folder)`）、`open_tree_entry_in_new_window` L695、`open_recent_in_new_window` L712 |
| `crates/winc-app/src/app/workspace/tab_drag.rs`、`tab_windows.rs` | 有（dev 无） | `move_tabs_to_new_window(ids)` L19 → `Request::MoveToNewWindow(key, Handoff)` L43；`adopt_documents` L63 |
| `crates/winc-app/src/app/workspace/project.rs` | 有 | `session_key() -> Option<PathBuf>` L83 |
| `crates/winc-app/src/app/git.rs` | 有 | `drop_dragged_in` L96、`moved_elsewhere` L380、`is_blank()` L740 |
| `crates/winc-app/src/app/lsp.rs` | 有 | `stop_all_lsp` L408 |
| `crates/winc-app/src/app/input/mouse/{click,drag,regions,target}.rs` | 有 | `sync_window_input` L15、`hover_at` L245、`target_at` L398；无项目列表逻辑 |
| `crates/winc-app/src/app/snapshot/projects.rs`、`snapshot/windows/native_input.rs` | 无 | — |
| `crates/winc-app/src/app/snapshot/windows.rs` | 有（801 行） | 用例见 B.4 |
| `crates/winc-app/src/windows/touch.rs` | 有 | `pub struct WindowInput(Arc<Mutex<WindowHitTest>>)` L157；`new(window: &Window) -> Option<Self>` L163 |
| `crates/winc-app/src/macos/dialogs.rs` | 有 | `show_panel(window: &Window, …)` L34（`beginSheetModalForWindow: ns_window` L110）；`alert(window: &Window, …)` L456 |

### B.2 `Winc` 与相关类型（`fcd78edf:crates/winc-app/src/winc.rs`）

```rust
pub enum Request {                                   // L90
    NewWindow(Option<PathBuf>),                      // L92
    NewWindowFile(PathBuf),                          // L94
    MoveToNewWindow(WindowKey, Handoff),             // L96
    RestoreWindow(PathBuf),                          // L98
    Focus(WindowKey),                                // L100
    Moved(PathBuf, PathBuf),                         // L103
    DragOver(Option<WindowKey>, Vec<PathBuf>, bool), // L106
    DropOn(WindowKey, Vec<PathBuf>, bool),           // L109
}
pub struct Handoff(Rc<RefCell<Vec<winc_editor::Document>>>);   // L116
pub struct Shared {                                  // L204
    pub(crate) lsp_asked, pub(crate) lsp: Rc<RefCell<crate::app::lsp::Hub>>,   // L208
    roots: RefCell<Vec<(WindowKey, PathBuf)>>,       // L209
    documents: RefCell<Vec<(WindowKey, PathBuf)>>,   // L212
    count: Cell<usize>,                              // L214
    requests: RefCell<Vec<Request>>,                 // L215
    pub cut_files, pub remote_copy, pub clipboard_writes, pub remote_project,   // 共享剪贴板/远端
    pub ask_on_quit: Arc<AtomicBool>,                // L238
    pub update, pub update_state, pub wallpaper,
    windows: RefCell<Vec<(WindowKey, Weak<Window>)>>, // L245
    failed: Cell<bool>, #[cfg(test)] pub cursor_window,
}
pub struct Template { pub config_path, pub state_path, pub backup_root: Option<PathBuf>, pub(crate) themes: Arc<Themes> } // L365
struct Slot { key: WindowKey, app: App, config_rev: u64, active_at: u64 }        // L377
struct Quitting { asking: Option<Asking>, rest: Vec<WindowKey>, agreed: Vec<(WindowKey, Vec<(DocumentId, u64)>)> } // L388
struct Asking { key: WindowKey, deferred: bool }    // L400
pub struct Winc {                                   // L408
    proxy, windows: Vec<Slot>, active: Option<WindowKey>, activations: u64, next_key: u32,
    shared: Rc<Shared>, template: Option<Template>, theme_watcher, theme_problems,
    quitting: Option<Quitting>, launches: Option<(Listener, AppLock)>, dragged_over: Option<WindowKey>,
}
```

| 方法 | fcd78edf 行号 | 签名 / 要点 |
| --- | --- | --- |
| `Shared::window_with` | L279 | `(&self, folder: &Path, except: Option<WindowKey>) -> Option<WindowKey>` |
| `Shared::open_roots` / `window_containing` / `window_at_cursor` / `opened_elsewhere` / `others` / `request` | L295 / L305 / L322 / L343 / L351 / L356 | `window_at_cursor(except)` 读 `windows: Vec<(WindowKey, Weak<Window>)>` |
| `Winc::new` | L444 | `(proxy: Option<EventLoopProxy<Envelope>>, template: Option<Template>) -> Winc` |
| `Winc::restore_windows` | L487 | 第一个 slot 无目录时 `open_folder_now`；其余目录 `Request::RestoreWindow(folder)`；最后 `Request::Focus(first)`；过滤 `is_dir || is_project(f)` |
| `Winc::add` | L529 | 设置 `app.ask_on_quit = Arc::clone(&self.shared.ask_on_quit)` L532 |
| `Winc::key_of` | L552 | `slot.app.window_id() == Some(id)` |
| `Winc::activate` | L570 | `shared.lsp.borrow_mut().focus(Some(key))`；`active = Some(key)`；`activations += 1`；`slot.active_at = activations`；**不交接窗口** |
| `Winc::settle` | L591 | `deliver_lsp` → `sync_config` → `drop_closed` → `finish_waiting` → `advance_quit` → `refresh_shared` → 处理 `Moved`/`DragOver`/`DropOn` |
| `Winc::drop_closed` | L688 | 全部 `window.hidden` 时保留；否则 `retain(!hidden)` |
| `Winc::advance_quit` | L700 | `Quitting.agreed` 记录各窗口同意时的 `unsaved_on_quit()`；同意后又有修改的窗口撤回同意重新询问；全部同意后 `stop_all_lsp()` 并等 `shared.lsp` 退出 |
| `Winc::ask_to_quit` | L582 之外（L782） | `(&mut self, key: WindowKey)`；不 `activate` |
| `Winc::cancel_quit` | L793 | `relaunch::cancel()`；非 macOS `updates::cancel_restart()` |
| `Winc::refresh_shared` | L808 | 刷新 `count`、`windows`（`slot.app.system_window()` 的 `Weak`）、`roots`、`documents` |
| `Winc::after_event` | L862 | L874 `Request::NewWindow`、L877 `NewWindowFile`、L884 `MoveToNewWindow`、L891 `RestoreWindow`、L894 `Focus` |
| `Winc::opened` / `open_targets` / `open_remote` / `window_for` / `local_window` / `blank_window` / `new_window` | L943 / L959 / L995 / L1026 / L1069 / L1080 / L1094 | `blank_window` 用 `slot.app.is_blank()`（`app/git.rs:740`）；`new_window` L1193 调 `app.resumed(event_loop)`，L1186 `activate` |
| `Winc::remember_windows` | L1202 | `others` = 非当前窗口的 `slot.app.session_key()`；`State::update(&path, &State::default(), |state| state.others = others)` |
| `ApplicationHandler::resumed` / `user_event` / `window_event` / `about_to_wait` / `exiting` | L1228 / L1235 / L1293 / L1326 / L1333 | `resumed` 对所有 slot 调 `app.resumed` L1230；`about_to_wait` 写 `ask_on_quit` L1329；`user_event` 分支 `Lsp`、`ThemesLoaded`、`RemoteShells`、`SystemThemeChanged` |

### B.3 `App` 如何持有窗口与渲染器（fcd78edf）

- `fcd78edf:crates/winc-app/src/app.rs:811` `pub window: lifecycle::window::WindowState`；`:921` `pub(crate) frame: lifecycle::FrameState`；`:923` `link: AppLink`；`:927` `opening: Opening`。
- `fcd78edf:crates/winc-app/src/app/lifecycle.rs:32` `pub(crate) struct FrameState { renderer: Option<FrameRenderer> /* pub(in crate::app) L34 */, fonts: FontSystem /* L36 */, next_frame, display_link (macOS/Windows), frame_interval, bench, frame_log, presented, dirty }`。`FrameRenderer` 包装 `cpui_render::Renderer`（`Renderer::with_font_system(window.clone(), self.palette.frame_bg, fonts)`，测试用 `FrameRenderer::unpooled`）。
- `fcd78edf:crates/winc-app/src/app/lifecycle.rs:100` `AppLink { proxy: Option<WindowProxy>, traffic_lights (macOS, private), key: Option<WindowKey>, shared: Rc<crate::winc::Shared> }`。
- `fcd78edf:crates/winc-app/src/app.rs:1063` `pub(crate) fn system_window(&self) -> Option<&Arc<winit::window::Window>>`。
- `fcd78edf:crates/winc-app/src/app/lifecycle/window.rs:1078` `WindowState` 比 dev 多 `minimized`、macOS `hide_after_fullscreen`/`published`、linux `primary`、windows `cloaked`/`corners_supported`、`fullscreen`、`corner_radii: [f32; 4]`；`handle`、`focused` 仍为 `pub(in crate::app)`。
- 没有 `take_window`/`put_window` 等价物。`Winc` 在 `crate::winc`，访问 `frame.renderer` 需要 `pub(in crate::app)` 放宽为 `pub(crate)`，或把交接实现留在 `crate::app` 内（dev 的做法：`Shell` 类型定义在 `crate::winc`，`take_window`/`put_window` 是 `App` 的方法）。
- 上游 `resumed`（`fcd78edf:…/events.rs:16-299`）开头 `if self.window.handle.is_some() { return; }`；创建窗口后依次：`touch.window_input = WindowInput::new(&window)`（Windows）、`corners_supported = request_round_corners`、`window.cloaked = show_cloaked(...)`、`Renderer::with_font_system(...)`、`TrafficLights::new(...)`、`sync_zoom`、`sync_window_corners`、`watch_folder`、`load_run_configs_for_window`、`restore_terminal_for_window`、`restore_sidebar_for_window`、`relayout`、`self.redraw()`、`sync_window_input()`、`set_visible(true)`、`enter_fullscreen`（按 `opening.fullscreen`）、display_link、`request_redraw()`。`put_window` 在 fcd78edf 上要补 `sync_window_corners`、`sync_fullscreen`、`minimized`/`cloaked` 处理。

### B.4 关闭与退出（`fcd78edf:crates/winc-app/src/app/lifecycle/closing.rs`）

```rust
pub(crate) fn request_quit(&mut self)                                   // L82
pub(crate) fn restart(&mut self)                                        // L93
pub(crate) fn ask_quit(&mut self)                                       // L108
pub(in crate::app) fn request_close_window(&mut self)                  // L117 → ask_before_close(CloseWindow) 或 close_window_confirmed
fn ask_before_close(&mut self, request: CloseRequest) -> bool          // L126（config.confirm_close；!shared.others() && last_window_quits() 决定文案）
pub(in crate::app) fn close_confirmed(&mut self, ok: bool)             // L152（Quit ok→request_quit，否则 quit_abandoned）
fn last_window_quits(&self) -> bool                                    // L163
fn close_window_confirmed(&mut self)                                   // L173（shared.others()→CloseWindow；last_window_quits→request_quit）
pub(crate) fn closing_pending(&self) -> bool                           // L189
fn request_close(&mut self, request: CloseRequest)                     // L220（back_up_for_quit：Quit | CloseWindow | Switch）
fn finish_close(&mut self, request: CloseRequest)                      // L402（Switch 前 stage_closed_workspace；CloseWindow→close_window_now）
fn close_window_now(&mut self)                                         // L433（…、stage_closed_workspace、leave_lsp、hide_window）
fn stage_closed_workspace(&mut self)                                   // L451
pub(in crate::app) fn quit_abandoned(&mut self)                        // L655
```

`fcd78edf:…/events.rs`：`prepare_exit` L968、`asks_before_quit` L988、`unsaved_on_quit(&self) -> Vec<(DocumentId, u64)>` L998、`focus_changed(focused: bool)` L483、`notice_focus_from_input` L518。

### B.5 启动与打开目录（`fcd78edf:crates/winc-app/src/lib.rs`、`session.rs`）

- `run()` L73：`last_project = state.last.clone().filter(|last| restore && is_project(last))` L206；session L208-210；`others = state.others.clone()`（无目标且非 one_off）L220-224；`Themes::load(dir)`、`color_scheme::watch`、`macos::on_open_files`；`Template { …, themes }`；`winc.watch_themes(themes_dir)`；`cpui_render::FontSystem::new(&app::font_set(&config))` L300；`App::new(editor, proxy, bench, config, fonts, themes)` L306；`restore_launch_group`、`restore_text_places`、`load_at_launch(opened.jumps)`、`announce_new_file`；`winc.restore_windows(&others)` L369；`winc.fails_on_exit()`。
- `Opened { problems: Vec<String>, jumps: Vec<(DocumentId, goto::TargetPos)>, project: Option<PathBuf> }` L394；`open_targets(editor, args) -> Opened` L409（`is_project` 且非 one_off → `project`；目录 → `editor.open_folder`；`editor.open_tab_or_new`；`opens_as_large` → `jumps`）。
- `session.rs::open_folder(path)` L53：`folder_target(path)` → `(root, project)`；`other = editor.root().is_some_and(|open| open != root)`；`focus_window_with`；否则 `open_folder_in_new_window` / `ask_open_folder`（含「添加到此项目」）；`open_folder_in(path, new_window, never_ask)` L136；`new_window(folder)` L688 = `Request::NewWindow(folder)`；`open_tree_entry_in_new_window` L695（目录 → `NewWindow`，文件 → `NewWindowFile`）。

### B.6 上游 `snapshot/windows.rs` 用例（fcd78edf，801 行）

`two_windows` L11；`closing_one_of_two_windows_drops_it_and_the_last_one_stays_hidden` L27；`the_last_window_quits_when_set_to` L50；`closing_a_window_without_a_folder_asks_about_unsaved_files` L67；`quitting_one_window_quits_all_of_them` L91；`cancelling_in_one_window_calls_the_whole_quit_off` L102；`a_window_edited_after_agreeing_to_quit_is_asked_again` L138；`opening_a_folder_that_another_window_has_open_switches_to_that_window` L168；`opening_another_folder_follows_the_new_window_setting` L194；`dropped_on_the_dock_icon_open_in_the_window_that_has_them_or_the_current_one` L222；`local_files_skip_windows_on_a_remote_host` L256；`settings_changed_in_one_window_reach_the_others` L286；`settings_written_back_keep_what_was_edited_in_the_file_meanwhile` L311；`settings_imported_in_one_window_reach_the_others` L336；`a_window_opened_through_a_link_is_found_by_the_real_path` L357；`files_go_to_the_innermost_window_that_contains_them` L378；`other_windows_are_remembered_at_quit_and_reopened_at_launch` L398；`each_folder_reopens_at_the_window_frame_it_was_closed_with` L444；`files_cut_in_one_window_move_into_another_windows_folder` L485；`a_window_busy_with_another_question_is_asked_again_after_it` L514；`unsaved_files_already_backed_up_do_not_need_asking_at_quit` L540；`the_title_bar_setting_applies_at_once` L572；`tree_items_dragged_onto_another_window_land_where_it_marks` L633；`tree_items_dragged_to_another_window_are_copied_with_alt_and_kept_when_cancelled` L659；`tree_items_dragged_onto_another_window_s_editor_are_not_dropped` L700；`tabs_moved_to_a_new_window_keep_unsaved_changes_and_undo` L725；`an_unread_tab_moved_to_a_new_window_is_read_there` L781。

与 dev 同名的 13 个用例（`quitting_one_window…`、`cancelling_in_one_window…`、`opening_a_folder_that_another…`、`opening_another_folder…`、`dropped_on_the_dock_icon…`、`settings_changed…`、`settings_written_back…`、`files_go_to_the_innermost…`、`other_windows_are_remembered…`、`files_cut_in_one_window…`、`a_window_busy_with_another_question…`、`unsaved_files_already_backed_up…`、`the_title_bar_setting_applies_at_once`）在 dev 中改为单窗口语义；上游新增的 `a_window_edited_after_agreeing_to_quit_is_asked_again`（`Quitting.agreed`）、`local_files_skip_windows_on_a_remote_host`、`settings_imported_in_one_window_reach_the_others`、`a_window_opened_through_a_link_is_found_by_the_real_path`、`each_folder_reopens_at_the_window_frame_it_was_closed_with`、`tree_items_dragged_*`、`tabs_moved_to_a_new_window_*`、`closing_one_of_two_windows_drops_it_and_the_last_one_stays_hidden`、`the_last_window_quits_when_set_to` 在 fork 语义下要改写或删除。

---

## C. `merge/upstream-main`（da601852）与 `stash@{0}`

| 项 | 结果 |
| --- | --- |
| `da601852` | "merge: bring upstream/main v0.1.970 into the fork"，54 个冲突文件按上游解决；已通过 `2ba302fb` 并入 dev（2026-11-16）。dev 与 da601852 的 `crates/winc-app` 差异 549 文件 +15679 / −71572（dev 的 winc-app 远小于该树）。 |
| `stash@{0}` | `770e0ca17979152c11a43013ab647cfa27829703`（2026-11-27 13:23，"On merge/upstream-main: merge/upstream-main 回填（F09–F15）"），父 `da601852`，index `23b94883`，untracked `2722be68`。`git diff stash@{0}^ stash@{0} --stat`：58 文件 +1094 / −1093。 |
| stash 内容 | F09–F15 回填：`app/editor/format.rs`(60)、`git/commit/actions.rs`(283)、`git/commit/menu.rs`(145)、`git/commit/staging.rs`(130)、`context_menu/present.rs`(90)、`snapshot/directory_staging.rs`(88)、`winc-editor/src/git.rs`(64)、`git.ftl`(+7 ×2)、`.trellis/tasks/11-27-*`、`fork-features.md`(+9)；`UserEvent` 新增 `GitCommitAll(bool)`、`GitUndoCommit(PathBuf, String)`；`startup.rs` `git_staging_area != Some(false)`。**同时删除 fork 窗口层**：`snapshot/projects.rs` −356、`view/workspace/projects.rs` −146、`layout.rs` −53、`input/actions.rs` −48、`regions.rs` −32、`wheel.rs` −28、`layout/tests.rs` 19±、`theme.rs` −2、`view.rs` −3、`app.rs` 删 `projects_*`/`deferred_close`/`project_closed`、`startup.rs` 删初始化。方向 = "v0.1.970 整仓树 + F09–F15 − F01–F03"。 |
| 是否提交 | 否。`git branch -a --contains 770e0ca1` 为空；`git log --all -S'GitCommitAll'` 只命中 stash 的 index 提交 `23b94883`。 |
| 是否已在 dev | 部分：dev 有 `UserEvent::GitUndoCommit(PathBuf, String)`（`crates/winc-app/src/app.rs:266`），无 `GitCommitAll`；`git diff --stat stash@{0} dev -- app/git winc-editor/src/git.rs git.ftl` = 60 文件 +2370 / −7385；`stash@{0}` 的 `staging.rs`/`menu.rs`/`directory_staging.rs` 对 dev 为 +153 / −1065。dev 的 F09–F15 来自 11-27 / 11-30 任务在 e7d6fefb 线上的独立实现，不是这个 stash。 |
| 可复用性 | 窗口层：不可（删除窗口层）。Git 层：只能作为 F09–F15 意图参考；它写在 v0.1.970 的 git 代码上，与 fcd78edf 的 git 代码结构不同。 |

---

## D. 数据层可行性

### D.1 `State`（`crates/winc-config/src/state.rs`，`git diff --stat dev fcd78edf -- crates/winc-config` 为空）

| 键 | 字段 | 读 | 写 | 用途 |
| --- | --- | --- | --- | --- |
| `last` | `last: Option<PathBuf>` L70 | L653 `.get("last")` | L825 `fields.push(("last", path(last)))` | 下次启动打开的目录 |
| `otherWindows` | `others: Vec<PathBuf>` L75 | L720 `for path in paths(root.get("otherWindows"))` | L829 | 其他窗口的目录 |
| `places` | `places: Vec<(PathBuf, FilePlace)>` L66 | — | — | 全局文件位置 |
| `sessions` | `sessions: Vec<Session>` L68，`MAX_SESSIONS = 10` L21 | `last_session()` L752、`session_for(folder)` L757 | `set_session` L764 | 每目录现场（`Session` L201：`tabs`、`active`、`terminal`、`run`、`panes`、`window` 等） |
| `window` | `window: Option<WindowFrame>` L129 | — | — | 无目录时的窗口位置 |
| 写入 | `State::update(path, current, change) -> (State, io::Result<()>)` L980 | — | `.lock` 文件锁；损坏文件改名 `.damaged` | — |

### D.2 fork 对 `State` 的读写点

| 位置 | 操作 |
| --- | --- |
| `crates/winc-app/src/lib.rs:188-193` | `others = if args.targets.is_empty() && !args.one_off() { state.others.clone() } else { Vec::new() }` |
| `crates/winc-app/src/lib.rs:176-187` | `session = (targets.is_empty() && !one_off).then(state.last_session()).flatten().filter(open_session_folder)`；`restore_at_launch(&mut editor, session, backup_root)` |
| `crates/winc-app/src/winc.rs:961-979` `remember_windows` | `others` = 非当前项目的 `editor.root()`；`State::update(&path, &State::default(), |state| state.others = others)` |
| `crates/winc-app/src/winc.rs:1070-1080` `exiting` | 先 `sort_by_key(|slot| Some(slot.key) == active)`，各项目 `app.exiting` 写自己的 `Session`，当前项目最后写 → `State::last` 指向退出发起项目 |
| `crates/winc-app/src/winc.rs:350-379` `restore_folderless_project` | `Backups::new(root, None)`（`crates/winc-editor/src/backup.rs:116-117`，`folder` 为 `None` 时键为 `"empty"` → `backups/empty`）；`restore_at_launch(&mut editor, None, Some(root))` 后 `add_project` |
| `crates/winc-app/src/app/workspace/session.rs:395` `update_state` | 每个项目用 `State::update` 写自己的 `Session`（`set_session`） |

### D.3 结论

- 上游 `State` 保留 `last`、`otherWindows`、`sessions`（每目录一个 `Session`，含 `window: Option<WindowFrame>`）、`places`；fork 的多项目恢复天然对应「一个 `otherWindows` 条目 = 一个后台项目」，`last` = 退出发起项目。fcd78edf 的 `remember_windows` 用 `session_key()`（`app/workspace/project.rs:83`）代替 `editor.root()`，fork 的 `others` 改用 `session_key()` 即可一致。
- 上游 `each_folder_reopens_at_the_window_frame_it_was_closed_with`（`Session.window`）在单窗口下只对当前项目有意义；其余项目的 `Session.window` 保留但不参与摆放。
- `places`、`backups/empty`、`Backups::lock` 两边一致，无需改动。

---

## E. 集成顺序风险（前 10）

| # | 风险点 | 两侧现状 | 处理方向 |
| --- | --- | --- | --- |
| 1 | `FrameState.renderer` 可见性 | fcd78edf `renderer`、`fonts` 为 `pub(in crate::app)`；`Shell` 定义在 `crate::winc` | 把 `Shell`/`take_window`/`put_window` 留在 `crate::app`（如 `lifecycle/window.rs`）并以 `pub(crate)` 暴露，或放宽 `FrameState` 字段可见性 |
| 2 | 渲染器类型变化 | dev `Shell.renderer: winc_render::Renderer`；fcd78edf `FrameRenderer`（包装 `cpui_render::Renderer`，`with_font_system`，测试 `unpooled`），`FontSystem` 在 `FrameState.fonts` 每窗口一份（lib.rs L300 创建一次） | `Shell.renderer: FrameRenderer`；`put_window` 后按上游 `resumed` 的步骤补 `sync_window_corners`、`sync_fullscreen`、`minimized`/`cloaked`/`corner_radii`；每个项目 `App::new` 需要 `fonts: FontSystem`（从当前项目 `frame.fonts.clone()`）与 `themes: Arc<Themes>`（`Template.themes`） |
| 3 | Windows `WindowInput` 交接 | 上游 `resumed` 创建 `touch.window_input = WindowInput::new(&window)`（`windows/touch.rs:157-163`）；子类回调与 `WindowInput` 共享 `Arc<Mutex<WindowHitTest>>`；上游每次 `resumed` 都 `sync_window_input()` | `Shell.window_input` 随窗口交接（F21）；切走项目 `touch.window_input.take()`，切回项目 `put_window` 后 `sync_window_input()`；保留 `native_input.rs` 回归 |
| 4 | 一个 HWND 下 N 个项目的退出协商 | 上游 `advance_quit` 依赖 `Quitting.agreed` + `App::unsaved_on_quit()`（同意后再编辑重新询问）、`shared.lsp.running()`；fork `advance_quit` 用 `Quitting.active` 结束后切回、`ask_to_quit` 先 `activate(key)` 让确认框显示在窗口里 | 合并：保留 `agreed` 机制，`ask_to_quit` 加 `activate`，结束时 `activate(quitting.active)`；`ask_on_quit` 计算加 `quit_in_progress()` |
| 5 | `Winc::activate` 语义扩展 | 上游 `activate` 只改 `active`/`active_at`/`lsp.focus`；dev 改为 `take_window`/`put_window` + `projects_reveal` + `refresh_shared`，返回 `bool` | 在上游 `activate` 上叠加交接，保留 `lsp.focus(Some(key))` 与 `active_at` |
| 6 | `recipient()` 与后台事件归属 | 上游 `recipient(Recipient::Window(key))` 按 `WindowKey` 路由；`settle` 新增 `deliver_lsp`（按 key 分发 LSP 事件）、`drag_over`、`DropOn` | 保留按 key 路由；`window_at_cursor`/`opened_elsewhere`/`Shared.windows`（`Weak<Window>`）在单窗口下恒指向当前项目，`MoveToNewWindow`/`DragOver`/`DropOn` 需决定：改写为「新项目」或禁用 |
| 7 | 关闭请求结构差异 | 上游 `request_close_window` → `ask_before_close(CloseWindow)` → `close_confirmed` → `close_window_confirmed`（`shared.others()` / `last_window_quits`）；新增 `stage_closed_workspace`、`leave_lsp`；fork 非 macOS 直接 `request_quit` | 在上游结构上加 `CloseProject` 分支（`finish_close` 里 `project_closed = true`、`close_folder_now`），`request_close_window` 非 macOS 改走 `request_quit`；`deferred_close`/`resume_deferred_close` 对接 `ask_before_close`/`close_confirmed` |
| 8 | `open_targets` 与启动路由 | 上游 `open_targets -> Opened { problems, jumps, project }`，`restore_launch_group`、`load_at_launch(jumps)`、`announce_new_file`、`open_remote`；fork `open_targets -> (problems, projects)`，`open_projects`/`restore_folderless_project` | `Opened` 增加 `projects: Vec<PathBuf>`（或保留 fork 的二元返回并补 `jumps`）；`lib.rs` 的启动顺序按 fcd78edf L206-369 重排后插入 `restore_folderless_project`、`open_projects` |
| 9 | `Layout::compute` 与 `relayout` | 上游 `compute` 参数已变（无 `projects_width`，L119-128），`relayout` L322-428 重写（`place_terminal_dock`、`place_editor_parts`、`overlay_area`） | 以 fcd78edf 的 `compute` 为底，加回 `projects_width` 参数与 `Layout.projects`；`projects_width()` 改读 `shared.projects().len()`（`Shared` 需加回 `projects: RefCell<Vec<Project>>`） |
| 10 | macOS 原生 sheet / 面板归属 | `macos/dialogs.rs::show_panel(window, …)`、`alert(window, …)` 以 `&Window` 为 sheet 宿主；后台项目没有 `window.handle` | 后台项目发起 `Pick::SaveAsClosing`/`alert` 时先 `activate`（或借用当前项目的 `system_window()`）；`hide_window`/`show_window`（fcd78edf `window.rs:283`）在单窗口下只影响当前项目 |

补充风险：`Shared` 在 fcd78edf 新增 `lsp`、`remote_project`、`clipboard_writes`、`wallpaper`、`cut_files`、`remote_copy`，fork 的 `Shared` 需整体采用上游版本再加回 `projects`；`Theme`/`palette` 在 fcd78edf 是 `Arc<Palette>` + `Themes`（`put_window_state` 的 `set_theme` 要改走 `theme_palette(dark)`）；`Winc::new` 多了 `theme_watcher`；`launched` 签名带 `event_loop`。

---

## 结论

1. **补丁规模**：窗口层相对 e7d6fefb 共 34 文件 +2486 / −404；扣除上游移植与 F15 后约 **+2100 / −330**，其中测试约 +1030（`snapshot/projects.rs` 356、`snapshot/windows.rs` +294、`native_input.rs` 151、`snapshot/workspace/session.rs` +156、`window/tests.rs` 108、`worktree/tests.rs` 33、`winc/tests.rs` 32、`layout/tests.rs` 10），非测试约 +1070 / −330（`winc.rs` ≈ +330 / −180，`window.rs` +168 / −12，`closing.rs` +86 / −20，`mouse/{click,drag,regions}.rs` +132，`mouse.rs` +29，`projects.rs` 146，`layout.rs` +47，`lib.rs` +19 / −7，`app.rs` +48 / −9，`action.rs` 7/4，`theme.rs` 7，i18n 4 行）。
2. **merge/upstream-main + stash 可复用性**：不可复用。`da601852` 已在 dev 内；`stash@{0}` 从未提交（无分支包含 `770e0ca1`），内容是「v0.1.970 树 + F09–F15 − 窗口层」，与目标方向相反；dev 的 F09–F15 是独立实现（无 `GitCommitAll`）。
3. **分支与提交策略**：
   - `git diff --stat dev fcd78edf -- crates ':!crates/winc-app' ':!crates/winc-i18n'` = 109 文件 +1794 / −15216，**并非已等于 fcd78edf**：`winc-render` 在 dev 保留（fcd78edf 已删除，改用 crates.io `cpui-render = "0.1.2"` / `cpui-icons = "0.1"`）；`winc-preview`、`winc-typeset` 停在 `d970d730^`（E07）；`winc-editor` 25 文件（上游删除的 `editing/search/matcher.rs`、`project_search/{matches,scan}.rs`，fork 的 `git/proxy.rs`，其余为测试整理）。根目录（不含 crates/.trellis/.agents/docs）89 文件 +3695 / −3334；`winc-i18n` 25 文件 +2257 / −216；`winc-app` 790 文件 +129854 / −49179。
   - 建议：从 `fcd78edf` 新建 `feat/upstream-base`（不 checkout dev 之外的工作树状态、不对 dev rebase，F19），整体采用上游 workspace（含 `cpui-render`，放弃 `winc-render`，E07 随之关闭），再按 F09–F15 → F17 → 窗口层（F01 → F21 → F06/F07 → F08 → F02/F03/F04 → F05 → 测试）的顺序逐功能提交，最后 `--no-ff` 并回 dev。
   - 若坚持保留 `winc-render`，则 winc-app 必须同时改回 `winc_render::Renderer`，与 fcd78edf 的 `FrameRenderer`/`cpui_render` 调用点（`declare_base`、`prepare_frame`、`draw_scrolled`、`resumed`）全部重写，代价高于采用 `cpui-render`。
4. **可原样复制 vs 必须重写**：
   - 可原样或近原样：`view/workspace/projects.rs`（146 行，依赖 `App.projects_*`、`Layout.projects`、`PROJECTS_WIDTH`、`workspace-projects-start-page`）、`input/mouse/drag.rs` 的 `project_drag_gap`/`update_project_drag`、`regions.rs` 三个函数、`snapshot/projects.rs`（356 行，需适配 `Winc` 测试辅助与 `App::new` 签名）、`snapshot/windows/native_input.rs`（151 行）、`winc/tests.rs` 的 32 行辅助、`layout.rs` 常量与 `projects_max_scroll`、i18n 4 行、`keymap/action.rs` 的 `CloseProject`。
   - 必须重写：`winc.rs`（`Request` 新变体、`Quitting.agreed`、`theme_watch`、`launched(event_loop, …)`、`deliver_lsp`/`drag_over`、`open_remote`）、`window.rs` 的 `take_window`/`put_window`（`FrameRenderer`、新 `WindowState` 字段、`sync_window_corners`/`sync_fullscreen`）、`closing.rs`（`ask_before_close`/`close_confirmed`/`close_window_confirmed`/`stage_closed_workspace`）、`lib.rs`（`Opened`、`restore_launch_group`、`last_project`、`Themes`）、`layout.rs::compute` 调用点、`snapshot/windows.rs`（上游辅助 `two_windows`/`two_folders`/`drag_out_right` 与 22 个多窗口用例要按单窗口语义改写）、`Shared`（采用上游再加 `projects`）。
