# 基线缺口：fork 的独立 crate 停在上游 e7d6fefb

日期：2026-12-05。执行第 2.1 批（独立 crate 单点，11 条）时发现，本任务的分类与批次以「fork 已含 v0.1.970 的非窗口层代码」为前提，该前提不成立。

## 事实

| 项 | 数值 | 来源 |
| --- | --- | --- |
| fork 与上游的合并基点 | `e7d6fefb`（2026-11-15） | `git merge-base HEAD upstream/main` |
| `e7d6fefb..v0.1.970` 非合并提交 | 301 | `git log --no-merges --oneline e7d6fefb..v0.1.970` |
| 11-27 任务移植的提交 | 8（`b1d61512`、`d7fd618c`、`0890fa92`、`6050c459`、`6f5811fc`、`00baa285`、`38febfeb`、`d7f6831c`） | `fork-features.md` 已移植清单 |
| fork 相对 v0.1.970 的非 app crate 差异 | 346 个文件，+4 534 / −30 083 | `git diff --stat v0.1.970 HEAD -- crates ':!crates/winc-app' ':!crates/winc-i18n'` |
| 缺失的整块功能（例） | `winc-preview/src/latex.rs`（1 078 行）、`markdown/from_html.rs`（742）、`markdown/resize.rs`（312）、`winc-editor/src/tools/latex.rs`（730）、`tools/http.rs`（334）、`winc-search/src/host.rs`（669）、`text.rs`（599）、`walk.rs`（349）、`winc-config/src/project.rs`（381）、`winc-typeset/src/diagram/square.rs`（341） | 同上 |
| 上游 `v0.2.145..v0.2.441` 触碰的非 app crate 文件 | 233 | `git diff --name-only v0.2.145 upstream/main -- crates ':!crates/winc-app' ':!crates/winc-i18n'` |
| 其中 fork 与 v0.1.970 已不同的文件 | 135（58%） | 与 `git diff --name-only v0.1.970 HEAD -- crates` 取交集 |

## 第 2.1 批结果（分支 `feat/upstream-02145-port`，自 `dev` 3c0d9366）

| 提交 | 结果 | 说明 |
| --- | --- | --- |
| `7baf8e8f`（补基线） | 已移植 `db5a0c97` | 只取 `crates/winc-pty/tests/windows.rs`；v0.1.970 之前、fork 从未有过 |
| `86d81b28` | 已移植 `8fc8f4a4` | `winc-pty/tests/shells.rs`，干净落地 |
| `711ba2ff` | 已移植 `dafd368f` | `winc-pty/tests/windows.rs`，依赖上一条 |
| `81f17120` | 已移植 `95185c71` | `winc-server/tests/remote.rs`，干净落地 |
| `82e5c09a` | 已移植 `c7a2cb5d` | `conpty.rs` 3 处 hunk 按旧基线手工落地；`--test windows` 9 通过 |
| `9b2aa476` | 已移植 `ff09a053` | 干净落地 |
| `2e55950d` | 不适用 | fork 的 `winc-server` 没有流控窗口与对应测试（基线缺口） |
| `3a506cc0`、`83274621` | 未移植 | 依赖 fork 没有的 Markdown 提交链（`markdown/resize.rs` 不存在，`markdown.rs` 结构不同） |
| `c3741eb7`、`c05e858b`、`66e34f19` | 未执行 | 暂停待决 |

## 整 crate 同步探测（临时分支，已删除）

把 `upstream/main` 的全部非 app crate、`Cargo.toml`、`Cargo.lock`、`crates/winc-lsp` 取到工作区（保留 fork 的 `crates/winc-render` 并在 workspace 里加回路径依赖），`cargo check -p winc-app --all-targets`：lib 目标 169 个错误、54 个文件（集中在 `view/preview/table.rs` 20、`view/preview/markdown.rs` 18、`view/preview/markdown/viewer.rs` 13、`app/preview/markdown/laid.rs` 13、`app/preview/tables.rs` 11、`app/snapshot/table.rs` 9、`app/terminal/run.rs` 6）。上游同时把渲染器改名为 crates.io 包 `cpui-render`，新增 `cpui-icons`、`winc-emoji`，品牌改名属 E06。

## 结论

- 按 `v0.1.970..v0.2.145`、`v0.2.145..v0.2.441` 分批逐条移植的前提是 fork 基线等于 v0.1.970；实际基线是 `e7d6fefb` 加 8 个移植功能，独立 crate 落后 301 条提交、约 3 万行。
- A 类提交中约 58% 触碰的文件已在基线缺口内；小修复可以「同文件迁就」手工落地，带功能链的提交（Markdown、预览、搜索、LSP）无法单独成立。
- 整 crate 同步不是捷径：需要同时改编 fork `winc-app` 的 54 个文件以上，并引入 `cpui-render` 改名。

## 第二次探测：按「是否依赖渲染器」分组

上游 `d970d730`（2026-11-28，refactor: render with CPUI 0.1）删除了 `crates/winc-render`，把 `winc-app`、`winc-preview`、`winc-typeset` 改为依赖 crates.io 包 `cpui-render`。fork 保留自己的 `winc-render`（含 emoji 自绘改动），因此 `winc-preview`、`winc-typeset` 只能取 `d970d730^` 及更早的版本；其余 crate 不依赖渲染器，可取任意版本。

探测脚本 `%TEMP%\probe.sh`：A 组（不依赖渲染器的 crate）取目标版本，B 组（`winc-render`、`winc-preview`、`winc-typeset`）取 `d970d730^`，workspace 清单取 A 组目标版本并加回 `winc-render` 路径依赖，统计 `cargo check -p winc-app --all-targets` 的错误（lib test 目标，首轮）。

| A 组目标 | B 组目标 | 改动路径 | 错误 | 文件 | 主要分布 |
| --- | --- | --- | --- | --- | --- |
| `4b821907`（v0.2.145） | `d970d730^` | 669 | 127 | 46 | `view/preview/table.rs` 20、`app/preview/tables.rs` 11、`app/snapshot/table.rs` 9、终端 17、设置 7、Git 提交 9 |
| `upstream/main`（v0.2.441） | `d970d730^` | 737 | 142 | 56 | 同上，多出 `layout/settings.rs`、`snapshot/workspace/watch.rs`、`view/editor/glyphs.rs` |

两次探测里 A 组 crate 自身都能编译，错误全部在 `winc-app` 对 crate API 的调用侧；对照：全部非 app crate 取 v0.2.441（含 `winc-preview`／`winc-typeset`）时是 169 个错误、54 个文件，多出的部分是 `cpui-render` 类型流入 `winc-app` 造成的类型不匹配。
