# 上游同步报告：暂存归上游 + 移植其余改动

调查范围为只读操作。实施前的确认点在最后一节。

## 1 范围

| 项 | 值 |
| --- | --- |
| fork | `dev` @ `091f8fb7`，VERSION `0.1.733` |
| 目标 | `upstream/main` @ `4b821907d6c1003ec690e5d8d50fdc148f6138dc`，tag `v0.2.145` |
| 上次同步点 | tag `v0.1.970`（`b16b8282`），仍落后 231 个 no-merge 提交 |
| 真实合并基点 | `e7d6fefb`（tag `v0.1.733`）；dev 不含上游历史，逐条移植累积而来 |
| 提交差 | `HEAD...upstream/main` = 领先 67 / 落后 799 |
| 净差异 | 1035 个文件，`+167458 / −71625`（`v0.1.970..upstream/main`） |
| 直接整仓 merge | `git merge-tree` 报 412 个冲突文件（窗口层 44 / Git 层 66 / 其他 302），不可行 |
| 许可证 | 上游自 v0.2.0（`be2eb96c`）改为 GPL-3.0-or-later；用户已确认接受 |

## 2 提交分类（231 条）

详细清单见 [research-commit-classification.md](research-commit-classification.md)。

| 类 | 条数 | 含义 | 本轮处理 |
| --- | --- | --- | --- |
| A 可移植 | 96 | 不触窗口层（`winc.rs`、`app.rs`、`app/lifecycle`、`app/input`、`view/workspace`、`layout.rs`），可独立编译 | 移植 |
| B 依赖窗口/应用结构 | 98 | 依赖一窗口一 App 的字段、布局或生命周期 | 不取 |
| C Git/暂存 | 21 | 提交视图、仓库列表、分支菜单、暂存相关 | 暂存相关的 15 条随 WP1 取；其余不取 |
| D 与自有功能重叠 | 6 | F01–F21 同一处实现 | 保留 fork |
| E 排除 | 10 | 打包、CI、许可、工作流 | 只取许可（`be2eb96c`） |

A 类文件面：909 次改动、去重 500 个文件、命中窗口层 0 个、与 fork 已改文件同名 52 个（来源是 fork 之前的 8 次移植）。96 条里有 56 条至少命中其中一个同名文件。

## 3 三个工作包

### WP1 暂存子系统改为上游实现

依据 [research-staging-graft.md](research-staging-graft.md)。上游算法核心是 `crates/winc-core/src/diff/staging.rs` 与 `crates/winc-editor/src/git/commit.rs`，应用层队列在 `crates/winc-app/src/app/git/commit/staging.rs`。

必做的四个缺失类型/缓存（上游有、fork 无）：

| 项 | 上游位置 | 用途 |
| --- | --- | --- |
| `DiffKind {Whole, Unstaged, Staged}` | `crates/winc-app/src/app/git/diffs.rs:10` | fork 用 `Compare`，语义一一对应，二选一改名或别名 |
| `CommitState::index` + `IndexText` | `crates/winc-app/src/app/git/commit.rs:860`、`commit/state.rs:427` | 每文件索引文本与已暂存段落缓存 |
| `Outcome::IndexText` | `crates/winc-app/src/app/git/commit.rs:728` | 暂存后回送索引文本 |
| `CommitRows::file_rows` / `files()` | `crates/winc-app/src/app/git/commit.rs:266-291` | 同一路径两组各一行的定位 |

要删除的 fork 独有暂存改动 18 项（`research-staging-graft.md` §3 F1–F18），其中影响用户可见行为的是：

| fork 行为 | 上游对应 | 后果 |
| --- | --- | --- |
| 暂存区视图默认开启（4 处 `!= Some(false)`） | `== Some(true)`，启动与新窗口不设 | 默认关闭，需在设置里打开 |
| `stage_all_if_empty` + `AddAll` + 「暂存全部并提交」确认 | 提交走 `git commit --all`（`CommitScope::All`） | 空暂存区直接提交全部，不再弹确认 |
| `check_partial_path` / `check_index_paths`（符号链接、目录、嵌套仓库） | 只有 `require_trust` | 不再拦截这些路径 |
| `restore_worktree` + `rollback_status` | `discard_unstaged` + `status_in` | 回滚未暂存改动改走上游路径 |
| 部分暂存前保存未保存缓冲（`stage_buffer`） | 只在分段暂存前保存 | 勾选暂存读磁盘内容 |
| `snapshot/directory_staging.rs`（635 行）+ `save_and_commit.rs`（350 行） | 无此文件 | 删除，测试换成上游的 `snapshot/git/commit/staging.rs` |
| 部分暂存选择存在 App（切标签不丢） | 存在 `DiffTab`（切标签丢） | 行为随上游 |
| 暂存区视图下未跟踪文件单独成组 | 并入「更改」 | 行为随上游 |

保留：`stages_by_hunk` 的 `!entry.is_symlink` 一行（`crates/winc-app/src/app/git/commit/state.rs:433`）。删除它会让部分暂存改写符号链接条目，属于数据损坏面；其余 F 项按上游删除。

### WP2 移植 A 类 96 条提交

按 `research-commit-classification.md` §5 的 11 批顺序落地：

| 批 | 内容 | 条数 | 风险 |
| --- | --- | --- | --- |
| 1 | 独立 crate 单点（pty、preview、watch、core） | 11 | 低 |
| 2 | 终端/工作区/滚动 | 12 | 中，`crates/winc-editor/src/document.rs` 顺序敏感 |
| 3 | PDF 渲染 | 4 | 中 |
| 4 | 渲染层字体（连字、字体回退） | 7 | 高，与 fork 的 emoji 自绘同文件 |
| 5 | winc-syntax DFA/语言定义 | 15 | 高，整组不可拆，且需同步 B 类 #22 的 5 处调用点 |
| 6 | typeset / Markdown 预览 | 13 | 中高 |
| 7 | 查找 find | 7 | 中 |
| 8 | 主题 | 4 | 中，#143/#126 必须成对有序 |
| 9 | 设置页/关于页 | 5 | 中，与 fork 的 Git 程序设置同文件 |
| 10 | Vim | 3 | 低 |
| 11 | 其余（含 Windows 凭据、`.gitignore` 运行配置） | 15 | 中，#51/#55 依赖 B 类，暂缓 |

移植方式：`git diff <sha>^ <sha> -- <paths> | git apply --reject --whitespace=nowarn`，逐条落地、每条 `cargo check`。抽样核实（15 条小提交、按文件计）只有 12%–25% 的 hunk 能直接应用，其余按上游补丁手工搬进 fork 的旧代码。

### WP3 许可证

取 `be2eb96c`：`LICENSE` 换 GPL-3.0 全文、`NOTICE` 加 GPL 声明与 gemoji MIT、根 `Cargo.toml` 的 `license`、`VERSION`、设置页页脚（`crates/winc-app/src/layout/settings.rs` 的 `footer` 字段与 `SETTINGS_FOOTER_GAP`、`layout/settings/about.rs`、`crates/winc-app/src/app/snapshot/settings.rs` 测试）与相关文案。`VERSION` 取 `0.2.145`。

## 4 自有功能影响面

| 功能 | 本轮上游是否有等价实现 | 处置 |
| --- | --- | --- |
| F01–F08、F21 单窗口多项目与窗口交接 | 无（上游仍是一窗口一 App，`crates/winc-app/src/winc.rs` 首行注释） | 保留，A/B 类均不触这些文件 |
| F09 空索引提交前先暂存全部 | 无（上游 `git commit --all`） | 按用户决定删除 |
| F10 回滚未暂存改动 | 有（`RollbackTo::Index` + `discard_unstaged`） | 采用上游 |
| F11 部分暂存路径边界 | 无 | 按用户决定删除 |
| F12 部分暂存符号链接保护 | 无 | 保留一行 `!entry.is_symlink` |
| F13/F14 分支/标签/提交/文件复制菜单 | 有（`BranchOp::CopyName`、`TagOp::CopyName`、`MenuCommand::CopyFileName`）；无「复制工作树名」 | 保留 fork；与 A 类无文件重叠 |
| F15–F20 其他 | — | 与 A 类提交无文件重叠 |

## 5 验证方案

| 层 | 命令/动作 | 覆盖 |
| --- | --- | --- |
| 静态 | `cargo fmt --all --check`、`cargo clippy --workspace --all-targets` | 全仓 |
| 单元/集成 | `cargo test --workspace --no-fail-fast`（已跑基线 `target/baseline/test.log`） | 与基线逐项比较 |
| 加载确认 | `cargo test -p winc-app -- --list` | 确认暂存/窗口测试被加载 |
| Unix 分支 | `cargo check --target x86_64-unknown-linux-musl -p winc-app --all-targets` | 只编译，不跑行为 |
| Windows 实机 | 打开两个项目、切换标签、暂存/取消暂存、部分暂存、回滚未暂存、提交、系统关闭退出、重启恢复 | F01–F08、F21、WP1 |

## 6 工作量与顺序

| 阶段 | 内容 | 量级 |
| --- | --- | --- |
| 1 | WP1 暂存改接 + WP3 许可证，合成一个分支 `feat/upstream-02145-staging` | 4 个新类型 + 18 项删除 + 13 文件接入，1–2 天 |
| 2 | WP2 第 1–4 批（独立 crate 与渲染字体） | 34 条，2–3 天 |
| 3 | WP2 第 5 批语法 DFA（含 B 类 #22 调用点） | 15 条 + 整目录重排，2–3 天 |
| 4 | WP2 第 6–11 批 | 47 条（#51/#55 暂缓）2–3 天 |

每阶段结束跑一次全量门禁并单独提交；阶段之间可停在任意边界，不留在半成品状态。

## 7 不取与已知缺口

| 项 | 原因 |
| --- | --- |
| B 类 98 条 | 依赖一窗口一 App：`self.winc`、按窗口的输入与布局、`git.hits`/`overlays` |
| CPUI 0.1 渲染（#12、#134） | 删除 `crates/winc-render`、换 crates.io 依赖，共 265 文件、198 个在 `crates/winc-app`，属窗口层重写 |
| C 类的提交视图/仓库列表/分支菜单（15 条以外的 6 条） | 依赖 B 类的 `panel`/`repo_list`/`combined_tab` |
| E 类的打包与 CI | `.github/workflows/ci.yml` 保持删除，发布渠道为上游自有 |
| 上游「信任仓库」设置（`e14fc401`、`1766bfbb`） | 依赖 B 类通知栈；WP1 用 `notify_with` 的出错误提示替代 |
| 删除后遗留缺口 | 无空索引暂存全部确认、无符号链接/路径边界拦截、暂存前不保存缓冲、默认关闭暂存区 |

## 8 阶段 1 执行结果

- 分支 `feat/upstream-02145-staging` 完成 WP1 暂存改接、WP3 许可证与 1.9–1.11 收尾，提交 `aa83ec98`；`dev` 以快进合并该提交，再合并远端新增的 `ac37f9dd`（macOS 关窗提示）得 `c4a5bccd`，已推送 `origin/dev`。
- 门禁：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace --no-fail-fast` 通过，1966 passed / 0 failed。
- 测试数较 `target/baseline/test.log` 少 27 项，均为被删功能对应测试：25 项 `app::snapshot::directory_staging::*`、2 项 `git::tests` 的路径与符号链接拦截。
- Windows 实机核对暂存、取消暂存、部分暂存、回滚与提交未执行，留待阶段 2 前的人工检查。
- 阶段 2–4（A 类 96 条与语法 DFA）未开始，任务保持 `in_progress`。
