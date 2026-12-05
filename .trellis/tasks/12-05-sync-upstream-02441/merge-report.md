# 合并报告：v0.2.145 → v0.2.441

## 1. 范围

| 项 | 值 |
| --- | --- |
| `old_dev` | 11-30 阶段 2–4 合回后的 `dev` HEAD（建分支 `feat/upstream-02441-port` 时记录；当前 `dev` = `93f2a3f0`，阶段 2–4 未开始） |
| `target` | `upstream/main` = `fcd78edf`（VERSION 0.2.441）；范围起点 `v0.2.145` = `4b821907` |
| 上游 dev | `0e5d3b03`，比 main 多 333 条（56 条 feat），main 不含 dev；未选 |
| 提交 | 472 条，非合并 298 条 |
| 文件与行数 | 824 文件，+57462／−47066 |
| 按 crate | winc-app 529、winc-editor 106、winc-pty 26、winc-i18n 23、winc-lsp 21（新 crate）、winc-syntax 18、winc-preview 18、winc-typeset 14、winc-search 11、winc-config 10、`.github/workflows` 9、`release/windows` 7、`release/linux` 5、xtask 4、winc-core 4 |
| 全量差异 HEAD..target | 1825 文件，+205344／−99439（含 11-30 阶段 2–4 未移植的 v0.1.970→v0.2.145 部分） |
| 逐提交表 | `research/commit-tiers.md`（298 条，含路径初分、初判、crate、触碰的 F 文件） |

## 2. 上游功能清单

`git log --no-merges --oneline v0.2.145..fcd78edf` 共 298 条，feat 95 条；逐条分类见 [research/commit-tiers.md](research/commit-tiers.md)。

| 分类 | feat | 全部提交 |
| --- | --- | --- |
| 2.1 可移植（独立 crate：不含 winc-app／i18n） | 11 | 39 |
| 2.2 可移植（同文件迁就：winc-app／i18n 非区，只取不重叠 hunk） | 14 | 107 |
| 2.3 与自有功能重叠（触碰 F 实现文件，逐 hunk；F 所在 hunk 保留 fork） | 64 | 129 |
| 2.4 依赖上游窗口结构（暂缓，登记 E02 扩展） | 4 | 5 |
| 2.5 用户决定（原待决项） | 2 | 10 |
| 2.6 排除（登记） | 0 | 8 |

### 2.1 可移植（独立 crate：不含 winc-app／i18n）

- `2500985e` feat: add the language server client crate（17 文件；Cargo.lock Cargo.toml winc-lsp×15）
- `5e854f5e` feat: sync editor documents and diagnostics with language servers（16 文件；Cargo.lock winc-editor×14 xtask）
- `269f6720` feat: configure language server commands（3 文件；winc-config×3）
- `77d28e1f` feat: remember language server choices per project（2 文件；winc-config×2）
- `d9b2f6bb` feat: expose the language server process id（2 文件；winc-lsp×2）
- `c12e1df0` feat: support interactive language server requests（8 文件；winc-lsp×8）
- `b9210c34` feat: highlight Nix attribute set keys as properties（5 文件；winc-syntax×5）
- `9c533a36` feat: report file changes to language servers（9 文件；Cargo.lock Cargo.toml winc-lsp×7）
- `f82e6597` feat: add MATLAB syntax highlighting（6 文件；winc-syntax×6）
- `ff25b254` feat: add Jai language support with the Jacket toolchain（28 文件；winc-app×4 winc-config×2 winc-editor×9 winc-lsp×2 winc-syntax×8 release×2 xtask）
- `83374a74` feat: add shared goto location and range parser in winc-editor（4 文件；winc-editor×4）

其余同类条目（非 feat）：`105bd3ec`、`07d37a92`、`dff918a8`、`d724dc9b`、`aad71f1a`、`cbd28900`、`41ba3e73`、`2be80f6d`、`c7146d35`、`12ed85d6`、`275864d8`、`b4b194b8`、`69a29b37`、`49a41d2a`、`b3b0c494`、`163e125d`、`045c2571`、`0d5d9676`、`64cb9006`、`507575c0`、`8b942af8`、`f17ca247`、`d1d0eff3`、`9b4a22a2`、`e191d5f7`、`570540da`、`da68678e`、`ddae098e`

### 2.2 可移植（同文件迁就：winc-app／i18n 非区，只取不重叠 hunk）

- `98710198` feat: add numeric and Chinese slash command shortcuts（5 文件；winc-app×3 winc-preview×2）
- `459c1ca5` feat: open files from SSH terminal（22 文件；winc-app×5 winc-pty×17）
- `59b0c8ed` feat: complete code from language servers（16 文件；winc-app×14 winc-i18n×2）
- `866b6e0c` feat: highlight code with language server semantic tokens（7 文件；winc-app×7）
- `36722b8b` feat: place the language server offer buttons on both sides（1 文件；winc-app）
- `a7e6655b` feat: reopen the language server offer from the status bar（4 文件；winc-app×4）
- `cf3d9fc8` feat: name the language server in progress labels（4 文件；winc-app×2 winc-i18n×2）
- `94f78e74` feat: return to the source tab when closing a Markdown link target（6 文件；winc-app×2 winc-editor×4）
- `1a981c70` feat: indent the symbols listed by go to symbol（5 文件；winc-app×4 winc-editor）
- `018cacf5` feat: switch the preview mode with shortcuts（10 文件；winc-app×8 winc-i18n×2）
- `a72d3ad6` feat: refer to regex groups with \1 in replacements（6 文件；winc-app winc-editor×3 winc-search×2）
- `ed3a0b96` feat: show the current path in the SSH folder picker（3 文件；winc-app×3）
- `45a37426` feat: support file line links in editor source and markdown（7 文件；winc-app×5 winc-editor×2）
- `db8350c0` feat: insert a line above or below the current line（13 文件；winc-app×8 winc-core×2 winc-editor winc-i18n×2）

其余同类条目（非 feat）：`276f5739`、`f340b6d7`、`55ce1b69`、`3656f37d`、`060b79c2`、`e00a29f1`、`0beb1370`、`b36e482f`、`2bc55b70`、`16eac553`、`21584c91`、`f205615a`、`4957a68d`、`ad119102`、`daad5aae`、`8f190166`、`3de0b050`、`a44dcadf`、`630484be`、`af29bb99`、`add2d12c`、`d890954d`、`0b7691d4`、`5e1e9afa`、`b156404c`、`9dd4055d`、`1119653c`、`9987c544`、`cfee2622`、`22be113b`、`c26d6abd`、`770d9548`、`287a9059`、`82300358`、`41a6bb47`、`42330f71`、`041b7bbc`、`128d6add`、`0553bef9`、`9fd911e1`、`53fcff7e`、`4eab7062`、`f7f71047`、`1cd64539`、`1ed7332f`、`ffa8fc5b`、`05694f51`、`0088bd6d`、`ce5156e3`、`02eb8dcb`、`7438a00c`、`b3deee58`、`c9cc4353`、`fe808d62`、`90d52e4e`、`82a42483`、`178a6770`、`07691b73`、`d50a1b5e`、`98269ad7`、`5ea04df1`、`23302279`、`aac0e931`、`07d8298a`、`82d6100b`、`ec83f8fd`、`7eb69976`、`696dc55b`、`77670cfa`、`7db3991d`、`9a7a56e0`、`ceb9d7d4`、`0dd9a82c`、`a0b1e7a6`、`9eb49dc9`、`02630e3e`、`4b9d4152`、`2ab10201`、`39de84e6`、`c5f054ce`、`732a5923`、`05c990c6`、`e47c4e9d`、`10a35073`、`359d77c1`、`0a3b26ed`、`285d47b9`、`af6c5db9`、`e6f0060c`、`d301379b`、`8bf787b7`、`40e8180a`、`fc65a5b9`

### 2.3 与自有功能重叠（触碰 F 实现文件，逐 hunk；F 所在 hunk 保留 fork）

- `52ab2ae9` feat: add shortcut and filters to Copy as Prompt（27 文件；winc-app×20 winc-config×3 winc-i18n×4）
- `bfdf06f1` feat: manage language server sessions in the app（33 文件；Cargo.lock winc-app×28 winc-i18n×3 xtask）
- `45aaf4fd` feat: offer language servers with a memory estimate（11 文件；winc-app×9 winc-i18n×2）
- `664781db` feat: draw and navigate language server diagnostics（26 文件；winc-app×24 winc-i18n×2）
- `b8c23afe` feat: list language server problems（8 文件；winc-app×6 winc-i18n×2）
- `cce8a252` feat: add a language services settings page（13 文件；winc-app×9 winc-i18n×4）
- `f0758090` feat: apply language server edits, code actions and formatting（29 文件；winc-app×26 winc-editor winc-i18n×2）
- `384aa212` feat: navigate language server definitions and references（8 文件；winc-app×8）
- `87d62f2f` feat: show language server hover and signature help（19 文件；winc-app×17 winc-i18n×2）
- `4e603c95` feat: rename symbols with language servers（24 文件；winc-app×22 winc-i18n×2）
- `f01098d9` feat: use language server document symbols（8 文件；winc-app×8）
- `5a00e204` feat: add a setting to start language servers automatically（11 文件；winc-app×6 winc-config×3 winc-i18n×2）
- `c4e690c6` feat: add language services to the optional modules（25 文件；winc-app×20 winc-config×3 winc-i18n×2）
- `b6898bcc` feat: show leading whitespace only（14 文件；winc-app×7 winc-config×3 winc-i18n×4）
- `6e0003f9` feat: choose which brackets and quotes are paired（20 文件；winc-app×9 winc-config×5 winc-editor×4 winc-i18n×2）
- `1c8f34b7` feat: open the emoji palette with Control-Command-Space（7 文件；winc-app×5 winc-i18n×2）
- `58c156fe` feat: copy changes between files in the comparison view（19 文件；winc-app×16 winc-editor winc-i18n×2）
- `d4d0353d` feat: show commit details when hovering the inline blame（9 文件；winc-app×9）
- `b8409c30` feat: collapse everything in the Git panel at once（11 文件；winc-app×11）
- `41cfd45f` feat: filter the Git log by local or remote branches（13 文件；winc-app×9 winc-editor×2 winc-i18n×2）
- `a2de1149` feat: hide the commit details pane in the Git log（13 文件；winc-app×9 winc-config×2 winc-i18n×2）
- `d62b2568` feat: load more history to reach an unloaded parent or graph line（9 文件；winc-app×7 winc-i18n×2）
- `7364a6f0` feat: list child commits in the commit details（6 文件；winc-app×4 winc-i18n×2）
- `d9973674` feat: compare a file with a branch or tag（19 文件；winc-app×13 winc-i18n×6）
- `c4f603a2` feat: show terminals in the bottom and right docks at the same time（48 文件；winc-app×44 winc-i18n×4）
- `f2e85d18` feat: restore which dock each terminal belongs to（7 文件；winc-app×3 winc-config×4）
- `5d1dc8ee` feat: list language servers by language in settings（27 文件；winc-app×17 winc-editor×3 winc-i18n×4 winc-lsp×3）
- `c0b3a977` feat: add Arch Linux ARM (aarch64) packaging and repository support（9 文件；.github README.md release×7）
- `ec64fb67` feat: adapt outer island corners to system window corner radius（8 文件；winc-app×8） ⚠window
- `a2e301e9` feat: refine how language server results are shown and edited（97 文件；winc-app×75 winc-core×4 winc-editor×9 winc-i18n×2 winc-lsp×7）
- `56d23add` feat: add editor line-height setting（14 文件；winc-app×7 winc-config×3 winc-i18n×4）
- `2db8198c` feat: add git clone to the start page（3 文件；winc-app×3）
- `bcbfea70` feat: open files and folders with the default app（6 文件；winc-app×6）
- `f096aa5e` feat: collapse and expand all files in combined diffs（7 文件；winc-app×5 winc-i18n×2）
- `64699967` feat: copy the text or URL of a link from the Markdown preview（18 文件；winc-app×10 winc-i18n×2 winc-typeset×6）
- `b9aaa234` feat: open repository logs from the file tree（7 文件；winc-app×7）
- `e1560a60` feat: add file tree entries to the local Git exclude file（12 文件；winc-app×6 winc-editor×2 winc-i18n×4）
- `b4a7d62f` feat: let users close tabs with a double-click（13 文件；winc-app×8 winc-config×3 winc-i18n×2）
- `8657e11d` feat: make italic code comments configurable（12 文件；winc-app×7 winc-config×3 winc-i18n×2）
- `0a049bf1` feat: remember syntax languages by unknown extension（8 文件；winc-app×5 winc-config×2 winc-editor）
- `915edbd4` feat: add bracket pair guides（36 文件；winc-app×20 winc-config×4 winc-editor×3 winc-i18n×6 winc-syntax×3）
- `633d3e3d` feat: expand the focused split and shrink the others（29 文件；winc-app×22 winc-config×2 winc-editor×3 winc-i18n×2）
- `bd9feeaa` feat: show the Git view when a folder becomes a repository（5 文件；winc-app×3 winc-editor×2）
- `b1b9c765` feat: delete custom themes from appearance settings（11 文件；winc-app×7 winc-i18n×4）
- `af4dad34` feat: import VS Code color themes from appearance settings（24 文件；Cargo.lock winc-app×21 winc-i18n×2）
- `fe25d36b` feat: open recent files in the current project（24 文件；winc-app×20 winc-i18n×4）
- `affb180c` feat: add insert-block buttons to the markdown preview（22 文件；winc-app×18 winc-i18n×2 winc-preview×2）
- `c4ce876d` feat: show clone progress, allow cancelling and naming the target（20 文件；winc-app×14 winc-editor×4 winc-i18n×2）
- `1d5f5baa` feat: support sorting the file tree by modified time（32 文件；winc-app×18 winc-config×4 winc-editor×6 winc-i18n×4）
- `8dc445a3` feat: search open files in the sidebar when no folder is open（19 文件；winc-app×14 winc-editor×3 winc-i18n×2）
- `7d27152b` feat: open folders on the remote host from a remote window（9 文件；winc-app×7 winc-i18n×2） ⚠window
- `2627dea1` feat: search branches when choosing the base of a new branch（22 文件；winc-app×20 winc-i18n×2）
- `d0e27b56` feat: drop all stashes from the stash header（16 文件；winc-app×13 winc-editor winc-i18n×2）
- `7a7bb26a` feat: smooth mouse wheel scrolling on windows（2 文件；winc-app×2）
- `85ac588b` feat: support ranges, offsets, and live scroll preview in go to line（6 文件；winc-app×6）
- `1a2201e4` feat: expand quick open prefixes and lenient range parsing（15 文件；winc-app×13 winc-i18n×2）
- `1673e2b3` feat: support --goto and preserve target ranges across CLI, URIs, and IPC（17 文件；winc-app×15 winc-i18n×2）
- `cdf7b267` feat: merge three files from the command line（18 文件；winc-app×12 winc-editor×2 winc-i18n×4）
- `0d9eda5b` feat: open large remote files from a local copy and fetch remote hex views on demand（21 文件；winc-app×7 winc-backend×3 winc-config winc-editor×8 winc-i18n×2）
- `72166fc1` feat: open an untitled file by double-clicking the empty tab area（3 文件；winc-app×3）
- `69d18634` feat: run the welcome page actions on click（4 文件；winc-app×4）
- `4ff679a6` feat: scroll the find in files preview sideways（7 文件；winc-app×7）
- `68403509` feat: exclude files from the tree, quick open and search（42 文件；winc-app×16 winc-config×4 winc-editor×9 winc-i18n×6 winc-search×6 winc-server）
- `3bcd481c` feat: select the Python interpreter for a project（50 文件；winc-app×33 winc-config×3 winc-editor winc-i18n×4 winc-pty×9）

其余同类条目（非 feat）：`b8cdc2de`、`2bafa66f`、`c6d989a5`、`ab0c8e7e`、`47b83ae6`、`91338b41`、`402bc9fc`、`3ea656c4`、`d3993c7e`、`1107136e`、`1774cc9c`、`d4ec0674`、`465b1be5`、`979ba9f1`、`0e1e031d`、`66011dd6`、`550b5efa`、`8b0a9330`、`db4a5299`、`5005adf4`、`e29eed79`、`4bb8f441`、`7ca5817a`、`57ad004c`、`a714d8cd`、`ef9ed20e`、`61b7a946`、`f5727da9`、`801a5d36`、`b411edd2`、`5ce56b15`、`1866e218`、`eeefc2ad`、`16852275`、`7ece17d0`、`d369e5e9`、`37fe4af5`、`3151dee0`、`f79f2475`、`6e5d89be`、`800e8995`、`ac00e8bc`、`080eed9a`、`8d2afb17`、`04d71bc8`、`373cdc9c`、`880255aa`、`49cbd0d5`、`b8e27e5c`、`1a20a5a9`、`9eff1511`、`3ef7e24b`、`70d39de2`、`dd888895`、`33dd3f32`、`36dcf82e`、`c443fe93`、`3f03ff25`、`9694911d`、`b4a342fc`、`74573aef`、`4ef81fe9`、`4a501925`、`1d29dee0`、`da2439ef`

### 2.4 依赖上游窗口结构（暂缓，登记 E02 扩展）

- `b54f5000` feat: open a file or folder in a new window from the file tree：依赖窗口结构：新窗口打开
- `c4ac2ba0` fix: share language servers across windows：依赖窗口结构：跨窗口共享语言服务器
- `b34a24eb` feat: add a Reload Window command to the command palette：依赖窗口结构：Reload Window
- `ef7c443e` feat: add Reload All from Disk and Restart commands：依赖窗口结构：Reload All／Restart
- `d966bb1c` feat: move tabs to a new window：依赖窗口结构：标签移到新窗口

### 2.5 用户决定（原待决项）

| 决定 | 提交 | 内容 |
| --- | --- | --- |
| 已决：不取（品牌，用户决定） | `e5a577a3`、`29c77825` | docs: introduce CPUI, the name and sponsorship in the README；feat: add sponsorship links |
| 按 F18 核对（cla.yml、release-tag.yml、release.yml） | `54717e6c` | ci: run the cla and release workflows only in the main repository |
| 已决：不取（F20 待决登记；ARM64 客户端） | `f710085c` | feat: add Windows ARM64 (aarch64) client build and packaging support |
| 已决：不取（F20 待决登记；静态 CRT） | `4480c357` | build: link the Windows release runtime statically |
| 已决：不取（F20 待决登记；签名密钥环境） | `389a63be` | ci: keep signing keys and the drafts token in environments |
| 已决：不取（F20 待决登记；静态 CRT 含 .cargo/config.toml） | `c97ca6f3` | build: link the C runtime statically for every MSVC target |
| 已决：不取（F20 待决登记；appcast） | `b0a57f6f` | chore: pass target to Windows appcast test and wrap feed doc |
| 已决：不取（关闭入口走 F06／F07） | `a88d32b7` | fix: close the window with the close tab key on the start page |
| 按 F18 核对（release-macos.yml、release.yml） | `43355d47` | ci: choose the macOS runner for release builds |
| F13 分组 | `bff05288`（v0.2.145 已含）、`2627dea1`、`d0e27b56` | 已决：采用上游分组与提示；F13 改「上游等价」，fork 测试 `branch_ops_are_grouped_with_separators` 断言随之更新 |

### 2.6 排除（登记）

| 提交 | 内容 | 依据 |
| --- | --- | --- |
| `651ba850` | ci: keep pull requests without a linked issue or signed CLA as drafts | 排除（fork 无 drafts.yml）；CONTRIBUTING.md、pull_request_template.md hunk 可移植（文档） |
| `cfb90128` | ci: change draft state with a personal access token in the drafts workflow | 排除（fork 无 drafts.yml） |
| `df6455ec` | ci: use a classic token to change draft state | 排除（fork 无 drafts.yml） |
| `72e991ef` | ci: move macOS checks to another runner by label | 排除（E01；labels.json fork 不维护） |
| `97d636b3` | ci: name the Avrea runner in the workflow | 排除（E01；labels.json fork 不维护） |
| `5aaf56bb` | ci: keep the macOS lint on GitHub's runner | 排除（E01；labels.json fork 不维护） |
| `2f6ae692` | ci: move the macOS lint with the runner label | ci.yml 不取（E01） |
| `787faf5f` | chore: bump up to v0.2.441 | 不取（fork 自管 VERSION） |

## 3. 自有功能影响面

上游 v0.2.145..main 对 F 实现文件的改动量（+／−）与处理；逐 F 的合并前契约见 `fork-preservation.md`。

| F | 上游本轮改动 | 上游等价 | 风险 | 保留方式 |
| --- | --- | --- | --- | --- |
| F01／F21 | `winc.rs` 142／23，`lifecycle/window.rs` 117／59，`app.rs` 46／329，`input/mouse/target.rs` 118／22，`regions.rs` 4／8 | 无（E02） | 高：LSP 系列与窗口功能都改窗口交接所在文件 | 逐 hunk，交接相关保留 fork；窗口类功能暂缓 |
| F02／F03 | `mouse.rs` 38／7，`click.rs` 118／19，`drag.rs` 43／13，`wheel.rs` 124／101，`panel.rs` 69／64，`layout.rs` 12／1 | 无 | 中 | 逐 hunk |
| F04–F08 | `session.rs` 35／4，`files.rs` 81／88，`closing.rs` 80／17，`events.rs` 61／16，`startup.rs` 62／6，`lib.rs` 29／14，`backup.rs` 7／4，`workspace.ftl` 34／2 与 28／2 | 无 | 中高：10 余条提交改 `session.rs`／`files.rs` | 逐 hunk；a88d32b7 需核对 |
| F09–F12 | `commit/staging.rs`、`state.rs`、`actions.rs`、`winc-core/src/diff/staging.rs`、`winc-editor/src/git/commit.rs`、`pathspec.rs` 无改动；同目录 `commit/menu.rs` 82／7、`press.rs` 14／2 | 已是上游实现（11-30 阶段 1） | 低 | 同文件迁就 |
| F13 | `git/branch.rs` 21／2 | `BranchOp::CopyName`（bff05288）；本轮新增 `TagOp::CopyName` | 低 | 上游等价（采用上游分组与提示；测试断言更新） |
| F14 | `context_menu.rs` 167／15，`present.rs` 124／299，`run.rs` 107／10 | 无 | 中 | 保留 fork，逐 hunk |
| F15 | `editor/format.rs` 9／1 | 无 | 低 | 逐 hunk |
| F16 | `terminal.rs` 71／178 | 无 | 中：终端 dock 重构 | 逐 hunk |
| F17 | `snapshot/git.rs` 348／30，`snapshot/windows.rs` 92／163 | 无 | 中：测试基线变化 | 测试删除不取整条；`quiet` 保留 |
| F18 | `ci.yml` 34／6（5 条） | — | 低 | 不取（E01）；其他工作流按 F18 核对 |
| F19 | 无 | — | — | — |
| F20 | `release-windows.yml` 25／10，`release/windows` 51／16 | — | 低（本轮不取） | 保留；ARM64、静态 CRT、appcast、签名环境登记 E04 待决 |

LSP 在 `winc-app` 的接入（C2）触碰 `app.rs`、`lifecycle/*`、`input/*`、`keymap/*`、`winc.rs` 所在文件；与 F01／F06／F07／F21 的冲突点只有三处（F06 `finish_close`、F07 `advance_quit`、F01 `activate` 重置清单），其余为纯新增或同文件不同块。映射与风险见 [research/c2-lsp-mount-points.md](research/c2-lsp-mount-points.md)，落点见 `design.md` 第 4 节；按项目持有登记为 F22（候选）。

## 4. 冲突范围

整仓预演 `git merge-tree --write-tree --name-only HEAD upstream/main`：退出码 1，141 个冲突文件。承载 F 的冲突文件：`winc.rs`、`app.rs`、`lib.rs`、`app/lifecycle/{backup,closing,events,window}.rs`、`app/input/{actions,keyboard}.rs`、`app/input/mouse{,_click,_drag,_target}.rs`、`app/input/context_menu{,_menus,_present,_run}.rs`、`app/git.rs`、`app/git/{branch,changes,commit,worktree}.rs`、`app/git/commit/*`、`app/settings.rs`、`app/editor/format.rs`、`app/terminal.rs`、`app/workspace/{background_save,files}.rs`、`view/workspace.rs`、`view/workspace/panel.rs`、`theme.rs`、`keymap/action.rs`、`layout/settings.rs`、`locales/*/{git,settings}.ftl`、`app/snapshot/*`（19 个）、`.github/workflows/ci.yml`。其余为 winc-config、winc-core、winc-editor/git、winc-pty、winc-render、winc-syntax、winc-typeset 与 `release/`。

结论：整仓合并在本轮不采用；按功能移植不产生这组冲突。分组「取上游／保留 fork／手工三方」只在逐条移植时按 hunk 决定，记录在 `fork-preservation.md`。

## 5. 验证方案

| 改动类型 | 门禁 | 平台边界 |
| --- | --- | --- |
| 每条提交 | `cargo test -p <crate>` | 本机 Windows |
| 每批 | `cargo fmt --all --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace --no-fail-fast`，与 `target/baseline/test-02441.log` 比对 | Windows；Git Bash 测试 PATH 含 Git `cmd` 目录；临时仓库保持 LF |
| F 功能加载 | `cargo test -p winc-app -- --list` | Windows |
| F07／F08／F21 | 实际窗口关闭、进程退出、重启恢复、原生命中交接 | Windows 实机；离屏快照只覆盖绘制或请求 |
| Unix 分支 | `cargo check --target x86_64-unknown-linux-musl -p winc-app --all-targets` | 只编译；Unix／macOS 行为测试需对应环境 |
| `winc-lsp` | `cargo test -p winc-lsp`；Windows 作业对象与 Unix 进程组终止按平台 | 平台相关代码只在本机运行 |

## 6. 建议方案

| 方案 | 做法 | 工作量 | 风险 | 保全部 F |
| --- | --- | --- | --- | --- |
| **A（推荐）** | 11-30 阶段 2–4 先合回 `dev`；从 `dev` 建 `feat/upstream-02441-port`，按批次 A1（`winc-lsp`）→ A2（独立 crate）→ B1–B3 → C1（非窗口类）→ C2（LSP 在 winc-app）逐条 `git apply --reject`；窗口结构依赖 5 条暂缓登记 | 大：298 条，其中移植约 275 条，另 2.5 的 10 条不取 | 中：C 类 150 条与 F 同文件 | 是 |
| B | 并入 11-30 作为阶段 5 | 同上 | 任务周期长 | 是 |
| C | 整仓 `merge/upstream-main` | 141 个冲突文件 | 高，约 60 个承载 F | 否 |

2.5 的决定（品牌与 F20 五条不取、F13 采用上游分组与提示、a88d32b7 不取）已记入 `fork-preservation.md`；F13 的 fork 测试 `branch_ops_are_grouped_with_separators` 断言随上游分组更新。

## 7. 阶段 0 之后的实施结果

阶段 0（独立 crate 对齐 v0.2.441，B 组到 `d970d730^`）已合入 `feat/upstream-02441-port`，全量门禁 2443 passed / 0 failed，fmt、clippy、musl 检查通过。

`winc-app`／`winc-i18n` 侧逐提交 `git apply --check` 的结果见 `research/winc-app-port-block.md`：

| 项 | 数值 |
| --- | --- |
| 触碰 `winc-app`／`winc-i18n` 的提交 | 234／298 |
| 文件改动可应用 | 387／2382（16.3%） |
| 整条提交全部文件可应用 | 4（`2db8198c`、`a72d3ad6`、`8d2afb17`、`8bf787b7`，均已落地） |
| 部分可应用 | 116 |
| 无文件可应用 | 114 |

原因是 `winc-app` 的基线停在 v0.1.733 并叠加自有功能，上游在 `v0.1.733..v0.2.145` 之间已改为「一窗口一 `App`」并迁到 `cpui-render`（新增 273 个文件、修改 414 个）。本范围提交写在那套结构上，逐 hunk 移植需要先完成 E02 的取舍。

因此 2.x 的「可移植」条目只兑现了 crate 侧（阶段 0）与 4 条全部可应用的提交；`winc-app` 侧 230 条按下列之一处理：

| 方案 | 做法 | 前置 |
| --- | --- | --- |
| A 迁移 `winc-app` 到上游结构 | `winc-app` 对齐 v0.2.441，F01–F08、F21 重做为补丁；之后本范围提交逐条落地 | 放弃 E02；11-27 承载该迁移 |
| B 登记缺口 | `winc-app` 停留当前基线；本范围 `winc-app` 侧改动登记 E08 | 无 |
| C 逐功能改写 | 只挑 feat 条目按 fork 结构改写，每条 0.5–2 天 | 无 |
