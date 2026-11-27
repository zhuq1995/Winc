# 技术设计：先移植窗口层无关的上游改进

## 1. 路线

| 项 | 决定 |
| --- | --- |
| 整仓合并 | 取消。`merge/upstream-main`（`da601852` + F09–F15 回填）保留作参考，不合回 `dev` |
| 本轮范围 | 把 `merge-report.md` 中「可移植」的上游提交移植到 `dev` 线上 |
| 迁移 | 单窗口多项目迁移到 `Slot`/`WindowKey` 结构另立任务，不在本轮 |
| 工作分支 | 从 `dev` `f8d350b` 建 `feat/upstream-01970-port` |

## 2. 移植机制

1. 对每个上游提交 `git cherry-pick -n <sha>`，冲突时保留 fork 结构，只补上游引入的新文件与新分支。
2. 上游改动落在 fork 已重写的文件上时，先判断该文件是否承载 F01–F21 任一项：承载则保留 fork 实现，只取其新增能力中被显式调用的部分；不承载则按上游合并。
3. 每个提交单独编译并跑受影响 crate 的测试；提交说明写上游 SHA 与原提交标题。
4. 无法在不碰窗口层的前提下落地时，停止该条，退回报告并在 `merge-report.md` 记录原因与归宿。

## 3. 逐项可行性（已核对 dev 树）

`git cat-file -e f8d350b:<path>` 逐文件检查结果：「新增文件」表示该提交新建的文件在 dev 中不存在，属正常新增。

| 上游 SHA | 内容 | 触及范围 | 判定 |
| --- | --- | --- | --- |
| `b1d61512` | latexmkrc 识别为 Perl | `crates/winc-syntax/src/lang/script.rs`、`lang/tests.rs` | 移植，2 行 + 3 行测试 |
| `d7fd618c` | 日志文件高亮 | `winc-syntax`（新增 `lexer/log.rs` 449 行）、`crates/winc-app/src/theme.rs` | 移植，纯新增 |
| `0890fa92` | Astro 高亮与格式化 | `winc-syntax`（新增 `lexer/tests/astro.rs`）、`winc-editor/src/tools/format/tools.rs`、`winc-app` 快照测试 | 移植，含 `tools.rs` 适配 |
| `89862e7e` | Liquid / Nunjucks 模板 | `winc-syntax`（新增 `lexer/tests/template.rs`）、`winc-app` 新增 `shell_integration/registry.rs`、`theme/kinds.rs`、安装包脚本 | 移植，需补 `shell_integration` 模块结构 |
| `6f5811fc` | 终端自动加载项目 Python 环境 | `winc-pty`（新增 `shell/python.{sh,fish}`、`helper/python.rs`、测试）、`winc-config` 文案 | 移植，crate 独立 |
| `e12dd4aa` | Scoop / winget 安装与 MSI 修复 | `release/windows/*`、新增 `.github/workflows/release-winget.yml`、`updates.rs`、设置页文案 | 移植；`release-winget.yml` 是否保留按 F19 判断（fork 不用上游 CI） |
| `6ca408aa` | Linux arm64 与 glibc 2.28 | `release/linux/*`、`xtask/src/linux_baseline.rs`、`updates/appimage.rs` | 移植，`xtask` 校验项需确认是否能本地跑 |
| `6050c459` | Arch 依赖发行版的安装脚本 | `release/linux/arch/install-arch.sh` | 移植，纯脚本 |
| `00baa285` | 选区格式化支持无 range 参数的工具 | `winc-editor/src/tools/format.rs`、新增 `format/fragment.rs`、`winc-app` 快照测试、`format.ftl` | 移植，`format.rs` 与 F15 同在但不同函数 |
| `38febfeb` | 编辑器/预览/终端组合 emoji 序列 | `winc-core/src/text/*`、`winc-render`（新增 `text/sequence.rs`）、`winc-app/src/view/{editor,terminal,preview,diff}` | 移植；view 层不含窗口结构 |
| `d7f6831c` | Git 程序设置与缺失说明 | 新增 `winc-editor/src/git/locate.rs`、`winc-editor/src/git.rs`（fork 已改）、`winc-app` 设置页与 `config` 字段 | 移植；`git.rs` 保留 fork 的暂存实现，只取探测重构 |

以下本轮不移植，记入 `merge-report.md` 排除清单：

| 上游 SHA | 内容 | 不移植原因 | 归宿 |
| --- | --- | --- | --- |
| `60006a19` | 暂存区拆分为已暂存/未暂存两份差异 | fork 已有 `Compare::{Working,Staged,Head}` 与 `app/git/diffs.rs` 能力，上游为另一套实现 | 不合并；技能登记为「自有实现覆盖」 |
| `552b47c9` | 附加文件夹进入快速打开/搜索/Git | 依赖上游「窗口附加文件夹」（`d5f346ab`），属窗口结构迁移 | 迁移任务 |
| `7107675f` | Markdown 预览内流畅编辑 | 依赖上游 0.1.970 重写的预览管线（`write`/`live_caret` 结构在 dev 中不存在） | 迁移任务后单独评估 |
| `991f499d` | 文档图标与 Windows 文件类型关联 | 新增 66 个图标资源与注册表写入，牵动 `theme`/`shell_integration` 整体；不做功能取舍就整体引入 | 单独任务 |
| `a7ee3d77` | 从文件树拖出文件到其他应用 | 新增 `macos/drag.rs`、`windows/drag.rs`，与 fork 的窗口/原生输入层相邻（F16/F21） | 单独任务，在迁移结论后评估 |
| 其余 85 个 `feat` | — | 依赖上游一窗口一 `App` 的窗口/输入/布局结构（见 `merge-report.md` 清单） | 迁移任务 |

## 4. 顺序

按「crate 独立、无共享结构」优先：语法与词法 → PTY → 打包脚本 → 编辑器能力 → Git 设置。

理由：语法与 `winc-syntax` 的改动只被 `lang` 表引用；PTY 改动限于 `winc-pty`；打包脚本不参与编译；编辑器的格式化与 emoji 触及 `winc-core`/`winc-render`，需要全套测试；Git 设置触及 fork 已改的 `crates/winc-editor/src/git.rs`，放最后。

## 5. 验证

| 阶段 | 命令 |
| --- | --- |
| 每个提交 | `cargo check -p <crate> --all-targets`，按需 `cargo test -p <crate>` |
| 语法批次完成 | `cargo test -p winc-syntax` |
| PTY 批次完成 | `cargo test -p winc-pty`（`--test windows` 为既有环境失败） |
| 全部完成 | `git diff --check`、`cargo fmt --all --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace --no-fail-fast` |

基线：`dev` 上 46 个测试 target 全绿，`winc-pty --test windows` 为既有伪控制台失败。

## 6. 回滚

- 单个提交：`git revert <本分支提交>`，或提交前 `git checkout -- .`。
- 整批放弃：`git switch dev && git branch -D feat/upstream-01970-port`；`dev` 未改动。
