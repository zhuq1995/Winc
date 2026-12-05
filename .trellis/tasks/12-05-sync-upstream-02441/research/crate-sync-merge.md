# 阶段 0 crate 镜像与三方合并记录

A 组目标 `fcd78edf`（v0.2.441），B 组目标 `d92e169e`（`d970d730^`，见 `fork-features.md` E07），合并基线 `e7d6fefb`。fork 改动文件取自 `git diff --name-only e7d6fefb dev -- crates/… xtask`（不含 `winc-app`、`winc-i18n`）。

分类口径：把工作区文件分别与目标提交、`dev` 的版本比较。两边都相同为「无差异」；只与目标相同为「取目标」；只与 `dev` 相同为「保留 fork」；都不同为「手工合并」。

合计 68 个文件：
取目标 54 个、手工合并 6 个、无差异 1 个、目标已删除 7 个。

| 文件 | 组 | 目标版本 | 结果 | 处理 |
| --- | --- | --- | --- | --- |
| `crates/winc-config/src/config.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-config/src/config/fields.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-config/src/config/tests.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-core/src/diff/staging.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-core/src/editing/movement/tests.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-core/src/text/lines.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-core/src/text/lines/tests.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-core/src/text/wrap.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-core/src/text/wrap/tests.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-editor/src/document.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-editor/src/git.rs` | A | fcd78edf | 手工合并 | 取目标；手工加回 `Entry.is_symlink`（F12） |
| `crates/winc-editor/src/git/commit.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-editor/src/git/locate.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-editor/src/git/parse.rs` | A | fcd78edf | 手工合并 | 取目标；手工加回 `SYMLINK_MODE` 判定（F12） |
| `crates/winc-editor/src/git/pathspec.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-editor/src/git/rebase/tests.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-editor/src/git/sync/tests.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-editor/src/git/tests.rs` | A | fcd78edf | 手工合并 | 取目标；`Entry` 构造补 `is_symlink`，命令行包 `test_util::quiet`（F17） |
| `crates/winc-editor/src/git/tests/locate.rs` | A | fcd78edf | 手工合并 | 取目标；命令行包 `test_util::quiet`（F17） |
| `crates/winc-editor/src/git/worktree/tests.rs` | A | fcd78edf | 手工合并 | 取目标；命令行包 `test_util::quiet`（F17） |
| `crates/winc-editor/src/test_util.rs` | A | fcd78edf | 手工合并 | 保留 fork 的 `quiet`（F17），其余取目标 |
| `crates/winc-editor/src/tools/format.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-editor/src/tools/format/fragment.rs` | A | fcd78edf | 无差异 | — |
| `crates/winc-editor/src/tools/format/tests.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-editor/src/tools/format/tools.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-editor/src/tools/format/tools/tests.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-pty/shell/python.fish` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-pty/shell/python.sh` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-pty/shell/winc.bash` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-pty/shell/winc.fish` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-pty/shell/winc.zsh` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-pty/shell/zshenv.zsh` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-pty/src/helper.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-pty/src/helper/integration.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-pty/src/helper/python.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-pty/src/helper/python/tests.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-pty/src/scripts.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-pty/src/term/width.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-pty/tests/common/mod.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-pty/tests/shells.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-pty/tests/shells/python.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-pty/tests/windows.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-render/src/draw/frame.rs` | B | d92e169e | 取目标 | fork 差异已含于目标 |
| `crates/winc-render/src/lib.rs` | B | d92e169e | 取目标 | fork 差异已含于目标 |
| `crates/winc-render/src/tests.rs` | B | d92e169e | 取目标 | fork 差异已含于目标 |
| `crates/winc-render/src/text.rs` | B | d92e169e | 取目标 | fork 差异已含于目标 |
| `crates/winc-render/src/text/font.rs` | B | d92e169e | 取目标 | fork 差异已含于目标 |
| `crates/winc-render/src/text/font/tests.rs` | B | d92e169e | 取目标 | fork 差异已含于目标 |
| `crates/winc-render/src/text/glyphs.rs` | B | d92e169e | 取目标 | fork 差异已含于目标 |
| `crates/winc-render/src/text/glyphs/tests.rs` | B | d92e169e | 取目标 | fork 差异已含于目标 |
| `crates/winc-render/src/text/sequence.rs` | B | d92e169e | 目标已删除 | fork 侧同名文件一并删除（上游以新结构实现） |
| `crates/winc-render/src/text/sequence/tests.rs` | B | d92e169e | 目标已删除 | fork 侧同名文件一并删除（上游以新结构实现） |
| `crates/winc-syntax/src/lang.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-syntax/src/lang/data.rs` | A | fcd78edf | 目标已删除 | fork 侧同名文件一并删除（上游以新结构实现） |
| `crates/winc-syntax/src/lang/script.rs` | A | fcd78edf | 目标已删除 | fork 侧同名文件一并删除（上游以新结构实现） |
| `crates/winc-syntax/src/lang/tests.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-syntax/src/lexer.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-syntax/src/lexer/log.rs` | A | fcd78edf | 目标已删除 | fork 侧同名文件一并删除（上游以新结构实现） |
| `crates/winc-syntax/src/lexer/markdown.rs` | A | fcd78edf | 目标已删除 | fork 侧同名文件一并删除（上游以新结构实现） |
| `crates/winc-syntax/src/lexer/markup.rs` | A | fcd78edf | 目标已删除 | fork 侧同名文件一并删除（上游以新结构实现） |
| `crates/winc-syntax/src/lexer/tests.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-syntax/src/lexer/tests/astro.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-syntax/src/lib.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-syntax/src/tests.rs` | A | fcd78edf | 取目标 | fork 差异已含于目标 |
| `crates/winc-typeset/src/code.rs` | B | d92e169e | 取目标 | fork 差异已含于目标 |
| `crates/winc-typeset/src/inline.rs` | B | d92e169e | 取目标 | fork 差异已含于目标 |
| `crates/winc-typeset/src/raw.rs` | B | d92e169e | 取目标 | fork 差异已含于目标 |
| `crates/winc-typeset/src/tests.rs` | B | d92e169e | 取目标 | fork 差异已含于目标 |

## 保留的 fork 差异

| 编号 | 文件 | 内容 |
| --- | --- | --- |
| F12 | `crates/winc-editor/src/git.rs`、`crates/winc-editor/src/git/parse.rs` | `Entry.is_symlink` 字段与 `git status --porcelain=v2` 的 `120000` 判定；`winc-app` 的暂存块／行操作用它跳过符号链接（`app/git/commit/state.rs:477`、`commit/picks.rs:320`、`:351`） |
| F17 | `crates/winc-editor/src/test_util.rs`、各测试模块 | `test_util::quiet` 给测试启动的 `git` 加 `CREATE_NO_WINDOW`；上游改用自己的隐藏窗口写法，fork 保留该封装 |

上游删除的 7 个 fork 文件（`crates/winc-render/src/text/sequence.rs`、`sequence/tests.rs`、`crates/winc-syntax/src/lexer/{log,markdown,markup}.rs`、`crates/winc-syntax/src/lang/{data,script}.rs`）在目标版本中由新的结构实现（emoji 序列按 `winc-emoji` 处理、日志与 Markdown 语法并入新的 lexer），镜像时一并删除。

## 结果

- `cargo check --workspace --all-targets`：EXIT=0，无警告。
- `cargo fmt --all --check`：EXIT=0。
- `cargo clippy --workspace --all-targets`：EXIT=0，无警告。
- `cargo test --workspace --no-fail-fast`：51 个 suite 全 ok，2443 passed / 0 failed / 103 ignored（日志 `%TEMP%\test_02441_final.log`）。合并前的基线是 1966 passed / 0 failed（`target/baseline/test-02441.log`）；多出的用例来自同步后的 crate。
- `cargo check --target x86_64-unknown-linux-musl -p winc-app --all-targets`：通过。此前只在 Unix 编译的运行配置测试用的是旧接口（`trusted_repo`/`fingerprint()`），改为 `command_approved`/`approval()`；`show_diff_in` 与 `Changes` 的调用补参数。`crates/winc-app/src/trash.rs:158` 的 `libc::time_t` 弃用警告为既有。
- 提交 `d6579b29`。

## winc-app 调用侧修正

镜像后 `winc-app` 按上游 API 逐处对齐，均为调用侧改动，不改 fork 行为：

| 上游改动 | 调用侧修正 |
| --- | --- |
| `Git::pull(root, rebase: Option<bool>)`、`sync(root, force, rebase)` | `app/git/branch.rs` 新增 `App::pull_mode()`（读 `config.git_pull` 的 `PullMode::rebase()`），`GitPull |=` 合并分支；`app/git/commit/actions.rs` 传 `None` |
| `Git::outgoing(root, Outgoing, head, limit)`、`push_to(root, (head, remote, branch), …)` | 传 `"HEAD"`：fork 的推送面板只看当前分支 |
| `Git::status(root, cancel)`（替代 `commit_status`） | `app/git/commit/actions.rs` 改为 `git.status(root, &Cancel::default())`；fork 的部分暂存限制仍在 `app/git/commit/` 内 |
| `show_diff_in(slot, title, view, except: Option<DocumentId>)` | 四处调用传 `None` |
| `clone_repository(parent, url, dir, cancel, progress)` | 传 `&Cancel::default()` 与空进度回调 |
| `Askpass { credential_helper }` | 传 `false`：fork 没有「记住密码到系统钥匙串」 |
| `winc_editor::proxy::follow_system_proxy`、`Config.system_proxy` | 设置项 `Setting::GitSystemProxy` 与文案保留，读写 `system_proxy` |
| `State::update(path, current: &State, change)` | `winc.rs` 建字典时传 `&State::default()` |
| `Changes { repository: bool }`、`Worktree.oid` | 测试构造补字段 |
| `Renderer::set_fonts(.., FontWeights)`、`App::font_weights()` | `app/lifecycle/appearance.rs` 按上游拆出 `font_weight`/`editor_font_weight`/`terminal_font_weight`/`font_weights`；`apply_fonts` 与 `events.rs` 改用 `font_weights()` |
| `RenderWhitespace::Leading` | 补 `view/editor/glyphs.rs::whitespace_boundary`、`whitespace_shown` 与 `area/line.rs::leading_in_window`，行首空白选项生效 |
| `winc_emoji::{sequence_len, continues_sequence}` | 编辑区、终端网格与字形绘制改用该函数，`winc-app` 增加 `winc-emoji` 依赖 |
| `Session.places`、`PreviewMode`、`book_places`/`pdf_places` | `app/workspace/session.rs` 改为 `view_places_now()` + `record_places`；预览按 `place_of`/`preview_key` 读写 |
| `Sheet::row_count/row/merges`、`TableLayout.max_scroll` | 表格预览改按行读取，滚动量用 `f64` |

## i18n

- 补 42 条消息键（`config.ftl` 21、`editor.ftl` 12、`preview.ftl` 4、`git.ftl` 2、`terminal.ftl` 2、`settings.ftl` 1）。
- 新建 `crates/winc-i18n/locales/{en-US,zh-CN}/lsp.ftl`（7 条命令校验消息），`catalog.rs` 增 `"lsp"`。
- 删除已无调用的 `editor-file-is-binary`；`config-render-whitespace-invalid` 与 `config-project-unsupported-key` 取上游文案（含 `leading` 取值、`files` 段）。

## xtask

fork 的发布布局是自有部分（E03/E04 不取）：恢复 fork 的 `xtask/src/file_types.rs`（nsi/wxs/desktop 解析与断言，`nsis_types` 改为 `pub(crate)` 供 dmg 测试用），删除 `xtask/src/linux_baseline.rs` 及其模块声明（读 fork 没有的 `release/linux/baseline.env`）。`xtask/src/dmg/tests.rs` 的文件类型断言改为「安装包登记的扩展名都在 plist 里」，保留 plist 覆盖 `TEXT_EXTENSIONS` 的检查。
