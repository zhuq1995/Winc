# 功能保留表：v0.1.733 → v0.1.970

目标 `b16b8282`（v0.1.970），合并前 `f8d350b`，合并基点 `e7d6fefb`。分支 `merge/upstream-main`。

## 路线调整

整仓合并取消，改为「先移植、后迁移」：本任务只在 `feat/upstream-01970-port` 上移植窗口层无关的上游提交，`dev` 的 F01–F21 实现保持不变。下表描述整仓合并如果实施会得到的结论，供迁移任务使用；本轮的移植结果记在 `merge-report.md` 第 9 节。`merge/upstream-main` 保留作参考，不合回 `dev`。

## 总表

| ID | 行为、入口及默认值 | 合并前实现与测试 | 目标上游的处理 | 合并后实现与检查结果 | 状态 |
| --- | --- | --- | --- | --- | --- |
| F01 | 单窗口承载多个独立项目，项目间成对交接窗口与渲染器 | `crates/winc-app/src/winc.rs` 的 `Project`、`Shell`、`Shared::projects`、`Winc::activate`；`app/lifecycle/window.rs` 的 `has_window`/`take_window`/`put_window` | 保持一窗口一 `App`（`Slot`/`WindowKey`）；`has_window`/`take_window`/`put_window` 不存在 | 待填 | 待迁移 |
| F02 | 项目数 > 1 时左侧列表 `PROJECTS_WIDTH = 190.0`，含滚动与命中隔离 | `layout.rs` 的 `Layout::projects`、`view/workspace/projects.rs`、`input/mouse/regions.rs` 的 `project_list_at`/`project_at` | `view/workspace/projects.rs` 删除，无项目列表 | 待填 | 待迁移 |
| F03 | 项目条目拖拽排序、当前项目与终端保留、Escape 取消 | `app.rs::Drag::Project`、`input/mouse/drag.rs` 阈值 4.0、`Request::MoveProject`、`move_project` | 无对应实现 | 待填 | 待迁移 |
| F04 | 文件夹名称、同名目录 `parent/name`、开始页、忙碌圆点、悬停关闭 | `winc.rs::project_label`、`refresh_shared`、`view/workspace/projects.rs`、双语 `workspace-projects-start-page` | 无对应实现；窗口标题仍按目录名 | 待填 | 待迁移 |
| F05 | 多目录参数、worktree、外部打开路由到已有项目/窗口，文件交给最内层项目 | `lib.rs::open_targets`、`winc.rs` 的 `open_projects`/`window_for`/`project_for`/`activate`、`git/location_picker.rs`、`git/worktree.rs::open_worktree` | 新增「窗口附加文件夹」（d5f346ab）、`Winc::window_with`/`window_containing`/`window_for`/`local_window` | 待填 | 待验证 |
| F06 | ✕、项目名称菜单与命令面板关闭项目；关闭当前项后选下一项，末项停在开始页 | `CloseProject` 请求、`request_close_project`、`finish_close`、`Action::CloseProject` | 项目即窗口，关闭窗口；无 `CloseProject` 动作 | 待填 | 待迁移 |
| F07 | 提示归所属项目、保存期间推迟关闭、退出优先、退出中禁止新建；Windows/Linux 关闭窗口走全部项目确认 | `closing.rs` 的 `deferred_close`/`defer_close`/`resume_deferred_close`/`closing_pending`、`Winc::ask_to_quit`、`advance_quit` | 上游新增「关闭窗口/退出前确认」（8057baf5）、`Quitting { asking, rest, agreed }`，按窗口询问 | 待填 | 待迁移 |
| F08 | 目录、标签与备份按项目保存；开始页空项目复用；one-off 独立实例 | `remember_windows`/`restore_windows`/`restore_folderless_project`/`is_blank`、`app/workspace/session.rs`、`editor/backup.rs` | 每窗口尺寸与位置恢复（a7abd02d）、`Winc::remember`/`restore`，无 `otherWindows` 的按项目现场 | 待填 | 待迁移 |
| F09 | 暂存与提交共用真实 Git 索引；空索引时确认暂存全部非忽略更改 | `commit/actions.rs` 的 `git_commit_request`/`confirmed_commit`、`git/commit.rs::commit_status`、`stage_all_if_empty` | 重做提交视图（87ede46b 已在 main，9cd53256 提交已暂存改名），提交仍取索引 | 待填 | 待验证 |
| F10 | `git.stagingArea` 缺省开启，显式 `false` 关闭；两组视图；行尾 ＋／−；组/目录暂存 | 四处 `!= Some(false)`：`lib.rs`、`winc.rs::add_project`、`commit/staging.rs::apply_staging_view`、`settings.rs`；`view/git/commit.rs::file_action_targets` | 默认仍为 `Some(true)` 才开启：`lifecycle/startup.rs:17`、`commit/staging.rs:224`、`settings/switches.rs:53`；新增 `settings/adopt.rs` 迁移 | 待填 | 待验证 |
| F11 | 块/行暂存与取消、`DiffTarget::Include`/`IncludeLine`、符号链接与目录替换边界 | `winc-core/diff/staging.rs` 的 `stage`/`unstage`/`staged_picks`、`app/diff.rs::toggle_diff_part`、`git/parse.rs` 的 `120000`、`Git::check_partial_path` | `winc-core/diff/staging.rs`、`git/parse.rs` 自动合并；上游拆出 staged/unstaged 两份差异 | 待填 | 待验证 |
| F12 | `StageJob` 队列、提交等待写入、失败清队列；`CommitState::staging()` 不是互斥标志 | `commit/staging.rs` 的 `push_staging`/`pump_staging`/`staging_finished`、`commit.rs::commit_queued` | 上游暂存写入路径改动，队列语义需重新接 | 待填 | 待验证 |
| F13 | 分支菜单「复制分支名」，含当前分支，Git 忙碌时可用 | `git/branch.rs` 的 `BranchOp::CopyName`、`GROUPS`、`run_branch_op`、双语 `git-branch-copy-name` | main 无此功能（`bff05288` 仅在 `upstream/dev`） | 待填 | 待验证 |
| F14 | 位置/worktree 菜单「复制工作树名」 | `context_menu.rs::MenuCommand::LocationCopyName`、`context_menu/run.rs` 调 `repo_name` + `set_clipboard`、双语 `git-location-copy-name` | 无对应实现 | 待填 | 待验证 |
| F15 | 格式化结果按文档 ID 与 job 匹配；保存审批按 `save_id` 匹配 | `app/editor/format.rs` 的 `next_id`/`Running.job`/`Outcome`/`launch`/`poll_formatting`/`formatting_done`/`save_with_notes` | `app/editor/format.rs` 有 `perf: choose format tools in the background` 等改动 | 待填 | 待验证 |
| F16 | macOS 窗口句柄从 `App.window.handle`；终端焦点解除；Windows/Linux 关闭走全部项目确认 | `app/lifecycle/window.rs`、`lifecycle/events.rs`、`terminal.rs` | 窗口句柄结构不变；关闭语义改为每窗口 | 待填 | 待验证 |
| F17 | 临时仓库 `core.autocrlf=false`、Windows Git 子进程静默、动画与同步首帧测试可重复 | `app/snapshot/git.rs` fixture、`winc-editor/src/test_util.rs::quiet` | `test_util.rs` 自动合并 | 待填 | 待验证 |
| F18 | `.github/workflows/ci.yml` 在 fork 中保持删除 | 删除状态 | 目标重新包含 `ci.yml` | 待填 | 待验证 |
| F19 | `origin`/`upstream`/`mirror` 分工；禁 rebase、force push；工具文件随当前分支 | 维护规则 | 不适用（仓库层面） | 本轮使用 `merge/upstream-main` 试验分支 | 保留 |
| F20 | 本机未签名 NSIS 与 portable zip；版本取 `VERSION`；本地构建关闭自动更新 | `release/windows/package.ps1`、`windows-packaging.md` | 上游新增 Scoop/winget、MSI 与 arm64 改动（e12dd4aa、6ca408aa） | 待填 | 待验证 |
| F21 | `WindowInput` 随系统窗口在项目间交接，侧栏宽度变化后控件继续接收原生点击 | `Shell::window_input`、`take_window` 的 `touch.window_input.take()`、`sync_window_input`、`snapshot/windows/native_input.rs` | `WindowInput` 留在 `App.input.touch`，每窗口一份；无需交接 | 待填 | 上游等价（架构不同） |

## 回归覆盖边界

| 关联 ID | 边界 | 检查 |
| --- | --- | --- |
| F01/F05/F07/F16/F21 | 离屏测试不建系统窗口；macOS sheet 与窗口回调依赖操作系统 | Windows 用原生输入测试查实际回调；macOS 需实机 |
| F07 | 后台 worktree 提示、另存为、保存审批路由 | 逐项从发起项目操作 |
| F08 | 无目录项目共用 `backups/empty` 与独占锁 | 目录启动时恢复后台开始页 |
| F09/F11/F12 | 空索引检查与 `git add --all` 分两步；路径校验与执行之间允许外部变化 | 真实索引、队列、文件替换检查 |
| F15/F17 | 格式化与部分 Git snapshot 使用 Unix 测试，Windows 不枚举 | Unix 运行对应用例 |
| F20 | 打包脚本改动需重新核对必需文件清单 | 只静态核对，本轮不构建 |

## 合回 dev 的前置条件

1. 「待迁移」项（F01–F04、F06、F07 窗口内归属、F08 多项目现场、F21 项目间交接）得出迁移或废弃结论。
2. 保留表无「回归」。
3. 门禁结果与基线比较完成。

## 待填列的填写要求

- 写具体文件、函数、命令与结果。
- 检查结果标注「实际运行／只编译／静态定位／待验证」及平台。
- 不适用的默认值写明原因。
