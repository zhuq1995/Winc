# v0.2.145..v0.2.441 逐提交分类

生成：`git log --no-merges --reverse v0.2.145..fcd78edf`，共 298 条。路径初分：A＝不触碰 `winc-app`／`winc-i18n`；B＝触碰但不在 F 实现文件；C＝触碰 F 实现文件（tier1 正则见 `research/tier-regex.txt`）。「初判」由路径与主题推出，标注「需核对」「逐 hunk」「同文件迁就」的条目在移植前逐条读 diff；F01–F21 的文件归属见 `fork-features.md`。

路径初分合计：A 40 / B 108 / C 150；feat 95 条（A 10 / B 14 / C 71）。

## 初判汇总

| 初判 | 数量 |
| --- | --- |
| 逐 hunk | 126 |
| 同文件迁就 | 107 |
| 可移植 | 39 |
| 排除 | 6 |
| 暂缓 | 5 |
| 不取 | 3 |
| 已决：不取（品牌，用户决定） | 2 |
| 按 F18 | 2 |
| 已决：不取（F20 待决登记；ARM64 客户端） | 1 |
| 已决：不取（F20 待决登记；静态 CRT） | 1 |
| 已决：不取（F20 待决登记；签名密钥环境） | 1 |
| 已决：不取（F20 待决登记；静态 CRT 含 .cargo/config.toml） | 1 |
| 已决：不取（F20 待决登记；appcast） | 1 |
| 已决：不取（关闭入口走 F06／F07） | 1 |
| 拆分 | 1 |
| ci.yml 不取（E01） | 1 |

## 逐提交

| # | sha | 类 | 初判 | feat | 主题 | 文件数 | crate（×文件数） | 触碰的 F 文件 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `98710198` | B | 同文件迁就 | ✓ | feat: add numeric and Chinese slash command shortcuts | 5 | winc-app×3 winc-preview×2 |  |
| 2 | `276f5739` | B | 同文件迁就 |  | docs: match the slash command comments to the triggers and aliases | 2 | winc-app winc-preview |  |
| 3 | `52ab2ae9` | C | 逐 hunk | ✓ | feat: add shortcut and filters to Copy as Prompt | 27 | winc-app×20 winc-config×3 winc-i18n×4 | app.rs, app/input/context_menu.rs, app/input/context_menu/menus.rs, app/input/context_menu/run.rs, app/workspace/copy_prompt.rs, layout/settings.rs, layout/settings/pages.rs |
| 4 | `b8cdc2de` | C | 逐 hunk |  | fix: align prompt copy result visibility | 2 | winc-app×2 | app/workspace/copy_prompt.rs |
| 5 | `105bd3ec` | A | 可移植 |  | test: cover prompt filters in complete settings fixture | 1 | winc-config |  |
| 6 | `2bafa66f` | C | 逐 hunk |  | test: fix Copy as Prompt CI regressions | 3 | winc-app×3 | layout/settings.rs, layout/settings/control_kind.rs |
| 7 | `c6d989a5` | C | 逐 hunk |  | refactor: reuse workspace ignore rules when copying folders as prompts | 24 | winc-app×11 winc-config×3 winc-editor×6 winc-i18n×4 | app/input/context_menu/run.rs, app/workspace/copy_prompt.rs, layout/settings.rs, layout/settings/control_kind.rs, layout/settings/pages.rs |
| 8 | `f340b6d7` | B | 同文件迁就 |  | fix: use current notice API in prompt copy test | 1 | winc-app |  |
| 9 | `2500985e` | A | 可移植 | ✓ | feat: add the language server client crate | 17 | Cargo.lock Cargo.toml winc-lsp×15 |  |
| 10 | `5e854f5e` | A | 可移植 | ✓ | feat: sync editor documents and diagnostics with language servers | 16 | Cargo.lock winc-editor×14 xtask |  |
| 11 | `269f6720` | A | 可移植 | ✓ | feat: configure language server commands | 3 | winc-config×3 |  |
| 12 | `459c1ca5` | B | 同文件迁就 | ✓ | feat: open files from SSH terminal | 22 | winc-app×5 winc-pty×17 |  |
| 13 | `77d28e1f` | A | 可移植 | ✓ | feat: remember language server choices per project | 2 | winc-config×2 |  |
| 14 | `e5a577a3` | A | 已决：不取（品牌，用户决定） |  | docs: introduce CPUI, the name and sponsorship in the README | 2 | README.md README.zh-CN.md |  |
| 15 | `d9b2f6bb` | A | 可移植 | ✓ | feat: expose the language server process id | 2 | winc-lsp×2 |  |
| 16 | `55ce1b69` | B | 同文件迁就 |  | refactor: share the curly underline drawing | 2 | winc-app×2 |  |
| 17 | `bfdf06f1` | C | 逐 hunk | ✓ | feat: manage language server sessions in the app | 33 | Cargo.lock winc-app×28 winc-i18n×3 xtask | app.rs, app/input/context_menu.rs, app/input/context_menu/labels.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs, app/lifecycle/closing.rs, app/lifecycle/events.rs, app/lifecycle/startup.rs, app/lifecycle/window.rs, app/workspace/background_save.rs, app/workspace/files.rs, app/workspace/global.rs, app/workspace/loading.rs, app/workspace/watch.rs, view/workspace/panel.rs, winc.rs |
| 18 | `45aaf4fd` | C | 逐 hunk | ✓ | feat: offer language servers with a memory estimate | 11 | winc-app×9 winc-i18n×2 | app/input/context_menu.rs, app/input/mouse/target.rs, app/lifecycle/notice.rs, winc.rs |
| 19 | `664781db` | C | 逐 hunk | ✓ | feat: draw and navigate language server diagnostics | 26 | winc-app×24 winc-i18n×2 | app.rs, app/input/mouse.rs, app/input/mouse/click.rs, app/input/mouse/drag.rs, app/input/mouse/target.rs, app/lifecycle/events.rs, app/lifecycle/window.rs, app/scroll/wheel.rs, view/workspace/panel.rs |
| 20 | `b8c23afe` | C | 逐 hunk | ✓ | feat: list language server problems | 8 | winc-app×6 winc-i18n×2 | app/input/context_menu.rs, app/input/context_menu/labels.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs |
| 21 | `cce8a252` | C | 逐 hunk | ✓ | feat: add a language services settings page | 13 | winc-app×9 winc-i18n×4 | layout/settings.rs, layout/settings/controls.rs, layout/settings/pages.rs |
| 22 | `3656f37d` | B | 同文件迁就 |  | test: cover language servers with a fake server and snapshots | 2 | winc-app×2 |  |
| 23 | `c12e1df0` | A | 可移植 | ✓ | feat: support interactive language server requests | 8 | winc-lsp×8 |  |
| 24 | `060b79c2` | B | 同文件迁就 |  | refactor: move input method handling into its own module | 2 | winc-app×2 |  |
| 25 | `f0758090` | C | 逐 hunk | ✓ | feat: apply language server edits, code actions and formatting | 29 | winc-app×26 winc-editor winc-i18n×2 | app/editor/format.rs, app/input/context_menu.rs, app/input/context_menu/labels.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs, app/input/mouse/click.rs, app/lifecycle/events.rs |
| 26 | `384aa212` | C | 逐 hunk | ✓ | feat: navigate language server definitions and references | 8 | winc-app×8 | app/workspace/search_dialog.rs |
| 27 | `87d62f2f` | C | 逐 hunk | ✓ | feat: show language server hover and signature help | 19 | winc-app×17 winc-i18n×2 | app/input/mouse/click.rs, app/lifecycle/window.rs, app/scroll/wheel.rs |
| 28 | `59b0c8ed` | B | 同文件迁就 | ✓ | feat: complete code from language servers | 16 | winc-app×14 winc-i18n×2 |  |
| 29 | `4e603c95` | C | 逐 hunk | ✓ | feat: rename symbols with language servers | 24 | winc-app×22 winc-i18n×2 | app/input/context_menu.rs, app/input/context_menu/run.rs, app/input/mouse/click.rs |
| 30 | `866b6e0c` | B | 同文件迁就 | ✓ | feat: highlight code with language server semantic tokens | 7 | winc-app×7 |  |
| 31 | `f01098d9` | C | 逐 hunk | ✓ | feat: use language server document symbols | 8 | winc-app×8 | app/workspace/outline.rs |
| 32 | `36722b8b` | B | 同文件迁就 | ✓ | feat: place the language server offer buttons on both sides | 1 | winc-app |  |
| 33 | `a7e6655b` | B | 同文件迁就 | ✓ | feat: reopen the language server offer from the status bar | 4 | winc-app×4 |  |
| 34 | `5a00e204` | C | 逐 hunk | ✓ | feat: add a setting to start language servers automatically | 11 | winc-app×6 winc-config×3 winc-i18n×2 | layout/settings.rs, layout/settings/pages.rs |
| 35 | `c4e690c6` | C | 逐 hunk | ✓ | feat: add language services to the optional modules | 25 | winc-app×20 winc-config×3 winc-i18n×2 | app/workspace/session.rs, layout/settings.rs, layout/settings/pages.rs |
| 36 | `e00a29f1` | B | 同文件迁就 |  | fix: skip hint diagnostics in problem navigation | 2 | winc-app×2 |  |
| 37 | `cf3d9fc8` | B | 同文件迁就 | ✓ | feat: name the language server in progress labels | 4 | winc-app×2 winc-i18n×2 |  |
| 38 | `07d37a92` | A | 可移植 |  | perf: read the JSON-RPC envelope in the validation pass | 4 | winc-lsp×4 |  |
| 39 | `0beb1370` | B | 同文件迁就 |  | perf: reuse the semantic highlight merge buffer across rows | 4 | winc-app×4 |  |
| 40 | `dff918a8` | A | 可移植 |  | perf: convert the insertion position once per incremental edit | 2 | winc-editor×2 |  |
| 41 | `b36e482f` | B | 同文件迁就 |  | perf: keep raw semantic tokens only for delta bases | 1 | winc-app |  |
| 42 | `d724dc9b` | A | 可移植 |  | perf: stop polling idle language server processes | 7 | Cargo.lock winc-lsp×6 |  |
| 43 | `2bc55b70` | B | 同文件迁就 |  | fix: render markdown in language server hovers | 5 | winc-app×5 |  |
| 44 | `16eac553` | B | 同文件迁就 |  | fix: keep line breaks in problem hints | 2 | winc-app×2 |  |
| 45 | `21584c91` | B | 同文件迁就 |  | fix: show completion label details beside the label | 3 | winc-app winc-lsp×2 |  |
| 46 | `94f78e74` | B | 同文件迁就 | ✓ | feat: return to the source tab when closing a Markdown link target | 6 | winc-app×2 winc-editor×4 |  |
| 47 | `ab0c8e7e` | C | 逐 hunk |  | refactor: keep Copy as Prompt out of the command palette | 4 | winc-app×4 | app/workspace/copy_prompt.rs |
| 48 | `f205615a` | B | 同文件迁就 |  | fix: give language services their own settings icon | 3 | winc-app×3 |  |
| 49 | `651ba850` | C | 排除（fork 无 drafts.yml）；CONTRIBUTING.md、pull_request_template.md hunk 可移植（文档） |  | ci: keep pull requests without a linked issue or signed CLA as drafts | 3 | .github×3 | .github/workflows/drafts.yml |
| 50 | `cfb90128` | C | 排除（fork 无 drafts.yml） |  | ci: change draft state with a personal access token in the drafts workflow | 1 | .github | .github/workflows/drafts.yml |
| 51 | `4957a68d` | B | 同文件迁就 |  | fix: build language server test helpers only on unix | 2 | winc-app×2 |  |
| 52 | `ad119102` | B | 同文件迁就 |  | fix: hide the language server status before any server lookup | 1 | winc-app |  |
| 53 | `df6455ec` | C | 排除（fork 无 drafts.yml） |  | ci: use a classic token to change draft state | 1 | .github | .github/workflows/drafts.yml |
| 54 | `47b83ae6` | C | 逐 hunk |  | refactor: move SSH terminal open requests into their own module | 10 | winc-app×6 winc-pty×4 | app/terminal.rs |
| 55 | `1a981c70` | B | 同文件迁就 | ✓ | feat: indent the symbols listed by go to symbol | 5 | winc-app×4 winc-editor |  |
| 56 | `b6898bcc` | C | 逐 hunk | ✓ | feat: show leading whitespace only | 14 | winc-app×7 winc-config×3 winc-i18n×4 | layout/settings/choices.rs |
| 57 | `6e0003f9` | C | 逐 hunk | ✓ | feat: choose which brackets and quotes are paired | 20 | winc-app×9 winc-config×5 winc-editor×4 winc-i18n×2 | layout/settings.rs, layout/settings/choices.rs, layout/settings/pages.rs |
| 58 | `daad5aae` | B | 同文件迁就 |  | fix: treat an emptied untitled draft as unchanged | 3 | winc-app winc-editor×2 |  |
| 59 | `91338b41` | C | 逐 hunk |  | fix: back up unsaved changes when switching folders | 4 | winc-app×4 | app/lifecycle/backup.rs, app/lifecycle/closing.rs, app/workspace/session.rs |
| 60 | `1c8f34b7` | C | 逐 hunk | ✓ | feat: open the emoji palette with Control-Command-Space | 7 | winc-app×5 winc-i18n×2 | app.rs, app/lifecycle/events.rs |
| 61 | `58c156fe` | C | 逐 hunk | ✓ | feat: copy changes between files in the comparison view | 19 | winc-app×16 winc-editor winc-i18n×2 | app/input/context_menu.rs, app/input/context_menu/present.rs, app/workspace/compare.rs, view/workspace/panel.rs |
| 62 | `d4d0353d` | C | 逐 hunk | ✓ | feat: show commit details when hovering the inline blame | 9 | winc-app×9 | app.rs, app/input/mouse/click.rs, app/input/mouse/target.rs, view/workspace/panel.rs |
| 63 | `b8409c30` | C | 逐 hunk | ✓ | feat: collapse everything in the Git panel at once | 11 | winc-app×11 | app.rs, app/git/commit/menu.rs, app/git/commit/others.rs, app/git/commit/parts.rs, app/git/commit/press.rs, view/workspace/panel.rs |
| 64 | `41cfd45f` | C | 逐 hunk | ✓ | feat: filter the Git log by local or remote branches | 13 | winc-app×9 winc-editor×2 winc-i18n×2 | app/git/branch/picker.rs, app/git/branch/picker/tests.rs, crates/winc-i18n/locales/en-US/git.ftl, crates/winc-i18n/locales/zh-CN/git.ftl |
| 65 | `a2de1149` | C | 逐 hunk | ✓ | feat: hide the commit details pane in the Git log | 13 | winc-app×9 winc-config×2 winc-i18n×2 | app.rs, crates/winc-i18n/locales/en-US/git.ftl, crates/winc-i18n/locales/zh-CN/git.ftl |
| 66 | `d62b2568` | C | 逐 hunk | ✓ | feat: load more history to reach an unloaded parent or graph line | 9 | winc-app×7 winc-i18n×2 | crates/winc-i18n/locales/en-US/git.ftl, crates/winc-i18n/locales/zh-CN/git.ftl |
| 67 | `7364a6f0` | C | 逐 hunk | ✓ | feat: list child commits in the commit details | 6 | winc-app×4 winc-i18n×2 | crates/winc-i18n/locales/en-US/git.ftl, crates/winc-i18n/locales/zh-CN/git.ftl |
| 68 | `b54f5000` | C | 暂缓（依赖窗口结构：新窗口打开） ⚠window | ✓ | feat: open a file or folder in a new window from the file tree | 10 | winc-app×8 winc-i18n×2 | app/input/context_menu.rs, app/input/context_menu/menus.rs, app/input/context_menu/run.rs, app/input/context_menu/tests.rs, app/snapshot/windows.rs, app/workspace/files.rs, app/workspace/session.rs, winc.rs |
| 69 | `d9973674` | C | 逐 hunk | ✓ | feat: compare a file with a branch or tag | 19 | winc-app×13 winc-i18n×6 | app/git/branch/picker.rs, app/input/context_menu.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs, app/workspace/picker.rs, crates/winc-i18n/locales/en-US/git.ftl, crates/winc-i18n/locales/zh-CN/git.ftl |
| 70 | `402bc9fc` | C | 逐 hunk |  | fix: keep terminal focus when toggling the sidebar | 3 | winc-app×3 | app/workspace/tree.rs |
| 71 | `3ea656c4` | C | 逐 hunk |  | refactor: keep the terminal dock state in its own struct | 32 | winc-app×32 | app/input/context_menu/present.rs, app/input/mouse/click.rs, app/input/mouse/drag.rs, app/lifecycle/events.rs, app/lifecycle/window.rs, app/terminal.rs, app/workspace/search_dialog.rs, view/workspace/panel.rs |
| 72 | `c4f603a2` | C | 逐 hunk | ✓ | feat: show terminals in the bottom and right docks at the same time | 48 | winc-app×44 winc-i18n×4 | app.rs, app/input/context_menu.rs, app/input/context_menu/labels.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs, app/input/mouse/click.rs, app/input/mouse/drag.rs, app/input/mouse/target.rs, app/lifecycle/events.rs, app/lifecycle/window.rs, app/scroll/target.rs, app/scroll/wheel.rs, app/terminal.rs, app/workspace/file_drop.rs, app/workspace/search_dialog.rs, app/workspace/tree_drag.rs, layout.rs, view/workspace/panel.rs |
| 73 | `f2e85d18` | C | 逐 hunk | ✓ | feat: restore which dock each terminal belongs to | 7 | winc-app×3 winc-config×4 | app/lifecycle/backup/tests.rs |
| 74 | `8f190166` | B | 同文件迁就 |  | fix: keep the terminal content in view while the terminal resizes | 9 | winc-app×4 winc-pty×5 |  |
| 75 | `3de0b050` | B | 同文件迁就 |  | fix: keep terminal rows when its panel opens again | 4 | winc-app×4 |  |
| 76 | `a44dcadf` | B | 同文件迁就 |  | fix: harden the language server client and its process control | 16 | Cargo.lock winc-app×2 winc-lsp×13 |  |
| 77 | `d3993c7e` | C | 逐 hunk |  | fix: make language server edits correct and cheap to draw | 21 | winc-app×18 winc-editor×3 | app/input/mouse/target.rs, view/workspace/panel.rs |
| 78 | `1107136e` | C | 逐 hunk |  | fix: ask before starting language servers and follow conventions | 42 | winc-app×27 winc-config×4 winc-editor×3 winc-i18n×6 winc-lsp xtask | app/input/context_menu.rs, app/input/context_menu/labels.rs, app/workspace/outline.rs, layout/settings.rs, layout/settings/pages.rs |
| 79 | `5d1dc8ee` | C | 逐 hunk | ✓ | feat: list language servers by language in settings | 27 | winc-app×17 winc-editor×3 winc-i18n×4 winc-lsp×3 | app/input/context_menu.rs, app/input/context_menu/labels.rs, app/input/context_menu/menus.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs, app/lifecycle/window.rs, layout/settings.rs, layout/settings/controls.rs, layout/settings/pages.rs |
| 80 | `1774cc9c` | C | 逐 hunk |  | fix: polish the language server interface | 29 | winc-app×27 winc-i18n×2 | app/input/context_menu/present.rs, view/workspace/panel.rs |
| 81 | `d4ec0674` | C | 逐 hunk |  | fix: apply vim configuration and history on startup | 5 | winc-app×5 | app/lifecycle/startup.rs, lib.rs, winc.rs |
| 82 | `630484be` | B | 同文件迁就 |  | fix: choose one language server root per workspace | 5 | winc-app×2 winc-lsp×3 |  |
| 83 | `c4ac2ba0` | C | 暂缓（依赖窗口结构：跨窗口共享语言服务器） |  | fix: share language servers across windows | 17 | winc-app×15 winc-i18n×2 | app/lifecycle/closing.rs, winc.rs, winc/tests.rs |
| 84 | `54717e6c` | C | 按 F18 核对（cla.yml、release-tag.yml、release.yml） |  | ci: run the cla and release workflows only in the main repository | 3 | .github×3 | .github/workflows/cla.yml, .github/workflows/release-tag.yml, .github/workflows/release.yml |
| 85 | `465b1be5` | C | 逐 hunk |  | fix: remember language server consent per project | 20 | winc-app×15 winc-config winc-i18n×4 | app/input/context_menu.rs, app/input/context_menu/labels.rs, app/input/mouse/target.rs, app/lifecycle/notice.rs, app/lifecycle/notice/stack.rs, app/lifecycle/notice/stack/tests.rs, layout/settings.rs |
| 86 | `c0b3a977` | C | 逐 hunk | ✓ | feat: add Arch Linux ARM (aarch64) packaging and repository support | 9 | .github README.md release×7 | .github/workflows/release-linux.yml |
| 87 | `f710085c` | C | 已决：不取（F20 待决登记；ARM64 客户端） | ✓ | feat: add Windows ARM64 (aarch64) client build and packaging support | 18 | .github×2 README.md README.zh-CN.md winc-app×2 release×10 xtask×2 | .github/workflows/release-windows.yml, .github/workflows/release.yml, release/windows/conpty.ps1, release/windows/installer.wxs, release/windows/package.ps1, release/windows/sign.ps1, release/windows/verify.ps1, release/windows/winget.sh |
| 88 | `ec64fb67` | C | 逐 hunk ⚠window | ✓ | feat: adapt outer island corners to system window corner radius | 8 | winc-app×8 | app/lifecycle/events.rs, app/lifecycle/title_bar.rs, app/lifecycle/window.rs |
| 89 | `b9210c34` | A | 可移植 | ✓ | feat: highlight Nix attribute set keys as properties | 5 | winc-syntax×5 |  |
| 90 | `a2e301e9` | C | 逐 hunk | ✓ | feat: refine how language server results are shown and edited | 97 | winc-app×75 winc-core×4 winc-editor×9 winc-i18n×2 winc-lsp×7 | app.rs, app/input/context_menu.rs, app/input/context_menu/checks.rs, app/input/context_menu/labels.rs, app/input/context_menu/popup.rs, app/input/context_menu/present.rs, app/input/mouse.rs, app/input/mouse/click.rs, app/input/mouse/drag.rs, app/input/mouse/target.rs, app/lifecycle/closing.rs, app/lifecycle/events.rs, app/lifecycle/notice.rs, app/lifecycle/window.rs, app/scroll/wheel.rs, app/workspace/files.rs, layout.rs |
| 91 | `9c533a36` | A | 可移植 | ✓ | feat: report file changes to language servers | 9 | Cargo.lock Cargo.toml winc-lsp×7 |  |
| 92 | `aad71f1a` | A | 可移植 |  | fix: align Nix highlighting rules with the Nix lexer | 4 | winc-syntax×4 |  |
| 93 | `56d23add` | C | 逐 hunk | ✓ | feat: add editor line-height setting | 14 | winc-app×7 winc-config×3 winc-i18n×4 | app/snapshot/windows.rs, layout/settings.rs, layout/settings/pages.rs, theme.rs |
| 94 | `af29bb99` | B | 同文件迁就 |  | fix: paste into the terminal find field | 2 | winc-app×2 |  |
| 95 | `cbd28900` | A | 可移植（文档） |  | docs: document Windows workspace test commands | 3 | .github README.md README.zh-CN.md |  |
| 96 | `add2d12c` | B | 同文件迁就 |  | fix: keep new paragraphs separate at Markdown preview block boundaries | 11 | winc-app×7 winc-core×2 winc-preview×2 |  |
| 97 | `d890954d` | B | 同文件迁就 |  | fix: preserve editor shortcuts when binding terminal keys | 5 | winc-app×5 |  |
| 98 | `0b7691d4` | B | 同文件迁就 |  | fix: honor double shift in the terminal | 2 | winc-app×2 |  |
| 99 | `4480c357` | C | 已决：不取（F20 待决登记；静态 CRT） |  | build: link the Windows release runtime statically | 1 | .github | .github/workflows/release-windows.yml |
| 100 | `2db8198c` | C | 逐 hunk | ✓ | feat: add git clone to the start page | 3 | winc-app×3 | app/workspace/session.rs |
| 101 | `bcbfea70` | C | 逐 hunk | ✓ | feat: open files and folders with the default app | 6 | winc-app×6 | app/input/context_menu.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs, app/workspace/files.rs |
| 102 | `5e1e9afa` | B | 同文件迁就 |  | test: fix language server tests on Linux and Windows | 3 | winc-app×2 winc-editor |  |
| 103 | `f096aa5e` | C | 逐 hunk | ✓ | feat: collapse and expand all files in combined diffs | 7 | winc-app×5 winc-i18n×2 | view/workspace/panel.rs, crates/winc-i18n/locales/en-US/git.ftl, crates/winc-i18n/locales/zh-CN/git.ftl |
| 104 | `018cacf5` | B | 同文件迁就 | ✓ | feat: switch the preview mode with shortcuts | 10 | winc-app×8 winc-i18n×2 |  |
| 105 | `b156404c` | B | 同文件迁就 |  | fix: wrap the cells of wide Markdown tables | 9 | winc-app×2 winc-typeset×7 |  |
| 106 | `9dd4055d` | B | 同文件迁就 |  | fix: keep the Vim caret at the start of table cells in the preview | 5 | winc-app×2 winc-typeset×3 |  |
| 107 | `1119653c` | B | 同文件迁就 |  | fix: flash Vim yanks in the Markdown preview | 2 | winc-app×2 |  |
| 108 | `9987c544` | B | 同文件迁就 |  | fix: keep the preview scroll when clicking a task checkbox | 3 | winc-app×3 |  |
| 109 | `64699967` | C | 逐 hunk | ✓ | feat: copy the text or URL of a link from the Markdown preview | 18 | winc-app×10 winc-i18n×2 winc-typeset×6 | app/input/context_menu.rs, app/input/context_menu/menus.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs, app/input/context_menu/tests.rs |
| 110 | `f82e6597` | A | 可移植 | ✓ | feat: add MATLAB syntax highlighting | 6 | winc-syntax×6 |  |
| 111 | `b9aaa234` | C | 逐 hunk | ✓ | feat: open repository logs from the file tree | 7 | winc-app×7 | app/input/context_menu/present.rs, app/input/context_menu/run.rs |
| 112 | `b34a24eb` | C | 暂缓（依赖窗口结构：Reload Window） ⚠window | ✓ | feat: add a Reload Window command to the command palette | 19 | winc-app×15 winc-i18n×4 | app/lifecycle/events.rs, app/lifecycle/startup.rs, app/lifecycle/window.rs, app/snapshot/windows.rs, app/workspace/background_save.rs, app/workspace/files.rs, winc.rs, crates/winc-i18n/locales/en-US/workspace.ftl, crates/winc-i18n/locales/zh-CN/workspace.ftl |
| 113 | `cfee2622` | B | 同文件迁就 |  | fix: bind the preview modes to Shift+Alt on Windows and Linux | 3 | winc-app×3 |  |
| 114 | `41ba3e73` | A | 可移植 |  | fix: keep wrapped Markdown table columns readable | 2 | winc-typeset×2 |  |
| 115 | `979ba9f1` | C | 逐 hunk |  | refactor: keep the text of a preview link with its hit area | 12 | winc-app×12 | app/input/context_menu.rs |
| 116 | `2be80f6d` | A | 可移植 |  | fix: find silent commands that start late in the terminal | 2 | winc-pty×2 |  |
| 117 | `22be113b` | B | 同文件迁就 |  | fix: keep wrapping selections when auto pairing is off | 7 | winc-app winc-config winc-editor×2 winc-i18n×3 |  |
| 118 | `c26d6abd` | B | 同文件迁就 |  | test: compare only fully covered pixels of the name bubble's pointer | 1 | winc-app |  |
| 119 | `c7146d35` | A | 可移植 |  | fix: leave MATLAB loop variables i and j uncolored | 4 | winc-syntax×4 |  |
| 120 | `e1560a60` | C | 逐 hunk | ✓ | feat: add file tree entries to the local Git exclude file | 12 | winc-app×6 winc-editor×2 winc-i18n×4 | app/git/commit/ignore.rs, app/input/context_menu.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs, crates/winc-i18n/locales/en-US/git.ftl, crates/winc-i18n/locales/zh-CN/git.ftl |
| 121 | `770d9548` | B | 同文件迁就 |  | test: start caret animations in a single frame | 2 | winc-app×2 |  |
| 122 | `389a63be` | C | 已决：不取（F20 待决登记；签名密钥环境） |  | ci: keep signing keys and the drafts token in environments | 6 | .github×5 release | .github/workflows/drafts.yml, .github/workflows/release-arch-repo.yml, .github/workflows/release-linux.yml, .github/workflows/release-macos.yml, .github/workflows/release-windows.yml |
| 123 | `b4a7d62f` | C | 逐 hunk | ✓ | feat: let users close tabs with a double-click | 13 | winc-app×8 winc-config×3 winc-i18n×2 | app/input/mouse/click.rs, app/lifecycle/startup.rs, app/workspace/tab_drag.rs, layout/settings.rs, layout/settings/pages.rs |
| 124 | `8657e11d` | C | 逐 hunk | ✓ | feat: make italic code comments configurable | 12 | winc-app×7 winc-config×3 winc-i18n×2 | layout/settings.rs, layout/settings/pages.rs |
| 125 | `0a049bf1` | C | 逐 hunk | ✓ | feat: remember syntax languages by unknown extension | 8 | winc-app×5 winc-config×2 winc-editor | app/workspace/loading.rs, app/workspace/session.rs, lib.rs |
| 126 | `a72d3ad6` | B | 同文件迁就 | ✓ | feat: refer to regex groups with \1 in replacements | 6 | winc-app winc-editor×3 winc-search×2 |  |
| 127 | `287a9059` | B | 同文件迁就 |  | fix: search as soon as input method text is committed in the search dialog | 3 | winc-app×3 |  |
| 128 | `12ed85d6` | A | 可移植 |  | docs: document regex replacement templates | 2 | winc-editor winc-search |  |
| 129 | `0e1e031d` | C | 逐 hunk |  | refactor: keep the copy commands after the difference navigation | 5 | winc-app×5 | app/input/context_menu.rs |
| 130 | `66011dd6` | C | 逐 hunk |  | fix: copy changes between compared files safely | 8 | winc-app×5 winc-editor winc-i18n×2 | app/workspace/compare.rs |
| 131 | `82300358` | B | 同文件迁就 |  | perf: limit syntax lookup to associated file extensions | 2 | winc-app×2 |  |
| 132 | `550b5efa` | C | 逐 hunk |  | fix: compare with exact branch refs and simplify Git log helpers | 25 | winc-app×23 winc-i18n×2 | app/git/branch/picker.rs, app/input/context_menu/menus.rs, app/input/context_menu/present.rs, app/input/context_menu/tests.rs, app/input/mouse/click.rs, crates/winc-i18n/locales/en-US/git.ftl, crates/winc-i18n/locales/zh-CN/git.ftl |
| 133 | `8b0a9330` | C | 逐 hunk |  | refactor: keep the input bar's purpose with the input bars | 2 | winc-app×2 | app.rs |
| 134 | `db4a5299` | C | 逐 hunk |  | refactor: move Hover into its own module | 2 | winc-app×2 | app.rs |
| 135 | `41a6bb47` | B | 同文件迁就 |  | refactor: move file diffs out of the Git log module | 3 | winc-app×3 |  |
| 136 | `5005adf4` | C | 逐 hunk |  | fix: keep terminals on their side when the default position changes | 12 | winc-app×7 winc-config×5 | app/input/context_menu/present.rs |
| 137 | `275864d8` | A | 可移植 |  | fix: preserve multibyte encodings at sampling boundaries | 1 | winc-search |  |
| 138 | `ed3a0b96` | B | 同文件迁就 | ✓ | feat: show the current path in the SSH folder picker | 3 | winc-app×3 |  |
| 139 | `42330f71` | B | 同文件迁就 |  | fix: show line counts for untracked files in the commit view | 7 | winc-app×4 winc-editor×3 |  |
| 140 | `915edbd4` | C | 逐 hunk | ✓ | feat: add bracket pair guides | 36 | winc-app×20 winc-config×4 winc-editor×3 winc-i18n×6 winc-syntax×3 | app/input/context_menu.rs, app/input/context_menu/checks.rs, app/input/context_menu/menus.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs, app/lifecycle/startup.rs, app/workspace/files.rs, layout/settings.rs, layout/settings/choices.rs, layout/settings/pages.rs |
| 141 | `041b7bbc` | B | 同文件迁就 |  | fix: compact folded file headers in combined diffs | 5 | winc-app×5 |  |
| 142 | `128d6add` | B | 同文件迁就 |  | perf: show commit diff totals while file diffs load | 3 | winc-app×3 |  |
| 143 | `0553bef9` | B | 同文件迁就 |  | refactor: keep combined diff totals with their source | 3 | winc-app×3 |  |
| 144 | `9fd911e1` | B | 同文件迁就 |  | refactor: preserve independent combined toolbar changes | 2 | winc-app×2 |  |
| 145 | `633d3e3d` | C | 逐 hunk | ✓ | feat: expand the focused split and shrink the others | 29 | winc-app×22 winc-config×2 winc-editor×3 winc-i18n×2 | app.rs, app/input/context_menu/present.rs, app/input/mouse.rs, app/input/mouse/click.rs, app/lifecycle/backup.rs, app/lifecycle/backup/tests.rs, app/lifecycle/startup.rs, app/workspace/panes.rs, app/workspace/panes/expand.rs, app/workspace/panes/tests.rs, app/workspace/tab_drag.rs |
| 146 | `e29eed79` | C | 不取整条；按需取被移植功能的测试调整 |  | test: trim duplicate tests and remove timing and folder races | 69 | winc-app×68 winc-preview | app/snapshot/windows.rs |
| 147 | `bd9feeaa` | C | 逐 hunk | ✓ | feat: show the Git view when a folder becomes a repository | 5 | winc-app×3 winc-editor×2 | app/workspace/files.rs |
| 148 | `b4b194b8` | A | 可移植 |  | docs: describe where focus goes when a link target tab closes | 1 | winc-editor |  |
| 149 | `4bb8f441` | C | 逐 hunk |  | fix: leave the repository when its .git is deleted | 4 | winc-app×3 winc-editor | app/workspace/files.rs |
| 150 | `69a29b37` | A | 可移植 |  | refactor: move edit log queries next to the edit log | 2 | winc-editor×2 |  |
| 151 | `7ca5817a` | C | 逐 hunk |  | fix: keep bracket pair guides linear and focused | 22 | winc-app×8 winc-config×3 winc-editor×2 winc-i18n×6 winc-syntax×3 | app/lifecycle/startup.rs, app/workspace/files.rs |
| 152 | `b1b9c765` | C | 逐 hunk | ✓ | feat: delete custom themes from appearance settings | 11 | winc-app×7 winc-i18n×4 | app.rs, app/input/context_menu.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs, app/lifecycle/events.rs |
| 153 | `53fcff7e` | B | 同文件迁就 |  | fix: indent the symbol icons with their names | 3 | winc-app×2 winc-editor |  |
| 154 | `4eab7062` | B | 同文件迁就 |  | fix: validate .git directory and gitdir file during discovery | 5 | winc-app winc-editor×4 |  |
| 155 | `f7f71047` | B | 同文件迁就 |  | fix: check repositories in one batch without reading .git files | 4 | winc-app winc-editor×3 |  |
| 156 | `af4dad34` | C | 逐 hunk | ✓ | feat: import VS Code color themes from appearance settings | 24 | Cargo.lock winc-app×21 winc-i18n×2 | app.rs, app/input/context_menu.rs, app/input/context_menu/labels.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs, app/lifecycle/events.rs, app/workspace/files.rs, layout/settings.rs, layout/settings/pages.rs, theme.rs |
| 157 | `1cd64539` | B | 同文件迁就 |  | test: cover keyboard navigation through the theme import action | 1 | winc-app |  |
| 158 | `57ad004c` | C | 逐 hunk |  | fix: keep the import preview read-only and label theme files | 7 | winc-app×5 winc-i18n×2 | app/workspace/files.rs, layout/settings.rs, layout/settings/controls.rs |
| 159 | `1ed7332f` | B | 同文件迁就 |  | fix: keep the first diff change below the pinned sticky headers | 4 | winc-app×4 |  |
| 160 | `a714d8cd` | C | 逐 hunk |  | fix: fit the SSH connect button to its progress text | 7 | winc-app×7 | layout/dialog.rs, layout/tests.rs |
| 161 | `ef9ed20e` | C | 逐 hunk |  | refactor: keep theme controls and file picker types with their owners | 6 | winc-app×6 | app/workspace/files.rs, app/workspace/files/pick.rs, layout/settings.rs, layout/settings/controls.rs |
| 162 | `ffa8fc5b` | B | 同文件迁就 |  | docs: state the basis of the diff jump margin | 1 | winc-app |  |
| 163 | `61b7a946` | C | 逐 hunk |  | refactor: share the dialog button width and test the connect button | 9 | winc-app×9 | layout/dialog.rs, theme.rs |
| 164 | `f5727da9` | C | 逐 hunk ⚠window |  | fix: read window corner radii from the system | 10 | winc-app×10 | app/lifecycle/corners.rs, app/lifecycle/events.rs, app/lifecycle/window.rs |
| 165 | `05694f51` | B | 同文件迁就 |  | refactor: keep the diff sticky scroll code and tests in their own modules | 4 | winc-app×4 |  |
| 166 | `49a41d2a` | A | 可移植 |  | test: cover the Nix names, paths, numbers and escapes | 1 | winc-syntax |  |
| 167 | `b3b0c494` | A | 可移植 |  | refactor: match Nix attribute names with one rule | 3 | winc-syntax×3 |  |
| 168 | `0088bd6d` | B | 同文件迁就 |  | test: speed up slow timeout, fuzz, and serial remote tests | 17 | winc-app×5 winc-editor×7 winc-lsp×2 winc-search winc-server winc-vim |  |
| 169 | `ce5156e3` | B | 同文件迁就 |  | fix: copy from the terminal find field with the terminal copy key | 3 | winc-app×3 |  |
| 170 | `02eb8dcb` | B | 同文件迁就 |  | fix: keep Markdown preview paragraphs apart from the next block | 12 | winc-app×8 winc-core×2 winc-preview×2 |  |
| 171 | `801a5d36` | C | 不取整条；按需取被移植功能的测试调整 |  | test: remove low-value presentation tests in winc-app | 224 | winc-app×224 | app/git/branch/picker/tests.rs, app/git/branch/tests.rs, app/git/worktree/tests.rs, app/input/context_menu/tests.rs, app/lifecycle/notice/stack/tests.rs, app/lifecycle/placement/tests.rs, app/lifecycle/wallpaper/tests.rs, app/snapshot/windows.rs, app/workspace/copying.rs, app/workspace/panes.rs, app/workspace/panes/motion.rs, app/workspace/panes/tests.rs, app/workspace/recent.rs, app/workspace/recent/tests.rs, app/workspace/search_dialog.rs, app/workspace/tab_drag.rs, app/workspace/tab_drag/tests.rs, app/workspace/tool_fold/tests.rs, app/workspace/tree_label.rs, app/workspace/tree_label/tests.rs, layout/tests.rs |
| 172 | `7438a00c` | B | 同文件迁就 |  | test: tolerate the recording helper when removing dock test folders | 1 | winc-app |  |
| 173 | `b3deee58` | B | 同文件迁就 |  | test: write language server fixture scripts without a writable handle | 5 | winc-app×5 |  |
| 174 | `c9cc4353` | B | 同文件迁就 |  | test: reuse template repositories in git snapshot tests | 8 | winc-app×8 |  |
| 175 | `fe25d36b` | C | 逐 hunk | ✓ | feat: open recent files in the current project | 24 | winc-app×20 winc-i18n×4 | app/git/branch/picker.rs, app/git/location_picker.rs, app/lifecycle/notice/history.rs, app/workspace/picker.rs, app/workspace/recent.rs, crates/winc-i18n/locales/en-US/workspace.ftl, crates/winc-i18n/locales/zh-CN/workspace.ftl |
| 176 | `fe808d62` | B | 同文件迁就 |  | test: trim redundant external-tool and duplicate tests | 40 | winc-editor×21 winc-preview×13 winc-pty×2 winc-search winc-typeset×3 |  |
| 177 | `c97ca6f3` | C | 已决：不取（F20 待决登记；静态 CRT 含 .cargo/config.toml） |  | build: link the C runtime statically for every MSVC target | 2 | .cargo .github | .github/workflows/release-windows.yml |
| 178 | `90d52e4e` | B | 同文件迁就 |  | fix: keep double shift working while a terminal program runs | 5 | winc-app×5 |  |
| 179 | `82a42483` | B | 同文件迁就 |  | fix: let terminal keys yield only where they block a new shortcut | 6 | winc-app×6 |  |
| 180 | `b411edd2` | C | 逐 hunk |  | fix: restore Windows helpers and gate macOS-only items | 6 | winc-app×6 | app/input/context_menu/menu_icon.rs |
| 181 | `5ce56b15` | C | 逐 hunk |  | fix: gate Unix-only test helpers on Windows | 2 | winc-app×2 | app/lifecycle/notice.rs |
| 182 | `1866e218` | C | 逐 hunk |  | test: reuse fonts, themes, and offscreen renderers in winc-app | 18 | winc-app×18 | app/input/mouse.rs, app/lifecycle/appearance.rs, app/lifecycle/events.rs, app/lifecycle/startup.rs, app/lifecycle/window.rs, app/scroll/wheel.rs |
| 183 | `178a6770` | B | 同文件迁就 |  | test: reuse template repositories and git probe in winc-editor | 14 | winc-editor×14 |  |
| 184 | `07691b73` | B | 同文件迁就 |  | perf: bypass macOS git shim and skip remote config lookups | 2 | winc-editor×2 |  |
| 185 | `eeefc2ad` | C | 逐 hunk |  | fix: give the start page clone row its own label | 4 | winc-app×2 winc-i18n×2 | app/workspace/session.rs, crates/winc-i18n/locales/en-US/workspace.ftl, crates/winc-i18n/locales/zh-CN/workspace.ftl |
| 186 | `d50a1b5e` | B | 同文件迁就 |  | fix: allow set_readonly(false) in Windows test cleanup | 2 | winc-app winc-editor |  |
| 187 | `16852275` | C | 逐 hunk |  | fix: offer default app wherever reveal applies | 15 | winc-app×11 winc-i18n×4 | app/input/context_menu.rs, app/input/context_menu/menus.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs, app/input/context_menu/tests.rs, app/workspace/files.rs |
| 188 | `7ece17d0` | C | 逐 hunk |  | fix: scale the editor line height with the font size | 7 | winc-app×5 winc-config×2 | app/snapshot/windows.rs, layout/settings.rs, theme.rs |
| 189 | `affb180c` | C | 逐 hunk | ✓ | feat: add insert-block buttons to the markdown preview | 22 | winc-app×18 winc-i18n×2 winc-preview×2 | app/input/mouse/click.rs, app/input/mouse/target.rs, app/lifecycle/window.rs |
| 190 | `d369e5e9` | C | 逐 hunk |  | refactor: share the local copy lookup for system actions | 2 | winc-app×2 | app/workspace/files.rs |
| 191 | `98269ad7` | B | 同文件迁就 |  | fix: open a commit's first diffable file in the git log | 2 | winc-app×2 |  |
| 192 | `163e125d` | A | 可移植（文档） |  | docs: ask for screenshots instead of tests for visual changes | 1 | .github |  |
| 193 | `c4ce876d` | C | 逐 hunk | ✓ | feat: show clone progress, allow cancelling and naming the target | 20 | winc-app×14 winc-editor×4 winc-i18n×2 | app.rs, app/git/branch.rs, app/lifecycle/events.rs, layout/dialog.rs, crates/winc-i18n/locales/en-US/git.ftl, crates/winc-i18n/locales/zh-CN/git.ftl |
| 194 | `37fe4af5` | C | 逐 hunk |  | fix: tidy the fold all files button and its tests | 7 | winc-app×7 | view/workspace/panel.rs |
| 195 | `ef7c443e` | C | 暂缓（依赖窗口结构：Reload All／Restart） | ✓ | feat: add Reload All from Disk and Restart commands | 18 | winc-app×14 winc-i18n×4 | app/lifecycle/closing.rs, app/lifecycle/events.rs, app/workspace/watch.rs, lib.rs, winc.rs, crates/winc-i18n/locales/en-US/workspace.ftl, crates/winc-i18n/locales/zh-CN/workspace.ftl |
| 196 | `5ea04df1` | B | 同文件迁就 |  | fix: avoid extra empty blocks after inserting or backspacing paragraphs | 9 | winc-app×9 |  |
| 197 | `3151dee0` | C | 逐 hunk |  | fix: offer .gitignore and .git/info/exclude alike in every menu | 18 | winc-app×10 winc-editor×4 winc-i18n×4 | app/git/commit/ignore.rs, app/git/commit/ignore/tests.rs, app/git/commit/menu.rs, app/input/context_menu.rs, app/input/context_menu/menus.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs, crates/winc-i18n/locales/en-US/git.ftl, crates/winc-i18n/locales/zh-CN/git.ftl |
| 198 | `f79f2475` | C | 逐 hunk |  | fix: tell a double-click on the same tab from one on a moved tab | 13 | winc-app×10 winc-config winc-i18n×2 | app/input/mouse/click.rs, app/lifecycle/startup.rs, app/workspace/files.rs, app/workspace/tab_drag.rs, layout/settings.rs, layout/settings/pages.rs |
| 199 | `23302279` | B | 同文件迁就 |  | fix: keep the italic comments setting consistent with other editor switches | 8 | winc-app×6 winc-i18n×2 |  |
| 200 | `6e5d89be` | C | 逐 hunk |  | fix: keep extension languages in the config and detection | 19 | winc-app×8 winc-config×5 winc-editor winc-i18n×2 winc-syntax×3 | app.rs, app/workspace/loading.rs, app/workspace/session.rs, lib.rs |
| 201 | `800e8995` | C | 逐 hunk |  | refactor: group auto pair settings into brackets and quotes | 10 | winc-app×3 winc-config×3 winc-editor×2 winc-i18n×2 | layout/settings.rs, layout/settings/choices.rs |
| 202 | `045c2571` | A | 可移植 |  | test: cover a GBK sample cut inside a character | 2 | winc-search×2 |  |
| 203 | `aac0e931` | B | 同文件迁就 |  | fix: let the SSH picker path edit like any other text | 3 | winc-app×3 |  |
| 204 | `07d8298a` | B | 同文件迁就 |  | fix: count untracked lines alongside the tracked line counts | 4 | winc-app winc-editor×3 |  |
| 205 | `82d6100b` | B | 同文件迁就 |  | fix: write SSH picker paths under home with a tilde | 2 | winc-app×2 |  |
| 206 | `ac00e8bc` | C | 逐 hunk |  | fix: simplify the expanded split's click handling and tests | 11 | winc-app×10 winc-i18n | app/input/mouse/click.rs, app/lifecycle/startup.rs, app/workspace/panes/expand.rs, app/workspace/panes/expand/tests.rs, app/workspace/tab_drag.rs |
| 207 | `0d5d9676` | A | 可移植 |  | fix: measure markdown text runs as they are drawn | 4 | winc-typeset×4 |  |
| 208 | `64cb9006` | A | 可移植 |  | build: update cpui-render to 0.1.2 | 2 | Cargo.lock Cargo.toml |  |
| 209 | `ec83f8fd` | B | 同文件迁就 |  | fix: decide markdown punctuation widths from the whole paragraph | 11 | winc-app×3 winc-typeset×8 |  |
| 210 | `507575c0` | A | 可移植 |  | test: trim redundant typeset tests for markdown run widths | 1 | winc-typeset |  |
| 211 | `b0a57f6f` | C | 已决：不取（F20 待决登记；appcast） |  | chore: pass target to Windows appcast test and wrap feed doc | 3 | .github xtask×2 | .github/workflows/release-windows.yml |
| 212 | `080eed9a` | C | 逐 hunk |  | fix: harden custom theme deletion and stale reload handling | 10 | winc-app×10 | app.rs, app/input/context_menu/present.rs, app/lifecycle/events.rs, app/lifecycle/startup.rs, winc.rs |
| 213 | `7eb69976` | B | 同文件迁就 |  | fix: delete spaces before removing a blank paragraph in live preview | 2 | winc-app×2 |  |
| 214 | `696dc55b` | B | 同文件迁就 |  | fix: delete one space per backspace on blank paragraphs in live preview | 2 | winc-app×2 |  |
| 215 | `77670cfa` | B | 同文件迁就 |  | fix: allow unclaimed terminal shortcuts outside terminal focus | 2 | winc-app×2 |  |
| 216 | `7db3991d` | B | 同文件迁就 |  | perf: read commit file versions in batches | 9 | winc-app×6 winc-editor×3 |  |
| 217 | `9a7a56e0` | B | 同文件迁就 |  | fix: scope terminal number keys in the presets instead | 4 | winc-app×4 |  |
| 218 | `8b942af8` | A | 可移植 |  | fix: report nothing for a cancelled LaTeX compile that also stalled | 1 | winc-editor |  |
| 219 | `f17ca247` | A | 可移植 |  | test: give the LaTeX stall check room to start a script under load | 2 | winc-editor×2 |  |
| 220 | `d1d0eff3` | A | 可移植 |  | fix: let a caller's cancel win over the stall check in LaTeX compiles | 1 | winc-editor |  |
| 221 | `8d2afb17` | C | 逐 hunk ⚠window |  | fix: set the window icon on X11 so the dock shows one without a desktop entry | 7 | Cargo.lock winc-app×5 release | app/lifecycle/events.rs, app/lifecycle/window_icon.rs, app/lifecycle/window_icon/tests.rs |
| 222 | `9b4a22a2` | A | 可移植 |  | fix: do not start a command that is already cancelled | 1 | winc-editor |  |
| 223 | `ceb9d7d4` | B | 同文件迁就 |  | test: configure the Git identity for batched version reads | 1 | winc-editor |  |
| 224 | `0dd9a82c` | B | 同文件迁就 |  | fix: address code review findings for insert-block and live backspace | 7 | winc-app×7 |  |
| 225 | `a0b1e7a6` | B | 同文件迁就 |  | fix: avoid extending selection when jumping with G in lists | 2 | winc-app×2 |  |
| 226 | `9eb49dc9` | B | 同文件迁就 |  | fix: open breadcrumb menus in file diffs | 2 | winc-app×2 |  |
| 227 | `02630e3e` | B | 同文件迁就 |  | fix: keep Git arguments literal under MSYS2 | 3 | winc-editor×3 |  |
| 228 | `1d5f5baa` | C | 逐 hunk | ✓ | feat: support sorting the file tree by modified time | 32 | winc-app×18 winc-config×4 winc-editor×6 winc-i18n×4 | app/input/context_menu.rs, app/input/context_menu/checks.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs, app/lifecycle/startup.rs, app/workspace/background_save.rs, app/workspace/files.rs, app/workspace/session.rs, app/workspace/tree.rs, app/workspace/watch.rs, layout/settings.rs, layout/settings/choices.rs, layout/settings/pages.rs |
| 229 | `04d71bc8` | C | 逐 hunk |  | fix: keep inline formatting and scroll hover in sync for inserted blocks | 6 | winc-app×6 | app/input/mouse/target.rs |
| 230 | `4b9d4152` | B | 同文件迁就 |  | test: check the first diffable file through Enter in the git log | 2 | winc-app×2 |  |
| 231 | `373cdc9c` | C | 逐 hunk |  | fix: guard pending branch log loads and symlinked repository roots | 4 | winc-app×4 | app/input/context_menu/present.rs |
| 232 | `2ab10201` | B | 同文件迁就 |  | refactor: share the paragraph text across markdown text items | 12 | winc-app×4 winc-typeset×8 |  |
| 233 | `39de84e6` | B | 同文件迁就 |  | fix: scope MSYS argument handling to MSYS2 git | 5 | winc-editor×5 |  |
| 234 | `c5f054ce` | B | 同文件迁就 |  | fix: avoid unused variable on non-Windows | 1 | winc-editor |  |
| 235 | `880255aa` | C | 逐 hunk |  | refactor: search recent files with the quick open scorer | 13 | winc-app×9 winc-editor×2 winc-i18n×2 | app/workspace/picker.rs, app/workspace/recent.rs, crates/winc-i18n/locales/en-US/workspace.ftl, crates/winc-i18n/locales/zh-CN/workspace.ftl |
| 236 | `732a5923` | B | 同文件迁就 |  | fix: clear theme import state on close and guard stale theme reloads | 4 | winc-app×4 |  |
| 237 | `05c990c6` | B | 同文件迁就 |  | fix: navigate to C macro definitions from block calls | 4 | winc-app winc-editor×3 |  |
| 238 | `49cbd0d5` | C | 逐 hunk |  | fix: keep inline git blame accessible in narrow windows | 27 | winc-app×25 winc-i18n×2 | app.rs, app/input/context_menu/present.rs, app/input/mouse/click.rs, app/input/mouse/target.rs, app/lifecycle/window.rs, app/scroll/wheel.rs, view/workspace/panel.rs |
| 239 | `e47c4e9d` | B | 同文件迁就 |  | refactor: build the MSYS2 check on every platform | 6 | winc-editor×6 |  |
| 240 | `b8e27e5c` | C | 逐 hunk ⚠window |  | perf: decode the window icon only on X11 | 2 | winc-app×2 | app/lifecycle/events.rs, app/lifecycle/window_icon.rs |
| 241 | `10a35073` | B | 同文件迁就 |  | fix: draw Markdown list markers once while editing | 3 | winc-app winc-preview winc-typeset |  |
| 242 | `ff25b254` | C | 可移植（winc-syntax Jai、xtask）；installer.nsi／wxs hunk 按 F20 核对 | ✓ | feat: add Jai language support with the Jacket toolchain | 28 | winc-app×4 winc-config×2 winc-editor×9 winc-lsp×2 winc-syntax×8 release×2 xtask | release/windows/installer.nsi, release/windows/installer.wxs |
| 243 | `359d77c1` | B | 同文件迁就 |  | test: capture the list marker regression on request | 1 | winc-app |  |
| 244 | `1a20a5a9` | C | 逐 hunk |  | chore: rename markdown drag setting to block handles and clean up helpers | 6 | winc-app×4 winc-i18n×2 | layout/settings.rs |
| 245 | `9eff1511` | C | 逐 hunk |  | fix: rescan parent dirs and avoid blocking UI thread in modified sort | 5 | winc-app×2 winc-editor×3 | app/lifecycle/startup.rs, app/workspace/files.rs |
| 246 | `8dc445a3` | C | 逐 hunk | ✓ | feat: search open files in the sidebar when no folder is open | 19 | winc-app×14 winc-editor×3 winc-i18n×2 | app.rs, app/input/context_menu/menus.rs, app/input/context_menu/present.rs, app/input/mouse/regions.rs, app/lifecycle/events.rs, app/workspace/files.rs, app/workspace/global.rs, app/workspace/global/open.rs, app/workspace/search_dialog.rs, app/workspace/tree.rs, layout/workspace/panel.rs, view/workspace/panel.rs, crates/winc-i18n/locales/en-US/workspace.ftl, crates/winc-i18n/locales/zh-CN/workspace.ftl |
| 247 | `3ef7e24b` | C | 逐 hunk |  | fix: choose folders in the app when the portal cannot | 11 | winc-app×9 winc-i18n×2 | app/lifecycle/startup.rs, app/workspace/files.rs, app/workspace/files/pick.rs, app/workspace/picker.rs, crates/winc-i18n/locales/en-US/workspace.ftl, crates/winc-i18n/locales/zh-CN/workspace.ftl |
| 248 | `7d27152b` | C | 逐 hunk（remote 项目在 fork 的对应需核对） ⚠window | ✓ | feat: open folders on the remote host from a remote window | 9 | winc-app×7 winc-i18n×2 | app/input/context_menu/run.rs, app/workspace/folders.rs, crates/winc-i18n/locales/en-US/workspace.ftl, crates/winc-i18n/locales/zh-CN/workspace.ftl |
| 249 | `70d39de2` | C | 逐 hunk |  | fix: make the combined diff section buttons respond | 10 | winc-app×9 winc-editor | app/git/commit/peek.rs |
| 250 | `dd888895` | C | 逐 hunk |  | fix: close the conflict preview when a double-click opens the file | 6 | winc-app×6 | app/git/commit/others.rs, app/git/commit/press.rs |
| 251 | `d966bb1c` | C | 暂缓（依赖窗口结构：标签移到新窗口） ⚠window | ✓ | feat: move tabs to a new window | 18 | winc-app×15 winc-editor winc-i18n×2 | app/input/context_menu.rs, app/input/context_menu/menus.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs, app/input/context_menu/tests.rs, app/lifecycle/closing.rs, app/snapshot/windows.rs, app/workspace/tab_windows.rs, winc.rs |
| 252 | `33dd3f32` | C | 逐 hunk |  | fix: show the worktree location with the platform separator | 3 | winc-app×3 | app/git/worktree.rs, app/git/worktree/tests.rs |
| 253 | `2627dea1` | C | 逐 hunk | ✓ | feat: search branches when choosing the base of a new branch | 22 | winc-app×20 winc-i18n×2 | app/git/branch/picker.rs, app/git/branch/picker/tests.rs, app/input/context_menu.rs, app/input/context_menu/checks.rs, app/input/context_menu/labels.rs, app/input/context_menu/menus.rs, app/input/context_menu/present.rs, app/input/context_menu/run.rs, app/input/mouse/click.rs, app/input/mouse/drag.rs, app/input/mouse/target.rs, app/scroll/target.rs, app/workspace/picker.rs, layout/dialog.rs |
| 254 | `d0e27b56` | C | 逐 hunk | ✓ | feat: drop all stashes from the stash header | 16 | winc-app×13 winc-editor winc-i18n×2 | app/git/branch.rs, app/git/commit/press.rs, app/git/commit/stash.rs, app/input/context_menu.rs, app/input/context_menu/run.rs, view/workspace/panel.rs, crates/winc-i18n/locales/en-US/git.ftl, crates/winc-i18n/locales/zh-CN/git.ftl |
| 255 | `0a3b26ed` | B | 同文件迁就 |  | fix: keep the list marker check with the raw display and test both carets | 4 | winc-app winc-preview winc-typeset×2 |  |
| 256 | `36dcf82e` | C | 逐 hunk |  | fix: go to definitions and symbols from diffs | 11 | winc-app×11 | app/workspace/picker.rs |
| 257 | `285d47b9` | B | 同文件迁就 |  | test: cover untyped functions as C macro calls | 3 | winc-app winc-editor×2 |  |
| 258 | `c443fe93` | C | 逐 hunk |  | fix: narrow the inline blame fix to fitting the annotation | 27 | winc-app×25 winc-i18n×2 | app.rs, app/input/context_menu/present.rs, app/input/mouse/click.rs, app/input/mouse/target.rs, app/lifecycle/window.rs, app/scroll/wheel.rs, view/workspace/panel.rs |
| 259 | `7a7bb26a` | C | 逐 hunk | ✓ | feat: smooth mouse wheel scrolling on windows | 2 | winc-app×2 | app/scroll/wheel.rs |
| 260 | `af6c5db9` | B | 同文件迁就 |  | refactor: leave the Jacket toolchain to custom tools | 13 | winc-app×3 winc-config×2 winc-editor×5 winc-lsp×2 winc-syntax |  |
| 261 | `3f03ff25` | C | 逐 hunk |  | refactor: reuse list parsing and trim the block insert tests | 10 | winc-app×6 winc-i18n×3 winc-preview | layout/settings.rs |
| 262 | `9694911d` | C | 逐 hunk |  | fix: tidy the stash copy and the Git panel tests | 4 | winc-app×2 winc-i18n×2 | crates/winc-i18n/locales/en-US/git.ftl, crates/winc-i18n/locales/zh-CN/git.ftl |
| 263 | `e191d5f7` | A | 可移植 |  | test: trim redundant and sleep-based tree sort tests | 1 | winc-editor |  |
| 264 | `b4a342fc` | C | 逐 hunk |  | fix: remove the black top border on Windows 10 | 5 | winc-app×5 | app/lifecycle/events.rs, app/lifecycle/title_bar.rs |
| 265 | `83374a74` | A | 可移植 | ✓ | feat: add shared goto location and range parser in winc-editor | 4 | winc-editor×4 |  |
| 266 | `85ac588b` | C | 逐 hunk | ✓ | feat: support ranges, offsets, and live scroll preview in go to line | 6 | winc-app×6 | app/lifecycle/startup.rs, app/lifecycle/window.rs |
| 267 | `e6f0060c` | B | 同文件迁就 |  | fix: improve terminal link and error location parsing | 6 | winc-app×6 |  |
| 268 | `1a2201e4` | C | 逐 hunk | ✓ | feat: expand quick open prefixes and lenient range parsing | 15 | winc-app×13 winc-i18n×2 | app.rs, app/lifecycle/events.rs, app/workspace/picker.rs, app/workspace/picker/modes.rs, app/workspace/picker/tests.rs, app/workspace/tab_switch.rs, app/workspace/watch.rs, crates/winc-i18n/locales/en-US/workspace.ftl, crates/winc-i18n/locales/zh-CN/workspace.ftl |
| 269 | `45a37426` | B | 同文件迁就 | ✓ | feat: support file line links in editor source and markdown | 7 | winc-app×5 winc-editor×2 |  |
| 270 | `1673e2b3` | C | 逐 hunk | ✓ | feat: support --goto and preserve target ranges across CLI, URIs, and IPC | 17 | winc-app×15 winc-i18n×2 | app/lifecycle/window.rs, app/snapshot/windows.rs, app/workspace/loading.rs, lib.rs, winc.rs |
| 271 | `29c77825` | C | 已决：不取（品牌，用户决定） | ✓ | feat: add sponsorship links | 10 | .github README.md README.zh-CN.md winc-app×5 winc-i18n×2 | layout/settings.rs, layout/settings/about.rs, layout/settings/controls.rs, layout/settings/pages.rs |
| 272 | `72e991ef` | C | 排除（E01；labels.json fork 不维护） |  | ci: move macOS checks to another runner by label | 2 | .github×2 | .github/workflows/ci.yml |
| 273 | `d301379b` | B | 同文件迁就 |  | fix: tidy terminal number switching and its tests | 3 | winc-app×3 |  |
| 274 | `74573aef` | C | 逐 hunk |  | refactor: glide wheel notches on the shared ease-out curve | 3 | winc-app×3 | app/scroll/wheel.rs |
| 275 | `4ef81fe9` | C | 逐 hunk ⚠window |  | refactor: keep the window shadow in one place | 4 | winc-app×4 | app/lifecycle/events.rs, app/lifecycle/title_bar.rs |
| 276 | `4a501925` | C | 逐 hunk |  | refactor: focus quick jump on positions, ranges and anchors | 46 | winc-app×37 winc-editor×5 winc-i18n×4 | app.rs, app/lifecycle/events.rs, app/lifecycle/window.rs, app/workspace/picker.rs, app/workspace/picker/modes.rs, app/workspace/picker/tests.rs, app/workspace/tab_switch.rs, app/workspace/watch.rs, lib.rs, crates/winc-i18n/locales/en-US/workspace.ftl, crates/winc-i18n/locales/zh-CN/workspace.ftl |
| 277 | `97d636b3` | C | 排除（E01；labels.json fork 不维护） |  | ci: name the Avrea runner in the workflow | 2 | .github×2 | .github/workflows/ci.yml |
| 278 | `5aaf56bb` | C | 排除（E01；labels.json fork 不维护） |  | ci: keep the macOS lint on GitHub's runner | 2 | .github×2 | .github/workflows/ci.yml |
| 279 | `8bf787b7` | B | 同文件迁就 |  | test: skip the display link check on screens that do not refresh | 1 | winc-app |  |
| 280 | `570540da` | A | 可移植 |  | build: package Arch Linux ARM in a verified root filesystem | 5 | README.md README.zh-CN.md release×3 |  |
| 281 | `da68678e` | A | 可移植 |  | fix: read large remote files into memory | 2 | winc-editor×2 |  |
| 282 | `40e8180a` | B | 同文件迁就 |  | fix: keep the format toolbar for modifier and copy keys | 3 | winc-app×3 |  |
| 283 | `1d29dee0` | C | 逐 hunk |  | fix: mark the current file in the tree with a row background | 2 | winc-app×2 | theme.rs |
| 284 | `cdf7b267` | C | 逐 hunk | ✓ | feat: merge three files from the command line | 18 | winc-app×12 winc-editor×2 winc-i18n×4 | lib.rs, winc.rs, crates/winc-i18n/locales/en-US/git.ftl, crates/winc-i18n/locales/zh-CN/git.ftl |
| 285 | `db8350c0` | B | 同文件迁就 | ✓ | feat: insert a line above or below the current line | 13 | winc-app×8 winc-core×2 winc-editor winc-i18n×2 |  |
| 286 | `0d9eda5b` | C | 逐 hunk | ✓ | feat: open large remote files from a local copy and fetch remote hex views on demand | 21 | winc-app×7 winc-backend×3 winc-config winc-editor×8 winc-i18n×2 | app.rs, app/lifecycle/closing.rs, app/lifecycle/events.rs, app/lifecycle/startup.rs, app/workspace/loading.rs |
| 287 | `ddae098e` | A | 可移植 |  | docs: drop private links from the read cancel doc | 1 | winc-editor |  |
| 288 | `a88d32b7` | B | 已决：不取（关闭入口走 F06／F07） ⚠window |  | fix: close the window with the close tab key on the start page | 2 | winc-app×2 |  |
| 289 | `72166fc1` | C | 逐 hunk | ✓ | feat: open an untitled file by double-clicking the empty tab area | 3 | winc-app×3 | app/input/mouse/click.rs |
| 290 | `69d18634` | C | 逐 hunk | ✓ | feat: run the welcome page actions on click | 4 | winc-app×4 | app/workspace/session.rs |
| 291 | `4ff679a6` | C | 逐 hunk | ✓ | feat: scroll the find in files preview sideways | 7 | winc-app×7 | app/input/mouse.rs, app/workspace/search_dialog.rs |
| 292 | `68403509` | C | 逐 hunk | ✓ | feat: exclude files from the tree, quick open and search | 42 | winc-app×16 winc-config×4 winc-editor×9 winc-i18n×6 winc-search×6 winc-server | app.rs, app/workspace/background_save.rs, app/workspace/exclude.rs, app/workspace/files.rs, app/workspace/folders.rs, app/workspace/session.rs, layout/settings.rs, layout/settings/controls.rs, layout/settings/pages.rs, crates/winc-i18n/locales/en-US/workspace.ftl, crates/winc-i18n/locales/zh-CN/workspace.ftl |
| 293 | `3bcd481c` | C | 逐 hunk | ✓ | feat: select the Python interpreter for a project | 50 | winc-app×33 winc-config×3 winc-editor winc-i18n×4 winc-pty×9 | app/git/branch/picker.rs, app/git/location_picker.rs, app/lifecycle/notice/history.rs, app/terminal.rs, app/workspace/picker.rs, app/workspace/recent.rs, app/workspace/session.rs |
| 294 | `fc65a5b9` | B | 同文件迁就 |  | test: give the conflict scan test its own scratch directory | 1 | winc-editor |  |
| 295 | `da2439ef` | C | 拆分逐 hunk |  | fix: address findings from the 0.2.145 review | 160 | .github×2 winc-app×121 winc-config winc-editor×23 winc-i18n×4 winc-lsp×7 winc-syntax×2 | .github/workflows/ci.yml, .github/workflows/cla.yml, app.rs, app/git/commit/ignore.rs, app/git/location_picker.rs, app/lifecycle/notice/stack.rs, app/lifecycle/window_icon.rs, app/snapshot/windows.rs, app/workspace/picker.rs, app/workspace/tab_windows.rs, app/workspace/tool_fold.rs, app/workspace/tool_fold/tests.rs, app/workspace/tree_label.rs, app/workspace/watch.rs, layout/tests.rs, crates/winc-i18n/locales/en-US/git.ftl, crates/winc-i18n/locales/en-US/workspace.ftl, crates/winc-i18n/locales/zh-CN/git.ftl, crates/winc-i18n/locales/zh-CN/workspace.ftl |
| 296 | `2f6ae692` | C | ci.yml 不取（E01） |  | ci: move the macOS lint with the runner label | 1 | .github | .github/workflows/ci.yml |
| 297 | `43355d47` | C | 按 F18 核对（release-macos.yml、release.yml） |  | ci: choose the macOS runner for release builds | 2 | .github×2 | .github/workflows/release-macos.yml, .github/workflows/release.yml |
| 298 | `787faf5f` | A | 不取（fork 自管 VERSION） |  | chore: bump up to v0.2.441 | 1 | VERSION |  |
