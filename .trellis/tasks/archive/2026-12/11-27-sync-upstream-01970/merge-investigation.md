# 合并调查报告：upstream/main v0.1.970

调查阶段产物，供确认后再实施合并。命令结果取自本地上游引用。

## 1. 范围

| 项 | 值 |
| --- | --- |
| `old_dev` | `f8d350b`（dev，VERSION 0.1.733） |
| `target` | `b16b8282`（`upstream/main`，VERSION 0.1.970） |
| 合并基点 | `e7d6fefb` |
| 提交数 | 落后 415、领先 54 |
| 规模 | 1149 个文件，+106172 / −45931 |
| 冲突 | `git merge-tree` 报 54 个文件，无 modify/delete |
| 上游开发线 | `upstream/dev` 另有 87 个提交未并入 main，本轮不涉及 |

## 2. 上游功能清单

`git log --no-merges --grep='^feat' e7d6fefb..b16b8282` 共 101 个 `feat` 提交。

| 分类 | 数量 | 说明 |
| --- | --- | --- |
| 触及窗口层文件 | 85 | 改动包含 `crates/winc-app/src/winc.rs`、`app.rs`、`lib.rs`、`layout.rs`、`keymap/action.rs`、`app/lifecycle/**`、`app/input/**`、`view/workspace/**`、`app/snapshot/windows.rs` 之一 |
| 不触及窗口层 | 16 | 见下表，可直接移植或独立合入 |

不触及窗口层的 16 个：

| 提交 | 功能 |
| --- | --- |
| `6050c459` | Arch 系发行版的安装包 |
| `60006a19` | 暂存区视图分开显示已暂存与未暂存差异 |
| `b1d61512` | `latexmkrc` 识别为 Perl |
| `89862e7e` | Liquid、Nunjucks 高亮 |
| `7107675f` | Markdown 预览编辑平滑 |
| `0890fa92` | Astro 高亮与格式化 |
| `e12dd4aa` | Scoop、winget 安装与 MSI 修复 |
| `6ca408aa` | Linux arm64 与 glibc 2.28 打包 |
| `00baa285` | 无范围选项的格式化命令作用于选区 |
| `a7ee3d77` | 从文件树拖出文件到其他程序 |
| `552b47c9` | 附加文件夹进入快速打开、搜索与 Git |
| `d7f6831c` | Git 程序设置与缺失提示 |
| `38febfeb` | emoji 序列合成 |
| `d7fd618c` | 日志文件高亮 |
| `991f499d` | 文档图标与 Windows 文件类型关联 |
| `6f5811fc` | 自动加载项目 Python 环境到终端 |

与自有功能重叠的上游实现（需按「完全一致」标准核对）：

| 自有功能 | 上游实现 |
| --- | --- |
| 真实索引提交、改动分组、目录暂存 | `87ede46b`、`60006a19`、`bfb42601`、`2dd1f72f` |
| 关闭窗口/退出前确认 | `8057baf5` |
| 窗口尺寸与位置恢复 | `a7abd02d` |
| 一个窗口多个文件夹 | `d5f346ab`、`552b47c9`、`c3d13e1d`、`06b528ba`、`3a510193` |
| 编辑区与终端分栏 | `b905bdcc`、`c0c1c355`、`8010e5af` |

## 3. 自有功能影响面

| ID | 上游是否改动实现文件 | 上游是否有等价实现 | 合并风险 | 保留方式 |
| --- | --- | --- | --- | --- |
| F01 单窗口多项目 | 是（`winc.rs` +214/−48、`lifecycle/window.rs` +228/−67） | 无；`Slot`/`WindowKey` 仍是一窗口一 `App` | 高：项目与窗口交接需在新结构上重写 | 保留 fork |
| F02 项目列表 | 上游删除 `view/workspace/projects.rs`，`layout.rs` 改动 | 无 | 高：布局、命中、绘制三处都要在新结构上重建 | 保留 fork |
| F03 拖拽排序 | 是（`input/mouse/drag.rs` 改写为文本拖拽） | 无 | 高 | 保留 fork |
| F04 项目名称与标记 | 是（`winc.rs`） | 无 | 中 | 保留 fork |
| F05 打开路由 | 是（`lib.rs` +121/−32） | 部分：上游有 `window_with`/`window_containing` 与附加文件夹 | 中：路由语义不同，需逐条对 | 保留 fork，逐项核对 |
| F06 关闭项目 | 是（`lifecycle/closing.rs`、`keymap/action.rs`） | 无；上游 `MenuCommand::CloseProject` 是关闭文件夹的别名 | 中 | 保留 fork |
| F07 提示归属与退出 | 是（`closing.rs` +123/−17、`winc/tests.rs`） | 部分：`8057baf5` 提供关闭/退出确认，按窗口询问 | 中高：推迟关闭与项目归属需重新接 | 保留 fork |
| F08 现场与备份 | 是（`workspace/session.rs`、`lifecycle/*`） | 部分：`a7abd02d` 按窗口恢复尺寸位置 | 中 | 保留 fork |
| F09 真实索引提交 | 是（`app/git/commit/**`） | 是，行为一致：提交取索引、`git commit --file=- --cleanup=whitespace` | 低（已核对并回填 `commit_status`、`stage_all_if_empty`） | 上游等价 + fork 补丁 |
| F10 默认暂存区 | 是（四处位置都存在） | 是，仅默认值不同 | 低（已改为 `!= Some(false)`） | 上游等价 + fork 默认值 |
| F11 部分暂存与边界 | 是（`winc-core/diff/staging.rs` 自动合并） | 是 | 低（已回填 `check_partial_path`、`is_symlink`） | 上游等价 + fork 校验 |
| F12 暂存队列 | 是（`commit/staging.rs`） | 是（`StageJob`/`push_staging`/`pump_staging` 已在目标） | 低（已接回 `LineChanges::index_changed`） | 上游等价 |
| F13 复制分支名 | 是（`git/branch.rs`） | 无 | 低（已回填） | 保留 fork |
| F14 复制工作树名 | 是（`context_menu*`、`git/location_picker.rs`） | 无 | 低（已回填） | 保留 fork |
| F15 格式化作业号 | 是（`editor/format.rs` 重写审批流） | 部分：按内容比较判旧结果、`save_step_done` | 中：需核对「关闭时等待格式化中的保存」 | 待核对后定 |
| F16 macOS 窗口句柄 | 是（`lifecycle/window.rs`） | 是（结构不同，窗口自持） | 中 | 上游等价（待实机） |
| F17 测试可重复性 | 是（`test_util.rs` 自动合并） | 是 | 低 | 上游等价 |
| F18 CI 保持删除 | 上游重新加入 `ci.yml` | 不适用 | 低 | 结果树删除 |
| F19 分支纪律 | 不适用 | 不适用 | 无 | 保留 |
| F20 打包脚本 | 是（`release/windows/package.ps1`） | 部分：Scoop/winget/MSI 改动 | 中：需按 F20 重核必需文件 | 待核对 |
| F21 `WindowInput` 交接 | 是（`app/input/touch.rs`、`lifecycle/events.rs`） | 是：每窗口一份，无需交接 | 中：项目交接回归需在新结构上重做 | 上游等价（架构不同） |

## 4. 冲突范围

| 分组 | 文件数 | 处理 |
| --- | --- | --- |
| 窗口与项目架构（取上游） | 21 | `winc.rs`、`winc/tests.rs`、`app.rs`、`app/input/mouse*`、`app/input/context_menu*`、`app/lifecycle/{closing,events,window}.rs`、`app/workspace/{files,background_save}.rs`、`app/snapshot/{windows.rs,workspace/session.rs}`、`view/workspace{,.rs,/panel.rs}`、`keymap/action.rs`、`lib.rs` |
| Git 暂存与提交（手工） | 24 | `app/git/commit/**`、`app/git/{branch,commit,worktree,log/tree}.rs`、`view/git/commit**`、`app/snapshot/git/**`、`app/editor/format.rs`、`winc-editor/src/git.rs`、`crates/winc-i18n/locales/**` |
| 收尾 | 9 | `app/settings.rs`、`app/snapshot/{editor/navigation.rs,preview/live.rs}`、`winc-config/src/config.rs`、`view/diff.rs`、`app/diff.rs` |

## 5. 当前试验分支状态

`merge/upstream-main` 自 `f8d350b` 建立，已提交合并 `da601852`，工作区另有未提交回填。

| 项 | 结果 |
| --- | --- |
| F09–F15 回填 | 已完成，`cargo test -p winc-app --lib directory_staging` 25 通过 |
| 编译 | `cargo check --workspace --all-targets` 无错误无警告 |
| 静态检查 | `cargo clippy --workspace --all-targets` 无警告；`cargo fmt --all --check` 通过 |
| F01–F04、F06 | 结果树中不存在：`view/workspace/projects.rs` 删除，`PROJECTS_WIDTH`、`project_label`、`projects_close`、`has_window`/`take_window` 均为 0 处 |
| F07、F08 | 仅保留上游按窗口的实现 |
| F21 | 结构为每窗口一份 `WindowInput`，无项目间交接 |
| 与红线 1 的关系 | 不满足：多项目功能在结果树中消失，不能合回 dev |

## 6. 验证方案

| 类别 | 命令 | 平台边界 |
| --- | --- | --- |
| 结构 | `git diff --name-only --diff-filter=U`、`git diff --check` | 全平台 |
| 编译 | `cargo check --workspace --all-targets` | 全平台 |
| 格式与静态 | `cargo fmt --all --check`、`cargo clippy --workspace --all-targets` | 全平台 |
| 单元与集成 | `cargo test --workspace --no-fail-fast` | 与基线比较；`winc-pty --test windows` 有既有环境失败 |
| 暂存与回滚 | `cargo test -p winc-app --lib directory_staging` | 全平台，真实 Git 索引 |
| 项目与窗口 | `cargo test -p winc-app --lib project_switch_transfers_native_hit_test_updates`、`closing_the_shared_window_` | Windows 实机；macOS 需实机 |
| Unix 专属 | `cargo test -p winc-app --lib` 中的 `cfg(unix)` 用例 | Unix 环境 |

## 7. 建议方案

| 方案 | 做法 | 工作量 | 风险 | 是否保全部 F01–F21 |
| --- | --- | --- | --- | --- |
| A 整仓合并 + 窗口层迁移 | 接受上游结构，在新结构上重新实现 F01–F04、F06、F07 提示归属、F08 现场、F21 交接（fork 侧 2236 行对上游同文件 4000+ 行改动） | 大，单一周期 | 高：迁移期间多项目体验中断，回归面覆盖窗口、输入、退出 | 终态保留，期间不满足 |
| B 按功能移植上游 | dev 保持单窗口架构，逐项移植上游功能；85/101 个 feat 依赖新结构，需逐个适配 | 中，可分阶段 | 低：自有功能不受影响；长期维护补丁集 | 是 |
| C 分两步（先移植、后迁移） | 本轮只落与窗口层无关的 16 个 feat 与 Git 暂存相关回填（F09–F14 已具备），单窗口迁移另立任务单独设计 | 中，本轮可交付 | 低 | 是 |
| D 暂停 | 撤销试验分支，保持 dev 现状 | 无 | 无 | 是 |

方案 C 复用当前分支已完成的 F09–F15 回填；方案 A 需要在该分支上继续迁移窗口层；方案 B、D 需要撤销窗口层覆盖的提交。

## 8. 决定与执行

| 项 | 决定 |
| --- | --- |
| 路线 | C 分两步（先移植、后迁移） |
| `merge/upstream-main` | 保留作参考：`da601852` 与未提交的 F09–F15 回填不合回 `dev`，不删除 |
| 本轮范围 | 语法、PTY、发行脚本、编辑器能力、Git 设置五批，共 11 个上游提交 |
| 本轮工作分支 | `feat/upstream-01970-port`（自 `dev` `f8d350b`） |

本轮排除的上游提交：

| 提交 | 内容 | 原因 | 归宿 |
| --- | --- | --- | --- |
| `60006a19` | 暂存区拆分两份差异 | `dev` 已有 `Compare::{Working,Staged,Head}` 与 `app/git/diffs.rs` 的同等能力 | 长期不合并，登记为自有实现覆盖 |
| `552b47c9` | 附加文件夹进入快速打开、搜索与 Git | 依赖上游「窗口附加文件夹」，属窗口结构 | 迁移任务 |
| `7107675f` | Markdown 预览内流畅编辑 | 依赖上游重写的预览管线，`dev` 无对应结构 | 迁移任务后评估 |
| `991f499d` | 文档图标与 Windows 文件类型关联 | 66 个图标资源与注册表写入整体引入，需单独做功能取舍 | 单独任务 |
| `a7ee3d77` | 从文件树拖出文件到其他程序 | 新增 `macos/drag.rs`、`windows/drag.rs`，与 fork 的原生窗口层相邻 | 单独任务，迁移结论后评估 |
| 85 个窗口层 `feat` | — | 依赖上游一窗口一 `App` 的窗口、输入、布局结构 | 迁移任务 |

逐条执行结果记入本文件第 9 节。
