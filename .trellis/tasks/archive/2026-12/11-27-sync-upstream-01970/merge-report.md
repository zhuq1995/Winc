# 合并报告：upstream/main v0.1.970

## 1. 范围

| 项 | 值 |
| --- | --- |
| 上游目标 `target` | `b16b8282`，v0.1.970（`upstream/main`） |
| 合并前 dev `old_dev` | `f8d350b`，v0.1.733 |
| 合并基点 | `e7d6fefb` |
| 提交差 | 落后 415，领先 54 |
| 文件变更 | 1149（684 修改 / 287 新增 / 171 删除 / 7 重命名），+106172 / −45931 |
| `git merge-tree` 冲突 | 54 个文件；提交都改内容，没有「一边改、一边删」 |
| 前置核对 | 目标的分栏、提交历史、附加文件夹、真实 Git 索引提交依赖 `winc.rs`／`app.rs`／`lifecycle`／`input`／`view/workspace` 的新结构 |

## 2. 上游功能清单（按移植难度）

### 可移植（与窗口层无关）

| 提交 | 内容 | 落地 |
| --- | --- | --- |
| `b1d61512` | `latexmkrc` 识别为 Perl | `afd7bab2` |
| `d7fd618c` | 日志文件高亮 | `053196e2` |
| `0890fa92` | Astro 语法与格式化 | `ea82ac59` |
| `6050c459` | Arch 系安装脚本 | `08f4f99e` |
| `6f5811fc` | 终端自动加载项目 Python 环境 | `30948bc9` |
| `00baa285` | 选区格式化支持无 range 参数的工具 | `2c19085a` |
| `38febfeb` | 组合 emoji 按一个字形绘制 | `60d29165` |
| `d7f6831c` | 设置中指定 Git 程序、说明缺失原因 | `eb5dec49` |

### 依赖窗口层重写（本轮不移植）

101 个 `feat` 提交中 85 个触及 `winc.rs`、`app.rs`、`lib.rs`、`layout.rs`、`keymap/action.rs`、`app/lifecycle/**`、`app/input/**`、`view/workspace/**`、`app/snapshot/windows.rs`。这些属于单窗口架构迁移任务。

### 与自有功能重叠（保留 fork 实现）

| 上游提交 | 重叠的自有功能 | 理由 |
| --- | --- | --- |
| `87ede46b`、`60006a19`、`bfb42601`、`2dd1f72f` | F09–F12 真实索引提交与部分暂存 | fork 的实现已覆盖，且建立在 fork 的暂存队列与行身份上 |
| `8057baf5` | F07 关闭确认 | fork 的确认按项目归属，入口不同 |
| `a7abd02d` | F08 窗口尺寸恢复 | fork 按项目保存现场 |
| `d5f346ab`、`552b47c9`、`c3d13e1d`、`06b528ba`、`3a510193` | F01–F05 窗口与多项目 | fork 单窗口多项目已实现同等能力 |
| `b905bdcc`、`c0c1c355`、`8010e5af` | 面板分栏 | 与 fork 的布局结构冲突 |

### 排除（不采用）

| 项 | 理由 | 登记 |
| --- | --- | --- |
| `.github/workflows/ci.yml` | 构建检查在本地执行 | `fork-features.md` E01 |
| 上游一窗口一 `App` 结构 | fork 单窗口多项目依赖自有实现 | `fork-features.md` E02 |
| `6ca408aa` Linux arm64 打包 | fork 只构建 Windows；`release/linux` 已与上游分叉 | E03 |
| `e12dd4aa` Scoop／winget／MSI | fork 不发布这些渠道，MSI 不在 F20 范围 | E04 |
| `89862e7e` Liquid／Nunjucks | 需要上游拆分后的 `shell_integration/registry.rs`，属结构性改动 | E05 |

## 3. 自有功能影响面

本轮没有改动窗口与项目层：`winc.rs`（除既有 `set_staging` 调用）、`app.rs`、`layout.rs`、`keymap/action.rs`、`app/lifecycle/**`、`app/input/mouse/**`、`view/workspace/**` 均未变。以下文件承载 F01–F21 的实现，按「同文件迁就」处理：只取与自有功能不重叠的 hunk，取后逐项核对。

| 文件 | 承载的功能 | 本轮改动 | 核对结果 |
| --- | --- | --- | --- |
| `crates/winc-app/src/app/settings.rs` | F10 暂存区默认值（`Setting::GitStagingArea => config.git_staging_area != Some(false)`） | `d7f6831c` 新增 `set_git_path` | 默认值判断保持 `!= Some(false)`；设置页测试通过 |
| `crates/winc-config/src/config.rs` | F10 字段与注释 | `d7f6831c` 新增 `git_path` | `git_staging_area` 字段、`stagingArea` 键与注释未变 |
| `crates/winc-app/src/app/git.rs` | F09／F12 提交与暂存调度 | `d7f6831c` 改 Git 程序选择与缺失说明 | `directory_staging` 25 通过 |
| `crates/winc-editor/src/git.rs` | F09 `commit_status`、F11 路径校验 | `d7f6831c` 新增 `locate` 支持 | `commit_status`、`check_index_paths`、`stage` 未变；`reaches` 门控未移植（第 5 节） |
| `crates/winc-app/src/view/git/commit.rs` | F10 行内与目录按钮目标 | `d7f6831c` 画 Git 缺失提示 | 按钮目标判定未变 |
| `crates/winc-editor/src/tools/format.rs`、`format/fragment.rs` | F15 格式化执行层 | `00baa285` 选区格式化 | `save_id`／`saving_document` 判定在 `crates/winc-app/src/app/editor/format.rs`，未变 |
| `crates/winc-app/src/app/snapshot/editor/format.rs` | F15 测试 | `00baa285` 增片段格式化用例 | 见下 |

| 功能 | 本轮实跑结果（Windows） |
| --- | --- |
| F09／F10／F12 暂存与提交 | `cargo test -p winc-app --lib -- directory_staging` 25 通过 |
| F13／F14 复制名 | `branch_ops_are_grouped_with_separators`、`copy_branch_name_stays_enabled_while_busy`、`location_menu_copies_the_selected_worktree_name` 通过 |
| F10 四处默认值 | `app/settings.rs:761`、`app/git/commit/staging.rs:164`、`lib.rs:251`、`winc.rs:947` 仍为 `!= Some(false)`；`crates/winc-config` 的 `stagingArea` 键未变 |
| F15 格式化保存 | 契约代码未变；`a_stale_format_result_is_discarded` 在 Windows 不编译（`app/editor/format.rs:1046` 的 `#[cfg(all(test, unix))] mod tests;`），属基线既有缺口 |
| F17 测试可重复性 | 新测试沿用现有夹具，未引入本机 PATH 依赖；`reaches` 门控未移植（第 5 节） |
| F18 CI 删除 | 保持删除，上游 `ci.yml` 未引入 |
| F20 打包脚本 | 未改动 `release/windows/package.ps1` |

## 4. 实施方式

1. 从 `dev` 建 `feat/upstream-01970-port`（`f8d350b`），整仓合并的 `merge/upstream-main` 保留为参考，不合回 dev。
2. 每条移植取该上游提交自身的 hunk：`git diff <sha>^ <sha> -- <paths> | git apply --reject --whitespace=nowarn`。`git cherry-pick` 在分叉基线上会带进上游其他提交的内容，不使用。
3. 冲突以 `.rej` 暴露后逐条判断：属于其他上游提交的上下文段落直接放弃；属于本提交但依赖未移植代码的部分改写。
4. 每条提交单独编译并运行对应用例，最后跑全套门禁。

## 5. 检查结果

| 项 | 结果 |
| --- | --- |
| `git diff --check` | 通过 |
| `cargo fmt --all --check` | 通过 |
| `cargo clippy --workspace --all-targets` | 无警告 |
| `cargo test --workspace --no-fail-fast` | 全部通过（含 `winc-app` 809、`winc-editor` 442、`winc-pty` 含 `--test windows`、`winc-syntax` 63、`winc-i18n` 9） |
| 编译边界 | `crates/winc-app/src/app/snapshot/settings/format.rs` 的 Astro 格式化页测试在 `#[cfg(unix)]` 下，Windows 只编译不运行 |
| 未移植的门控 | `0890fa92` 的 `LineState::embedded_language`（属 `3ea8667d`）、`Language::file_name`（属 `e295f77d`）；`d7f6831c` 的 `reaches` 门控与 `a_local_repository_without_local_git_reports_not_installed`（依赖上游把测试 PATH 固定为本机环境的前提，fork 的夹具不同，移植后 25 个暂存区测试报「未找到 Git」） |

## 6. 后续

- 单窗口架构迁移：另立任务，按 F01–F04、F06–F08、F16、F21 重新设计，不在本轮范围。
- `89862e7e`：先拆 `shell_integration` 模块再移植。
- Linux arm64 打包（`6ca408aa`）与 Scoop／winget（`e12dd4aa`）：fork 需要这些发布渠道时再处理。

## 7. 本地 Windows 包（F20）

构建 HEAD `70f943ce`（`dev`），`VERSION` 0.1.733，未签名、未配置更新公钥（自动更新关闭）。

| 项 | 结果 |
| --- | --- |
| 主程序与 pty | `cargo build --release --locked --target x86_64-pc-windows-msvc -p winc -p winc-pty` 完成 |
| musl 监视器 | `cargo build --release --locked --target x86_64-unknown-linux-musl -p winc-watch` 完成 |
| 服务进程与图标 | `cargo xtask server`、`cargo xtask icons` 完成 |
| conpty | `release/windows/conpty.ps1` 退出 0，`conpty.dll`、`OpenConsole.exe` 已在 release 目录 |
| 便携包 | `target/x86_64-pc-windows-msvc/release/bundle/portable/Winc-0.1.733-windows-x64-portable.zip`，8,220,932 字节，`unzip -t` 无错误，13 个文件 |
| 安装包 | `target/x86_64-pc-windows-msvc/release/bundle/nsis/Winc-0.1.733-windows-x64-setup.exe`，5,873,889 字节，`FileVersion` 0.1.733、`ProductName` Winc |
| 主程序哈希 | 包内 `winc.exe` 与 `target/x86_64-pc-windows-msvc/release/winc.exe` 同为 `19892e8c816588183e1f4f0007cf628527a397c022b50bb9aabcae3161ad5ecd` |
| 必需文件 | `winc.exe`、`winc-pty.exe`、`conpty.dll`、`OpenConsole.exe`、`winc-watch`、`winc-server-Linux-{x86_64,aarch64}`、`winc.ico`、`bin/winc`、`bin/winc.cmd`、`LICENSE`、`NOTICE`、`data/README.txt` 齐全 |

`winc.exe` 没有版本资源：仓库未使用 `winres`，版本号由 NSIS 脚本的 `VIProductVersion` 写进安装包。安装与注册表检查（`release/windows/verify.ps1`）需要单独授权。
