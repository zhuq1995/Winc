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

本轮不触碰 F01–F21 的实现文件：`winc.rs`、`app.rs`、`layout.rs`、`keymap/action.rs`、`app/lifecycle/**`、`app/input/mouse/**`、`view/workspace/**`、`app/git/commit/**`、`view/git/**` 均未改动。唯一触及设置页的提交 `d7f6831c` 只新增 `Setting::GitPath` 一项，fork 的页面行布局与 `Setting::GitOpenWorktree` 相关代码未变。

| 受影响面 | 结果 |
| --- | --- |
| F09–F12 暂存与提交 | 未改动；`cargo test -p winc-app --lib directory_staging` 25 通过 |
| F13／F14 复制名 | 未改动；`snapshot::git::branch`、`location_picker` 测试通过 |
| F15 格式化保存 | `crates/winc-editor/src/tools/format` 新增 `fragment.rs`，`save_id`／`saving_document` 契约不变 |
| F17 测试可重复性 | 新测试沿用 `cargo test` 现有夹具，未引入本机 PATH 依赖（`d7f6831c` 的 `reaches` 门控未移植，见第 5 节） |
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
