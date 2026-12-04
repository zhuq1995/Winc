# 上游 v0.1.970 → v0.2.145 的 no-merge 提交分类

只读调查。范围 `v0.1.970..upstream/main`，共 231 个提交。

## 1. 结论

| 项 | 结果 |
| --- | --- |
| 提交总数 | 231，全部是 no-merge 提交（`git rev-list --count` 与 `--no-merges` 同为 231） |
| 分类计数 | A 96、B 98、C 21、D 6、E 10 |
| A 类文件面 | 909 次文件改动，去重 500 个文件；其中 52 个与 fork 已改文件相同 |
| 最大单一工作块 | winc-syntax DFA/语言定义迁移：A 类 #13–#21、#23、#24、#128、#198、#202、#209 共 15 条，整组不可拆（#22 属 B 类，必须同批） |
| 有软依赖的 A 类 | #51（依赖 B 类通知 API）、#55（依赖 B 类 App 内主题列表），单独应用编译不过，建议暂缓 |
| 与 CPUI 的关系 | 上游 #12、#134 引入 CPUI 0.1；fork 无 cpui 依赖。与渲染相关的 A 类提交（#151、#165、#183、#185、#187、#188、#192）全部早于 #134，可落在 fork 的 `crates/winc-render` 上 |
| 旧移植提交 | fork 之前移植的 8 个上游提交全部早于 v0.1.970，本轮无需处理 |

## 2. 基线

| 对象 | 值 | 说明 |
| --- | --- | --- |
| fork | `091f8fb7`（dev） | 落后 799 个提交 |
| 目标 | `4b821907d6c1003ec690e5d8d50fdc148f6138dc` | `upstream/main`，tag `v0.2.145` |
| 起点 | `b16b8282d8cbdbe6b7a2ec3e5e1d893231bf9fdf` | tag `v0.1.970`（annotated tag 对象 `e303d102`） |
| 真实合并基点 | `e7d6fefb` | tag `v0.1.733`；dev 不含上游历史 |
| fork 自有差异 | 362 个文件 | `git diff --name-only e7d6fefb dev` |
| 上游净差异 | 1035 个文件 | `git diff --name-only v0.1.970 upstream/main`；按提交累计去重为 1052 个 |

## 3. 分类口径

窗口层（判 B 的第一依据）指以下路径，命中任意一个即不属 A 类：

```
crates/winc-app/src/winc.rs          crates/winc-app/src/winc/**
crates/winc-app/src/app.rs           crates/winc-app/src/app/lifecycle/**
crates/winc-app/src/app/input/**     crates/winc-app/src/view/workspace/**
crates/winc-app/src/layout.rs        crates/winc-app/src/layout/workspace/**
crates/winc-app/src/lib.rs
```

`layout/settings/**`（设置页排版）与 `app/workspace/**`（工作区状态）按非窗口层处理，命中的提交仍可属 A。

| 类 | 含义 | 判定 |
| --- | --- | --- |
| A | 可移植 | 不触窗口层；不依赖上游单窗口/多窗口结构；不属 Git/暂存路径；不与 F01–F21 同一行为 |
| B | 依赖窗口/应用结构 | B1：触窗口层文件或引用 `WindowKey`/`Request`/新 App 字段；B2：依赖 CPUI 渲染层（fork 无 `cpui-*` 依赖） |
| C | Git / 暂存子系统 | `app/git*`、`view/git*`、`winc-editor/src/git*`、`winc-core/src/diff*`、`app/diff*`、`winc-editor/src/diff_view*`。组内再分「暂存相关」与「Git 其他」 |
| D | 与自有功能重叠 | 命中 F09–F14（Git 菜单/暂存/复制名）或 F01–F08、F21 的同一行为 |
| E | 排除登记 | CI/issue 模板、发布与打包脚本、许可、语言文档安装页 |

表内 `#` 是 `git log --no-merges` 倒序序号（1 = 最新）。`fork 同文件` 是该提交改动的文件里同时出现在 `git diff --name-only e7d6fefb dev` 中的个数，用于预判冲突。

## 4. 总表

### A 类：可移植（不触窗口层，可独立编译）（96 条）

| # | 提交 | 日期 | 类型 | 标题 | 关键文件 | fork 同文件 | 备注 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 9b2aa476 | 2026-11-29 | fix | keep checking the terminal's foreground process after it changes | winc-pty/helper.rs, winc-pty/tests | 1 | winc-pty 前台进程检查；fork 已改 helper.rs |
| 3 | c05e858b | 2026-11-29 | fix | keep desktop icons in place when saving files on Windows | winc-backend/fs×2, winc-backend/local×2, winc-backend/Cargo.toml 等 4 组 | 0 | winc-backend 保存文件不移动桌面图标 |
| 6 | 01c1919f | 2026-11-29 | feat | remember SSH login passwords for remote hosts | app/settings×3, app/snapshot×3, app/remote×2 等 17 组 | 11 | SSH 密码记忆，新增 credentials 模块 + 设置页 |
| 7 | 0c9f1f43 | 2026-11-29 | fix | show PDF pages sooner after scrolling | app/preview×2, app/snapshot, view/preview 等 4 组 | 0 | PDF 滚动后更快出页 |
| 9 | f8c96aba | 2026-11-29 | test | write the script path in full in the virtual environment test | app/terminal | 0 | 仅测试 app/terminal/run/tests.rs |
| 11 | d850a96c | 2026-11-29 | chore | track the winc run configuration in the repository | .gitignore, .winc/run.json | 0 | .winc/run.json 纳入仓库 |
| 13 | 88dfeea6 | 2026-11-29 | perf | accelerate DFA scans and trim per-token work in the lexer | winc-syntax/dfa, winc-syntax/dfa.rs, winc-syntax/languages 等 4 组 | 0 | DFA 扫描加速（winc-syntax/dfa） |
| 14 | 37fdbdcd | 2026-11-29 | perf | compress rule data and use dense tables only for core languages | winc-syntax/languages×22, xtask/src×3, winc-syntax/dfa×2 等 8 组 | 0 | 规则数据压缩 + 核心语言稠密表 |
| 15 | 9bf97a05 | 2026-11-29 | perf | skip state scans for languages without multi-line structures | winc-syntax/dfa, winc-syntax/dfa.rs, xtask/src | 0 | 无多行结构语言跳过状态扫描 |
| 16 | e6396609 | 2026-11-29 | refactor | generate language metadata from definitions and remove the old lexer | winc-syntax/languages×76, winc-syntax/lexer×9, winc-syntax/lang×6 等 13 组 | 11 | 语言元数据生成并删除旧 lexer（104 文件，整组替换） |
| 17 | b49925eb | 2026-11-29 | feat | port stylesheet and markup languages to definitions | winc-syntax/languages×38, winc-syntax/lexer×3, xtask/src×3 等 9 组 | 5 | 样式/标记语言迁到 definitions |
| 18 | 48667c3a | 2026-11-29 | feat | port config, data, log and diff formats to definitions | winc-syntax/languages×33, winc-syntax/dfa×2, winc-syntax/lang×2 等 6 组 | 2 | 配置/数据/日志/diff 格式迁移 |
| 19 | 219294ee | 2026-11-29 | feat | port scripting languages to definitions | winc-syntax/languages×68, winc-syntax/lang×5, winc-syntax/lexer×2 等 6 组 | 4 | 脚本语言迁移 |
| 20 | fd381ec6 | 2026-11-29 | feat | port C-family, JVM and other compiled languages to definitions | winc-syntax/languages×55, winc-syntax/lang×5, winc-syntax/dfa×2 等 6 组 | 3 | C 系/JVM 等编译语言迁移 |
| 21 | 7475797f | 2026-11-29 | feat | port HTML, Vue, Shell and JSX to the compiled lexer | winc-syntax/languages×23, winc-syntax/lang×3, winc-syntax/dfa×2 等 8 组 | 3 | HTML/Vue/Shell/JSX 迁移到编译 lexer |
| 23 | 56138274 | 2026-11-29 | feat | share base mode DFAs between layered syntax modes | winc-syntax/dfa×3, winc-syntax/languages×3, xtask/src×3 等 4 组 | 0 | 分层语法共享基础模式 DFA |
| 24 | d67fd053 | 2026-11-29 | feat | add a compiled DFA lexer prototype for seven languages | winc-syntax/languages×23, xtask/src×4, winc-syntax/dfa×3 等 12 组 | 4 | 七语言 DFA 原型（整组起点） |
| 26 | 794c5660 | 2026-11-29 | fix | keep the tree on the symlink a file was opened through | app/snapshot, app/workspace, winc-editor/document.rs 等 5 组 | 1 | 文件树保持打开时的符号链接 |
| 27 | bfab3779 | 2026-11-29 | test | move the Git settings page test into its own file | app/snapshot×2 | 1 | Git 设置页测试拆到独立文件 |
| 30 | fd76f03d | 2026-11-29 | test | check the returned string before reading it in the accessibility tests | macos/accessibility | 0 | macOS 无障碍测试修正 |
| 34 | 95253c84 | 2026-11-29 | docs | document the find window state and the match cursor | app/editor, winc-editor/editing, winc-search/matcher.rs | 0 | find 状态文档（app/editor/find.rs 注释） |
| 35 | 66e34f19 | 2026-11-29 | fix | keep rooted paths without a drive and expect wire paths in the watch tests | winc-backend/host_path, winc-backend/host_path.rs, winc-server/host.rs 等 4 组 | 0 | host_path 根路径 + watch 测试 |
| 36 | c3530cff | 2026-11-29 | feat | drop the experimental label from Vim mode | winc-i18n/locales×2 | 2 | 去掉 Vim 实验标签（仅 locale） |
| 37 | 405047cb | 2026-11-29 | fix | keep the find window on a match reached outside it | app/editor, app/snapshot | 0 | find 窗口跟随外部命中的匹配 |
| 39 | 1cffc355 | 2026-11-29 | perf | count cross-line find matches in time slices | winc-editor/editing | 0 | 跨行匹配分片计数（winc-editor 搜索） |
| 41 | 616d096e | 2026-11-29 | feat | move the stored find matches to reach any match | winc-editor/editing×2, app/editor, view/overlays.rs 等 4 组 | 0 | 存量匹配可跳转（winc-editor + view/overlays） |
| 42 | 5f4177c7 | 2026-11-29 | feat | count every find match past the stored ones | winc-editor/editing×2, app/editor, view/overlays.rs 等 5 组 | 0 | 统计超出存量的匹配（winc-editor + winc-search） |
| 43 | f4091207 | 2026-11-29 | fix | draw zero-width find matches in diffs and the markdown preview | view/diff×2, app/git, app/preview 等 5 组 | 2 | 零宽匹配绘制（view/diff + view/preview） |
| 44 | 7ffad979 | 2026-11-29 | fix | find zero-width regex matches in the find bar | winc-editor/editing×2, app/editor, app/snapshot 等 8 组 | 2 | 零宽正则（app/vim.rs + view/editor/area/line.rs） |
| 47 | 25de9862 | 2026-11-29 | feat | move through Git logs and read-only previews with Vim keys | app/snapshot×3, winc-i18n/locales×2, app/vim | 0 | Vim 键位走 Git 日志与只读预览 |
| 48 | 07317e0c | 2026-11-29 | feat | use Vim mode in the editable Markdown preview | app/preview×2, app/snapshot×2, app/vim×2 等 5 组 | 2 | 可编辑 Markdown 预览用 Vim（app/vim.rs 根） |
| 49 | a120677e | 2026-11-29 | feat | create, rename, delete and search files from the tree with Vim keys | app/snapshot×2, winc-i18n/locales×2, app/vim | 0 | 文件树 Vim 增删改名搜索 |
| 51 | 0ca8d6f5 | 2026-11-29 | fix | report failed operations as corner notices instead of status messages | app/git×2, app/preview, app/preview.rs 等 8 组 | 1 | 失败操作改角标通知（app/settings.rs + app/git/blame.rs） |
| 55 | 0dd2019c | 2026-11-29 | test | pin the appearance and compare canonical paths in the theme tests | app/snapshot | 0 | 主题测试固定外观与规范路径 |
| 59 | a2dc820d | 2026-11-29 | test | click the blank tree area in the pending chord test | app/snapshot | 1 | 待定 chord 测试点击空白树区 |
| 65 | 83274621 | 2026-11-28 | fix | leave single tildes next to CJK punctuation as written | winc-preview/markdown×2 | 0 | 单个波浪号在 CJK 标点旁（winc-preview） |
| 73 | dd7a4018 | 2026-11-28 | fix | grow the Markdown drop slot as the blocks make room | app/snapshot×2, app/preview, view/preview 等 5 组 | 1 | Markdown 拖放槽随块增高（winc-typeset + view/preview） |
| 78 | 1efa863c | 2026-11-29 | feat | parse a user theme file into a palette | winc-i18n/locales×2, theme.rs, theme/custom.rs 等 4 组 | 1 | 用户主题解析成调色板（theme.rs + theme/custom.rs） |
| 79 | 5deb948e | 2026-11-29 | refactor | keep the base colors of each built-in theme | theme.rs, theme/list.rs, theme/palettes.rs 等 6 组 | 1 | 内置主题基色（theme/*） |
| 89 | e6609c07 | 2026-11-28 | fix | fit the terminal cursor to the text instead of the whole row | app/snapshot, view/terminal | 1 | 终端光标贴合文本（view/terminal/grid.rs） |
| 91 | c9c1f37b | 2026-11-28 | refactor | move the settings description layout into the controls module | layout/settings, layout/settings.rs | 2 | 设置说明布局移入 controls（layout/settings） |
| 92 | dd16fd4b | 2026-11-28 | feat | report when a terminal program has not chosen a cursor style | winc-pty/term×3, winc-pty/protocol×2, view/terminal 等 5 组 | 1 | 终端程序未选光标样式（winc-pty + view/terminal） |
| 94 | 6ab6206d | 2026-11-28 | refactor | split session serialization and restore tests to stay within file limits | app/snapshot×3, winc-config/state, winc-config/state.rs | 1 | 会话序列化/恢复测试拆分（winc-config/state + app/snapshot） |
| 96 | 1c2086fb | 2026-11-28 | feat | refine markdown drag card and drop indicator | app/snapshot×2, app/animation.rs, app/preview 等 4 组 | 0 | Markdown 拖拽卡片与落点（app/preview + view/preview） |
| 98 | 3a506cc0 | 2026-11-28 | fix | let emphasis next to CJK punctuation open and close | winc-preview/markdown×5, winc-preview/markdown.rs | 0 | CJK 标点旁强调符（winc-preview） |
| 101 | 82e5c09a | 2026-11-28 | fix | keep programs that leave the console running when a Windows terminal closes | winc-pty/helper×2, winc-pty/helper.rs, winc-pty/tests | 2 | Windows 终端退出后进程收尾（winc-pty） |
| 104 | 680d3458 | 2026-11-28 | fix | keep background pane tabs out of the window caption on hover | app/snapshot, app/workspace | 0 | 后台面板标签不进窗口标题（app/workspace + snapshot） |
| 106 | c3741eb7 | 2026-11-28 | fix | stop word moves at word ends and split CJK from Latin words | winc-core/editing×3, field.rs, field/tests.rs 等 4 组 | 1 | 词移动止于词尾、CJK 与拉丁分词（app/field.rs + winc-core/editing） |
| 109 | 81f17120 | 2026-11-28 | test | make the server start failure test independent of PATH | winc-server/tests | 0 | 服务端启动失败测试（winc-server/tests） |
| 110 | b508faf5 | 2026-11-28 | fix | refuse Markdown drops that would change the document structure | app/preview×5, app/snapshot×2, winc-i18n/locales×2 | 0 | 拒绝会改结构的 Markdown 拖放（app/preview + snapshot） |
| 112 | d22513d5 | 2026-11-28 | test | keep line counts out of the button slide test | app/snapshot | 0 | 行数不进按钮滑动测试（snapshot 单文件） |
| 113 | edbc3e0d | 2026-11-28 | fix | end a text drag when an edit changes the document | app/editor, app/snapshot | 0 | 编辑改动结束文本拖拽（app/editor + snapshot） |
| 119 | 62406cbf | 2026-11-28 | refactor | move the Markdown drag rewrite into its own module | app/preview×3 | 0 | Markdown 拖拽改写独立模块（app/preview） |
| 121 | 0a7cf5dc | 2026-11-28 | refactor | read local PDFs once on Windows for the document and its outline | app/preview, winc-preview/pdf, winc-preview/pdf.rs | 0 | Windows 下本地 PDF 只读一次（winc-preview/pdf + app/preview） |
| 126 | 485a7c61 | 2026-11-28 | fix | brighten comments and line numbers in Dusk instead of adding One Dark | app/snapshot×3, winc-i18n/locales×2, theme.rs 等 7 组 | 5 | Dusk 提亮注释/行号并删 One Dark（theme + view/diff + view/git/merge），须后于 143 |
| 128 | 409ad91a | 2026-11-28 | feat | highlight .axaml files as XML | winc-syntax/lang×2, release/windows, shell_integration/registry.rs 等 4 组 | 2 | .axaml 高亮为 XML（winc-syntax/lang + theme/kinds + shell_integration） |
| 129 | ea8f6230 | 2026-11-28 | fix | say the split preview position applies to every split preview | winc-i18n/locales×2 | 2 | split preview 位置说明（仅 locale） |
| 130 | 06c3f6c0 | 2026-11-28 | refactor | find wide-character spans with cell_chars | app/terminal | 0 | 全角字符 cell_chars 查找（app/terminal） |
| 135 | ea97756c | 2026-11-28 | fix | simplify wide-character boundary snapping and cover word fallback | app/terminal×3 | 0 | 全角边界吸附与词回退（app/terminal） |
| 137 | b705c164 | 2026-11-28 | fix | keep previewed PDFs writable on Windows | app/snapshot, winc-preview/pdf, winc-preview/pdf.rs | 0 | Windows 预览 PDF 可写（winc-preview/pdf） |
| 138 | 2c93a8aa | 2026-11-27 | fix | keep terminal selection on whole wide characters | app/terminal×3 | 0 | 终端选区按全角字符（app/terminal） |
| 143 | d1a8451b | 2026-11-27 | feat | add the One Dark theme | app/snapshot×3, winc-i18n/locales×2, theme.rs 等 7 组 | 5 | 新增 One Dark 主题（theme/* + view/diff + app/snapshot/settings） |
| 149 | d3efb148 | 2026-11-26 | refactor | regroup settings and tighten their descriptions | app/snapshot×2, winc-i18n/locales×2, layout/settings 等 4 组 | 4 | 设置项重新分组与说明收紧（layout/settings + locale + snapshot） |
| 151 | b13a3284 | 2026-11-26 | feat | draw font ligatures in the editor | view/editor×2, winc-config/config×2, winc-i18n/locales×2 等 10 组 | 9 | 编辑器字体连字（winc-render/text + draw/frame + app/settings） |
| 153 | ea247940 | 2026-11-26 | fix | split panes only when dropping near their edge | app/snapshot×2, app/workspace×2, app/terminal | 0 | 靠近边缘才分屏（app/terminal + app/workspace） |
| 162 | 2e55950d | 2026-11-26 | test | wait for the paced stream to start before checking that it stops | winc-server/tests | 0 | 服务端启动失败测试（winc-server/tests） |
| 165 | dfd68bd4 | 2026-11-26 | fix | follow the fontconfig fallback order for default fonts on Linux | winc-render/text×5, winc-render/text.rs | 3 | Linux 字体 fontconfig 回退顺序（winc-render/text/font.rs），须后于 187/188 |
| 169 | c8dab023 | 2026-11-26 | fix | keep typewriter scrolling past the end when the file changes on disk | app/scroll, app/snapshot | 0 | 文件在磁盘变化时打字机滚动（app/scroll + snapshot） |
| 170 | cce6182d | 2026-11-26 | fix | open PDFs on remote hosts in the preview | winc-preview/pdf×3, app/snapshot×2, winc-i18n/locales×2 等 6 组 | 1 | 远程主机 PDF 预览（winc-preview/pdf + app/preview） |
| 171 | ce530cb4 | 2026-11-26 | fix | scroll the sheet tabs when they do not fit | app/preview, app/snapshot, view/preview 等 4 组 | 1 | 表格分页标签滚动（winc-editor/document.rs + view/preview） |
| 175 | 711ba2ff | 2026-11-26 | test | find the first python on PATH without scanning it | winc-pty/tests | 1 | 测试找 PATH 首个 python（winc-pty/tests/windows.rs） |
| 176 | c32af935 | 2026-11-26 | fix | paste web content as plain text in the Markdown editor | app/editor, app/preview, app/snapshot | 0 | 网页内容按纯文本粘贴（app/editor + app/preview + snapshot） |
| 177 | 6533bd00 | 2026-11-26 | fix | keep the markdown format toolbar in place while its buttons are clicked | app/preview×2, app/snapshot, view/preview | 0 | Markdown 工具栏点击时保持位置（view/preview + app/preview） |
| 178 | 86d81b28 | 2026-11-26 | test | ignore bash setpgid warnings in every shell output check | winc-pty/tests | 1 | 测试忽略 bash setpgid 警告（winc-pty/tests/shells.rs） |
| 179 | 78b7c1cf | 2026-11-26 | test | expect Windows quoting for local dropped paths on Windows | app/terminal | 0 | Windows 本地拖放路径引号测试（app/terminal 测试） |
| 181 | 4f76d151 | 2026-11-26 | fix | keep local markdown reparses equal to a full parse | winc-preview/markdown×3, app/preview×2, winc-editor/document×2 等 6 组 | 2 | 本地 Markdown 重解析等于全量解析（typeset + editor/document） |
| 182 | 0a2d67e7 | 2026-11-26 | fix | map live preview positions through the first edit since the last parse | app/preview×3, winc-preview/markdown×3, app/snapshot 等 11 组 | 5 | 实时预览位置映射（typeset + app/preview） |
| 183 | 41c02b68 | 2026-11-26 | fix | derive bold faces from the font's own weights | winc-render/text×6, view/terminal, winc-render/draw 等 4 组 | 7 | 粗体字重取自字体本身（render/draw/frame + text） |
| 185 | 694bdab6 | 2026-11-26 | fix | release the pattern returned by each fontconfig match | winc-render/text | 0 | fontconfig 匹配释放（render/text/font.rs） |
| 187 | d99a144e | 2026-11-26 | refactor | keep fontconfig behind one module on every platform | winc-render/text×6, winc-render/Cargo.toml, winc-render/text.rs | 2 | fontconfig 收敛到单一模块（render/text/font.rs） |
| 188 | 82b10827 | 2026-11-23 | feat | resolve Linux fonts through the safe fontconfig wrapper | winc-render/text×9, Cargo.lock, winc-render/Cargo.toml 等 4 组 | 3 | Linux 字体走安全 fontconfig 封装（render/text/font） |
| 189 | 7d9ef68c | 2026-11-26 | perf | add block-level incremental markdown reparsing | winc-preview/markdown×3, app/preview×2, app/snapshot 等 6 组 | 3 | 块级增量 Markdown 重解析（typeset + app/preview + view/preview） |
| 190 | dff39585 | 2026-11-26 | perf | refresh nearby blocks and patch single edited blocks in place | app/preview×2, view/preview×2, app/snapshot | 2 | 附近块刷新与单块原位修补（typeset + view/preview） |
| 191 | 3dd72d7c | 2026-11-26 | perf | avoid redundant allocations in markdown table and code layout | winc-preview/markdown×2, winc-typeset/memo.rs, winc-typeset/raw.rs 等 5 组 | 2 | 表格与代码布局去冗余分配（typeset） |
| 192 | 851fa3e3 | 2026-11-26 | fix | use real bold font weights when available | winc-render/text×4, view/terminal, winc-render/draw 等 4 组 | 6 | 真实粗体字重（render/draw/frame + text），与 183 成对 |
| 193 | b3e27843 | 2026-11-26 | fix | stabilize live markdown caret and source mapping during editing | winc-preview/markdown×3, app/preview, app/snapshot 等 7 组 | 2 | 实时 Markdown 光标与源映射稳定（typeset + app/preview） |
| 198 | 0debd284 | 2026-11-25 | refactor | tidy lexer comments and assert the carried string encoding | winc-syntax/lexer×2, winc-syntax/lexer.rs | 1 | lexer 注释整理与字符串编码断言（winc-syntax/lexer.rs） |
| 201 | 3d14d5d1 | 2026-11-25 | test | expect the native path separator in the compare tab title | app/snapshot | 0 | 比较标签标题用本机分隔符（snapshot 测试） |
| 202 | 83cfc328 | 2026-11-25 | fix | carry Nix interpolations across lines and bound \u{...} escapes | winc-syntax/lexer×4, winc-syntax/lang, winc-syntax/lang.rs 等 4 组 | 3 | Nix 插值与 \u{...} 边界（winc-syntax/lang） |
| 205 | 8e9607a8 | 2026-11-25 | feat | let wide preview tables use the margins beside the text | view/preview×3, app/preview×2, app/snapshot 等 6 组 | 2 | 宽表格用文本两侧留白（typeset + view/preview） |
| 209 | 78803195 | 2026-11-25 | fix | keep Nix indented strings open across escapes and treat $$ as literal | winc-syntax/lang×4, winc-syntax/lexer×2, winc-syntax/lang.rs 等 5 组 | 6 | Nix 缩进字符串与 $$ 字面量（winc-syntax/lang） |
| 218 | 7da6b8a6 | 2026-11-25 | fix | copy version and system information from the version in About | layout/settings×2, system/info×2, winc-i18n/locales×2 等 12 组 | 6 | 关于页复制版本与系统信息（app/settings + layout/settings/about + system/info + macos/window + .github） |
| 219 | b78919f5 | 2026-11-25 | fix | preserve focus when clicking terminal panel controls | app/snapshot×2, app/terminal | 1 | 点击终端面板控件保留焦点（app/terminal + snapshot） |
| 222 | e0a199a8 | 2026-11-25 | docs | clarify terminal session ownership | app/terminal, app/terminal.rs | 1 | 终端会话归属注释（app/terminal.rs） |
| 227 | f827885d | 2026-11-25 | fix | address system information CI failures | app/snapshot, layout/settings, layout/settings.rs 等 4 组 | 2 | 系统信息 CI 失败修正（layout/settings/about + system/info） |
| 230 | 41bf3a61 | 2026-11-25 | feat | add system info copy for bug reports | layout/settings×2, winc-i18n/locales×2, .github/ISSUE_TEMPLATE 等 8 组 | 5 | 关于页系统信息复制（app/settings + layout/settings + system/info + .github） |

### C 类：Git / 暂存子系统（随「暂存归上游」一起处理）（21 条）

| # | 提交 | 日期 | 类型 | 标题 | 关键文件 | 备注 |
| --- | --- | --- | --- | --- | --- | --- |
| 4 | be1621b7 | 2026-11-29 | feat | add the folder menu to repository rows in the commit view | app/input×4, app/snapshot | 提交视图仓库行文件夹菜单（触 input/context_menu） |
| 5 | 7c3782c7 | 2026-11-29 | feat | mark unsaved changes in the gutter | winc-i18n/locales×4, app/snapshot×2, winc-config/config×2 等 11 组 | gutter 未保存标记，改 app/git/changes.rs 与 view/git/changes.rs |
| 28 | e14fc401 | 2026-11-29 | feat | add a setting to trust all repositories | winc-i18n/locales×4, app/settings×2, app/snapshot×2 等 9 组 | 信任全部仓库，改 app/git.rs + winc-editor/git/trust.rs |
| 29 | 1766bfbb | 2026-11-29 | fix | ask again to trust a repository once another alert closes | app/snapshot×2, app/git.rs, app/lifecycle | 信任重问，改 app/git.rs + lifecycle/events.rs |
| 67 | d52c3af3 | 2026-11-28 | fix | find the group of a commit row quickly and keep command clicks on the other row selected | app/git×3, app/snapshot×3, view/git×2 | 提交行分组查找（app/git/commit/list.rs） |
| 69 | a0a67681 | 2026-11-28 | fix | tidy the diff split comments and compare thumb ends with a tolerance | app/diff, app/diff.rs, app/snapshot | diff 分割注释与拇指容差（app/diff.rs） |
| 82 | de1c1374 | 2026-11-28 | feat | keep row buttons at home and hide them while a full name is shown | view/git×6, app/git×3, app/snapshot×3 等 6 组 | 行内按钮位置与整名隐藏（view/git + app/git/commit/list.rs），涉 F10 按钮 |
| 87 | 389dc540 | 2026-11-28 | feat | let the side-by-side layout take a left/right share | app/snapshot×8, app/diff×4, app/git×3 等 6 组 | 并排布局左右占比（app/diff + app/git/log/tree.rs） |
| 116 | 06bbfaef | 2026-11-28 | feat | count changed lines in the background and let them be turned off | app/snapshot×4, view/git×3, winc-editor/git×3 等 13 组 | 后台统计改动行数（app/git + settings + winc-editor/git/line_counts） |
| 125 | d0f4d0f0 | 2026-11-28 | fix | keep both sides aligned when folding code in a diff | winc-editor/diff_view×3, winc-editor/editing×2, app/diff 等 8 组 | diff 折叠时两侧对齐（app/diff + winc-editor/diff_view + view/diff） |
| 139 | dde75968 | 2026-11-27 | feat | show line counts in the commit panel | view/git×3, winc-editor/git×2, app/snapshot 等 4 组 | 提交面板行数（view/git + app/snapshot + winc-editor/git） |
| 141 | bc0926ad | 2026-11-27 | refactor | keep the shared diff ribbon path when both ends match | app/snapshot, view/diff.rs | diff 缎带共享路径（view/diff） |
| 172 | e620c2d5 | 2026-11-26 | docs | tidy comments on format tool selection | winc-editor/tools×4, app/editor×2, app/git 等 6 组 | 格式化工具选择注释（app/git + config） |
| 173 | 69ca7809 | 2026-11-26 | fix | stop asking to trust user-level hooks on remote repositories | app/git×4, app/snapshot×2, winc-editor/git×2 等 6 组 | 远程仓库不问用户级 hooks（app/git + winc-editor/git） |
| 174 | 714f3fcd | 2026-11-26 | perf | choose format tools in the background | winc-editor/tools×4, app/editor×2, app/snapshot×2 等 9 组 | 后台选格式化工具（app/git + config + editor tools） |
| 186 | eedd72f5 | 2026-11-26 | feat | show commit details on hover and open commit changes in a tab | app/git×8, app/snapshot×2, view/git×2 等 10 组 | 提交详情悬浮与变更开标签（view/git + app/git + locale） |
| 195 | ce058d51 | 2026-11-25 | feat | generate commit messages with a configurable model | winc-i18n/locales×8, app/git×7, app/input×4 等 26 组 | AI 生成提交信息（input + lifecycle + app/git + config + ai tools） |
| 197 | f547b9ad | 2026-11-25 | feat | add a git panel and commit history in the commit view | app/git×18, app/input×11, app/snapshot×9 等 34 组 | 提交视图 Git 面板与提交历史（93 文件） |
| 212 | a601a7b0 | 2026-11-25 | fix | find nested repositories and let repositories be added or removed by hand | winc-i18n/locales×6, app/git×5, app/input×3 等 17 组 | 手工增删仓库与嵌套仓库（input + app/git + settings + config + editor/git） |
| 216 | 2897f799 | 2026-11-25 | feat | act on changes in any repository from the commit view and keep row buttons in one order | app/git×7, app/snapshot×7, view/git×7 等 9 组 | 任意仓库的变更操作（app.rs + input + view/workspace + view/git + app/git） |
| 228 | 33b268e5 | 2026-11-25 | fix | show file history for files in any repository of the folder | app/git×2, app/git.rs, app/input 等 4 组 | 任意仓库文件历史（app/git + snapshot + input） |

### D 类：与自有功能 F01–F21 重叠（保留 fork 行为）（6 条）

| # | 提交 | 日期 | 类型 | 标题 | 关键文件 | 备注 |
| --- | --- | --- | --- | --- | --- | --- |
| 83 | 5b4574e2 | 2026-11-28 | fix | keep the two rows of a partly staged file apart in the staging view | app/git×5, view/git×4, app/snapshot×3 等 4 组 | 部分暂存的两行分开（view/git + app/git/commit/list.rs），属 F11 行为 |
| 117 | 6dc616e9 | 2026-11-28 | test | cover committing deletions staged in the terminal | app/git, app/snapshot, winc-editor/git 等 4 组 | 终端暂存的删除可提交（测试），属 F09 行为 |
| 131 | 927341c5 | 2026-11-28 | fix | commit deletions that are already staged | app/git, winc-editor/git.rs | 已暂存删除的提交（app/git），属 F09 提交语义 |
| 167 | bf1922ce | 2026-11-26 | fix | roll back only unstaged changes from the tree and tab menus in the staging view | app/git×2, app/snapshot×2, app/input | 只回滚未暂存改动（app/git + input/context_menu），撞 F11/F12 回滚语义 |
| 196 | fbc2dce2 | 2026-11-26 | fix | expect the copied name in the branch menu counts | app/git, app/snapshot | 分支菜单计数期望复制名（app/git/branch.rs + snapshot），F13 已实现 |
| 217 | bff05288 | 2026-11-25 | feat | copy a branch name from its context menu | app/git×2, winc-i18n/locales×2, app/snapshot | 分支菜单复制分支名（app/git + locale），F13 已实现 |

### B 类：依赖窗口/应用结构（本轮不移植）（98 条）

| # | 提交 | 日期 | 类型 | 标题 | 关键文件 | 备注 |
| --- | --- | --- | --- | --- | --- | --- |
| 2 | cf7760d1 | 2026-11-29 | feat | copy images to the clipboard from previews and the file tree | app/input×5, winc-i18n/locales×4, app/preview×3 等 12 组 | winc.rs + app/input + macOS pasteboard |
| 8 | 426b4a91 | 2026-11-29 | feat | search only open files and untitled documents in the sidebar | winc-editor/workspace×3, app/input×2, app/snapshot×2 等 12 组 | 侧栏只搜已打开文件，改 layout/workspace/panel.rs + app.rs |
| 10 | 7b2ca093 | 2026-11-29 | feat | run the current Python or shell script in the terminal | app/input×5, winc-i18n/locales×4, app/terminal×2 等 20 组 | 终端运行当前脚本，改 app.rs + layout.rs |
| 12 | ebae6f7d | 2026-11-29 | build | update cpui-render and cpui-icons to 0.1.1 | Cargo.lock | cpui-render/icons 0.1.1，fork 无 cpui 依赖 |
| 22 | 6eaea22d | 2026-11-29 | perf | feed the compiled lexer UTF-8 text and reuse its buffers | release/windows×2, winc-syntax/languages×2, app/git 等 11 组 | UTF-8 喂给编译 lexer，附带 5 处调用点含 view/workspace/search_dialog.rs |
| 25 | dd4d7503 | 2026-11-29 | fix | keep the remembered symlink across in-file jumps and renames | app/workspace×3, app/input×2, app/snapshot 等 7 组 | 符号链接记忆，改 app/input/actions.rs |
| 31 | a26606c4 | 2026-11-29 | feat | share the selected text through the Linux primary selection | app/snapshot×2, app.rs, app/editor 等 6 组 | Linux primary selection，改 app.rs + lifecycle |
| 32 | 726c8424 | 2026-11-29 | feat | expose the selected text to macOS accessibility clients | app/lifecycle×2, app/snapshot×2, app.rs 等 10 组 | macOS 无障碍选区，改 app.rs + macos/* |
| 33 | 54029a40 | 2026-11-29 | fix | mark find matches only in the searched document | view/editor×2, app.rs, app/snapshot | find 只在被搜文档标记，改 app.rs |
| 38 | dd0f87f6 | 2026-11-29 | refactor | follow the find range the view drew instead of computing it in the app | app.rs, app/diff, app/editor 等 10 组 | find range 由 view 决定，改 app.rs + view/diff.rs |
| 40 | e20a9217 | 2026-11-29 | feat | keep find highlights on the visible text past the first matches | winc-editor/editing×2, app.rs, app/diff 等 9 组 | find 高亮保留，改 app.rs + view/* |
| 45 | 9fad2207 | 2026-11-29 | feat | connect to Windows hosts over SSH | winc-backend/remote×6, app/terminal×5, release/linux×5 等 24 组 | Windows 主机 SSH，含 release/.github 路径 |
| 46 | 29c99b63 | 2026-11-29 | fix | write Vim histories when the window loses focus | app/lifecycle, app/snapshot | Vim 历史失焦落盘，改 lifecycle/events.rs |
| 50 | c2bd446e | 2026-11-29 | feat | list recent notices and flag missed warnings in the status bar | app/lifecycle×4, winc-i18n/locales×4, app/editor×2 等 17 组 | 通知历史与状态栏，改 app.rs + input + lifecycle |
| 52 | bbf4767c | 2026-11-29 | feat | time status messages by length and show them in full on hover | app/snapshot×3, app/input×2, app.rs 等 9 组 | 状态消息按时长，改 app.rs + input + view/workspace |
| 53 | 788c197a | 2026-11-29 | feat | stack corner notices by source with close buttons | app/snapshot×36, app/lifecycle×6, app/input×2 等 12 组 | 角标通知按来源堆叠，改 app.rs + lifecycle + view/workspace |
| 60 | 462faae9 | 2026-11-29 | feat | create and edit user themes from the appearance settings | winc-i18n/locales×4, app/input×3, app/settings×2 等 11 组 | 设置页内创建/编辑用户主题（lifecycle/appearance + input/context_menu） |
| 61 | 9636e535 | 2026-11-29 | refactor | share theme palettes across threads with Arc | app/snapshot×8, app/lifecycle×3, view/preview×3 等 21 组 | 主题调色板 Arc 共享（lib.rs + winc.rs + theme_watch） |
| 62 | 85d44f5a | 2026-11-29 | fix | keep the chord hint in the status bar until the chord ends | app/input, app/lifecycle, app/snapshot 等 4 组 | chord 提示保留，改 input + lifecycle |
| 63 | 3f0cdf9e | 2026-11-28 | fix | keep keys after an input method commit from being swallowed on macOS | app/lifecycle, macos.rs, macos/text_input 等 4 组 | macOS 输入法提交后按键，改 lifecycle/events |
| 64 | 7b9977fd | 2026-11-28 | fix | end a pending chord when focus moves elsewhere | app/snapshot×2, app/input, app/lifecycle | 焦点移出结束 chord，改 lifecycle + input |
| 66 | 37f8fb76 | 2026-11-28 | fix | keep the editor and terminal cursor blinking settings independent | winc-i18n/locales×2, app/lifecycle, app/snapshot 等 4 组 | 编辑器/终端光标闪烁设置独立（lifecycle/events + config） |
| 68 | b46cc396 | 2026-11-28 | refactor | ask for a folder with an alert when Find in Files opens as a dialog | app/snapshot×3, app/workspace×3, app/input×2 等 10 组 | 对话框版 Find in Files 要文件夹（app.rs + input） |
| 70 | 12b2d802 | 2026-11-28 | refactor | resolve the terminal cursor in one place and stop blinking a steady one | app/input×3, app/settings×3, app/lifecycle 等 8 组 | 终端光标归一化（input/context_menu + lifecycle + app/terminal） |
| 71 | ed6c6d94 | 2026-11-28 | refactor | read the line number setting through one helper | view/editor×4, app/editor×2, app/snapshot×2 等 11 组 | 行号设置走单一 helper（input/mouse/target.rs + git changes） |
| 72 | 7968ec7a | 2026-11-28 | docs | keep the cursor blink comment within three lines | app/lifecycle | 光标闪烁注释（仅 lifecycle/events.rs 注释） |
| 74 | 83fcc486 | 2026-11-29 | perf | read user themes while the window is being prepared | lib.rs | 窗口准备阶段读用户主题（lib.rs） |
| 75 | 9af13588 | 2026-11-29 | perf | load user themes after handing the launch over | lib.rs | 交接后加载用户主题（lib.rs） |
| 76 | b2e74e64 | 2026-11-29 | feat | apply edits to theme files without restarting | app/lifecycle×4, Cargo.lock, app.rs 等 11 组 | 主题文件修改免重启（app.rs + lifecycle + winc.rs） |
| 77 | 97e10cf3 | 2026-11-29 | feat | load user themes from the config folder and list them in settings | app/lifecycle×2, winc-i18n/locales×2, app/settings.rs 等 12 组 | 配置目录加载用户主题（lifecycle + lib.rs + view/settings） |
| 80 | 04463413 | 2026-11-29 | refactor | keep the theme list in the app instead of fixed arrays | app/snapshot×7, app/input×4, app/lifecycle×2 等 14 组 | 主题列表放进 App（app.rs + input + winc.rs） |
| 81 | c20ecd43 | 2026-11-29 | refactor | hold the current palette as a shared Rc | view/git×20, view/editor×13, view/preview×9 等 28 组 | 调色板共享 Rc（86 文件，含 view/workspace） |
| 84 | 97dc9e75 | 2026-11-28 | feat | show the same open folder prompt in the find in files dialog | app/input×2, app/snapshot×2, app/workspace×2 等 7 组 | 对话框版 Find in Files 要文件夹（app.rs + input + view/workspace） |
| 85 | 8610e2b3 | 2026-11-28 | feat | show the search page with an open folder button when no folder is open | app/input×3, app/workspace×3, view/workspace×3 等 10 组 | 无文件夹时显示搜索页（app.rs + input + view/workspace） |
| 86 | 05456716 | 2026-11-28 | feat | drag the middle ribbon to resize the side-by-side panes | app/input×4, app/snapshot×2, view/diff×2 等 7 组 | 中间缎带拖拽调整并排宽度（app.rs + input/mouse/drag.rs + app/diff.rs） |
| 88 | dffc04cc | 2026-11-28 | feat | keep only a narrow change strip when line numbers are hidden | app/snapshot×6, app/editor×5, view/editor×4 等 10 组 | 隐藏行号时窄变更条（app.rs + input + view/editor） |
| 90 | 49e36722 | 2026-11-28 | feat | choose the default cursor style and blinking for the terminal | app/snapshot×4, app/input×3, app/settings×3 等 9 组 | 终端默认光标样式（input/context_menu + view/workspace） |
| 93 | 0f3d1dd2 | 2026-11-28 | feat | add a setting to stop the cursor from blinking | app/snapshot×2, winc-config/config×2, winc-i18n/locales×2 等 8 组 | 停止闪烁设置（lifecycle/appearance + layout/settings） |
| 95 | 73caa6c0 | 2026-11-28 | fix | keep reopened encodings across session restore | winc-config/state×4, app/lifecycle, app/snapshot 等 9 组 | 会话恢复保留编码（lifecycle/startup + app/workspace） |
| 97 | dd28cca1 | 2026-11-28 | fix | read files for --diff in the background | app/lifecycle×2, app/snapshot, app/workspace 等 5 组 | --diff 后台读文件（winc.rs + lib.rs + lifecycle） |
| 99 | 2a6ee0ba | 2026-11-28 | fix | send the candidate area again when the input method is re-enabled | app/input, app/snapshot | 输入法重新启用后候选区（input/keyboard + snapshot） |
| 100 | 53a53a1b | 2026-11-28 | fix | keep the Windows window cloaked until its first frame is presented | app/lifecycle×2, windows.rs, windows/cloak 等 4 组 | Windows 窗口首帧前 cloak（lifecycle/window） |
| 102 | c62c89d9 | 2026-11-28 | fix | complete Markdown link paths folder by folder | app/preview×2, winc-editor/editing×2, app.rs 等 6 组 | Markdown 链接路径逐级补全（app.rs + lifecycle + editor/paste） |
| 103 | 66895355 | 2026-11-28 | fix | keep the normal window size when the scale changes while minimized | app/lifecycle×3 | 缩放变化时保持窗口尺寸（lifecycle） |
| 105 | c18dad33 | 2026-11-28 | fix | keep chosen languages across hot exit and session restore | winc-config/state×3, app/lifecycle, app/snapshot 等 14 组 | 热退出保留选择语言（lifecycle + config + editor + syntax） |
| 107 | cd675bdf | 2026-11-28 | fix | keep hidden editor terminals from claiming the file scrollbar | app/terminal×2, app/input, app/snapshot | 隐藏的编辑器终端不抢滚动条（input/mouse/target + app/terminal） |
| 108 | 9ac3fcbb | 2026-11-28 | fix | compare files of a remote workspace in the background | app/lifecycle×2, app.rs, app/snapshot 等 5 组 | 远程工作区文件后台比较（app.rs + lifecycle） |
| 111 | c40e9ae0 | 2026-11-28 | fix | end a text drag when its document changes by any path | app/input×3, app.rs, app/editor 等 6 组 | 文档变化结束文本拖拽（app.rs + input + lifecycle） |
| 114 | 196c3ce9 | 2026-11-28 | fix | keep tab names that fit from being elided by float rounding | app/snapshot, view/workspace | 标签名浮点误差省略（view/workspace + snapshot） |
| 118 | 26a15230 | 2026-11-28 | fix | harden drag reordering in the Markdown preview | app/preview×7, view/preview×4, app/input×3 等 12 组 | Markdown 拖拽重排加固（app.rs + input + lifecycle） |
| 120 | a30192a4 | 2026-11-28 | fix | remake the wallpaper layer before the renderer has to enlarge it | app/lifecycle×2 | 壁纸层重建（lifecycle） |
| 122 | 5313e454 | 2026-11-28 | fix | hide the window buttons and resize edges in full screen | app/lifecycle×3, app/input×2, app/snapshot 等 4 组 | 全屏隐藏窗口按钮与缩放边（input/mouse/click + keymap + lifecycle） |
| 123 | 73e25bd7 | 2026-11-27 | feat | add drag-and-drop reordering to the markdown preview | app/snapshot×7, app/preview×6, app/input×5 等 18 组 | Markdown 预览拖拽重排（app.rs + input + lifecycle + typeset） |
| 124 | d0248660 | 2026-11-28 | fix | keep macOS traffic lights centered after appearance changes | app/lifecycle×2, app.rs | macOS 红绿灯居中（lifecycle） |
| 127 | d1da0dca | 2026-11-28 | feat | copy file names from every path menu and the command palette | app/snapshot×5, app/input×3, app/git×2 等 9 组 | 各路径菜单与命令面板复制文件名（input/context_menu + keymap + app/git） |
| 132 | 8609887f | 2026-11-28 | test | load fonts without the interface language in tests | app/lifecycle | 测试加载字体不依赖界面语言（lifecycle 测试） |
| 134 | d970d730 | 2026-11-28 | refactor | render with CPUI 0.1 and shape clustered scripts | app/snapshot×46, view/git×20, winc-render/text×19 等 98 组 | CPUI 0.1 渲染重构（265 文件，含 winc.rs/app.rs），fork 无 cpui |
| 136 | b75eba50 | 2026-11-28 | fix | build window background layers in physical pixels at any opacity | app/lifecycle×2, app/snapshot | 窗口背景层物理像素（lifecycle） |
| 140 | 947e0a80 | 2026-11-27 | feat | the shortcut key to switch to full screen mode on macOS | app/lifecycle×2, winc-i18n/locales×2, keymap/tests.rs 等 6 组 | macOS 全屏快捷键（lifecycle + macos + keymap） |
| 144 | b16fe731 | 2026-11-27 | feat | add code navigation to read-only diffs | app/diff×3, app/diff.rs, app/input.rs 等 7 组 | 只读 diff 的代码导航（app/diff.rs + app/input.rs + diff_view） |
| 145 | 74a30eb5 | 2026-11-27 | feat | add Copy File Name to the file tree and tab menus | winc-i18n/locales×4, app/input×3, app/snapshot×2 | 文件树/标签菜单复制文件名（input/context_menu + locale + snapshot） |
| 146 | 9be623c9 | 2026-11-27 | feat | macos fullscreen shortcut | winc-i18n/locales×4, app/lifecycle×2, app/input 等 10 组 | macOS 全屏快捷键（keymap + input + lifecycle + macos） |
| 147 | ba94e543 | 2026-11-27 | feat | setting to show the split preview on the left | app/input×5, winc-i18n/locales×4, app/snapshot×3 等 16 组 | split 预览在左侧设置（input + layout.rs） |
| 148 | 71798320 | 2026-11-27 | fix | return focus to the editor when clicking the empty welcome page | app/input, app/snapshot | 点击空欢迎页回到编辑器（input/mouse/click） |
| 150 | 6fd6ac08 | 2026-11-26 | feat | create terminals from the tab bar plus button | app/input×6, app/terminal×5, winc-i18n/locales×2 等 9 组 | 标签栏加号建终端（input + view/workspace） |
| 152 | 905dbe95 | 2026-11-26 | feat | let right-click copy or paste in the terminal | winc-i18n/locales×4, app/input×3, app/settings×2 等 10 组 | 终端右键复制/粘贴（input/context_menu + settings） |
| 154 | c452bb25 | 2026-11-26 | fix | hold terminal resizes until the size settles | app/snapshot×3, app/terminal×2, app/terminal.rs 等 4 组 | 终端尺寸稳定后再 resize（app/terminal.rs + snapshot + view） |
| 155 | fb3533d9 | 2026-11-26 | feat | polish the commit history and terminal header | view/git×3, app/snapshot×2, winc-i18n/locales×2 等 8 组 | 提交历史与终端头部打磨（app.rs） |
| 156 | b0a6093f | 2026-11-26 | feat | soften the Markdown heading indicator | app.rs, app/animation.rs, app/preview 等 5 组 | Markdown 标题指示弱化（app.rs） |
| 157 | 5d371270 | 2026-11-26 | feat | choose a block or underline cursor style | winc-i18n/locales×4, app/input×3, app/snapshot×3 等 12 组 | 块/下划线光标样式（input/context_menu + settings + config + app/vim.rs） |
| 158 | 572fbb9f | 2026-11-26 | feat | mark line endings in the editor | winc-config/config×2, winc-i18n/locales×2, app/settings 等 8 组 | 行尾标记（app.rs + settings + config + layout/settings） |
| 159 | 2bc42438 | 2026-11-26 | feat | draw rulers after configured columns | winc-i18n/locales×4, winc-config/config×2, app.rs 等 10 组 | 按列画标尺（app.rs + settings + config + layout） |
| 160 | 7cab8650 | 2026-11-26 | feat | set the editor font weight apart from the interface | winc-render/text×4, app/snapshot×3, app/lifecycle×2 等 11 组 | 编辑器字重与界面分开（lifecycle + snapshot/settings + render） |
| 161 | 636e9c03 | 2026-11-26 | feat | open go to line from the status bar position | app/snapshot×2, app.rs, app/status 等 5 组 | 状态栏位置打开转到行（app.rs + view/workspace） |
| 163 | cc941365 | 2026-11-26 | feat | compare two files from the command line with --diff | winc-i18n/locales×2, app/snapshot, app/workspace 等 11 组 | 命令行 --diff 比较两个文件（winc.rs + lib.rs + cli/instance） |
| 164 | 63e3915b | 2026-11-26 | feat | pretty-print and minify JSON in any file | winc-i18n/locales×4, winc-core/editing×3, keymap/action×2 等 10 组 | JSON 美化/压缩（input/actions + keymap + winc-core/editing） |
| 166 | 16c133c0 | 2026-11-26 | feat | show the caret inside input method composition | app/snapshot×3, winc-preview/markdown×2, app/input 等 10 组 | 输入法组合内显示光标（input + view/*） |
| 180 | 2cc40096 | 2026-11-26 | fix | paste clipboard images as files in local Windows terminals | app/terminal×6, winc-i18n/locales×2, app.rs 等 6 组 | 本地 Windows 终端粘贴图片为文件（app.rs + lifecycle + terminal + locale） |
| 184 | 3dda99f1 | 2026-11-26 | fix | paste clipboard images in Windows terminals | app/terminal×4, winc-i18n/locales×2, app/terminal.rs | Windows 终端粘贴剪贴板图片（app.rs + lifecycle + terminal + locale） |
| 194 | ff1a21b5 | 2026-11-25 | feat | add a model timeout setting and refine the AI settings page | winc-i18n/locales×5, app/snapshot×3, winc-config/config×2 等 10 组 | AI 模型超时设置（app.rs + theme.rs + settings + config + layout） |
| 199 | 9eb4a74c | 2026-11-25 | feat | open missing files from the command line as new files | winc-i18n/locales×4, app/snapshot×2, app/workspace×2 等 13 组 | 命令行打开缺失文件为新文件（lifecycle + cli + lib.rs） |
| 200 | 4057a5c5 | 2026-11-25 | feat | open project files on SSH hosts from the remote picker | app/snapshot×2, app/workspace×2, winc-i18n/locales×2 等 13 组 | 远程选择器打开 SSH 主机项目文件（lifecycle + winc.rs + app/remote） |
| 203 | bff80092 | 2026-11-25 | feat | compare the current file with the clipboard or its saved version | app/input×6, winc-i18n/locales×6, app/snapshot×5 等 13 组 | 与剪贴板/已存版本比较（app.rs + input + lifecycle） |
| 204 | 880f0582 | 2026-11-25 | feat | color tab names by their git status | view/workspace×2, app/snapshot, view/tests.rs | 标签名按 Git 状态着色（view/workspace + snapshot） |
| 206 | b29dbd86 | 2026-11-25 | fix | bring the window to the front when a file is opened from another launch on Windows | app/lifecycle, windows.rs | 另一次启动打开文件时前置窗口（lifecycle/window） |
| 207 | defc4e04 | 2026-11-25 | feat | keep the symlink path when opening a folder | app/git×5, app/snapshot×5, app/workspace×5 等 16 组 | 打开文件夹保留符号链接（winc.rs + instance + app/git + app/workspace） |
| 208 | ca4d4f74 | 2026-11-25 | feat | add a setting to stop the file tree from following the current file | winc-i18n/locales×6, app/workspace×4, keymap/action×2 等 14 组 | 文件树不跟随当前文件设置（input + lifecycle + lib.rs + app/workspace） |
| 210 | 75078645 | 2026-11-25 | fix | keep a file opened at launch active after unsaved tabs are restored | app/lifecycle, app/snapshot, app/workspace | 启动打开的文件在恢复后保持活动（lifecycle + app/workspace + snapshot） |
| 211 | a957cc22 | 2026-11-25 | fix | search ignored nested repositories, keep Vue highlighting in search previews and accept backslashes in Windows include rules | winc-editor/workspace×4, app/workspace×2, app/editor 等 15 组 | 搜索忽略的嵌套仓库（input + view/workspace + winc-search + winc-editor） |
| 213 | 633f4b75 | 2026-11-25 | fix | restore added folders when the last folder reopens at launch | app/lifecycle, app/snapshot, app/workspace 等 4 组 | 最后一个文件夹重开时恢复已加文件夹（lifecycle + lib.rs + app/workspace） |
| 214 | 131671d1 | 2026-11-25 | refactor | sync editor terminal titles on change instead of on every frame | app/terminal×5, app/lifecycle×2, view.rs 等 6 组 | 编辑器终端标题按变化同步（lifecycle + view/workspace + terminal + config） |
| 215 | 05f4fad2 | 2026-11-25 | feat | link the split CSV table with the text and let it take cell selection | app/preview×3, winc-preview/table×3, app/input×2 等 5 组 | CSV 表格与文本联动（input + winc-preview/table + app/preview） |
| 220 | cd60820f | 2026-11-25 | fix | read linked, unsaved and non-UTF-8 files when copying as a prompt | app/workspace×2, winc-editor/workspace×2, winc-i18n/locales×2 等 8 组 | 复制为 prompt 读取链接/未保存/非 UTF-8（app.rs + lifecycle + editor/workspace/prompt） |
| 221 | f5a60dfd | 2026-11-25 | feat | let CSV and TSV be shown as written and cap aligned column width | winc-i18n/locales×4, app/settings×2, winc-config/config×2 等 19 组 | CSV/TSV 原文显示并可限宽（winc.rs + lib.rs + theme + settings + view/editor + config） |
| 223 | 8e68c6e1 | 2026-11-25 | feat | support terminal tabs in the editor area | app/terminal×11, app/input×9, app/snapshot×9 等 24 组 | 编辑器区终端标签（65 文件） |
| 225 | c4eaddba | 2026-11-25 | feat | add copy as prompt to the file tree | app/input×3, winc-i18n/locales×2, app.rs 等 7 组 | 文件树 copy as prompt（input/context_menu + locale） |
| 229 | cd05c3da | 2026-11-25 | feat | drag tree items onto another window to move or copy them | app/workspace×3, app/terminal×2, app.rs 等 11 组 | 拖树项到另一窗口（app.rs + lifecycle + winc.rs + windows/macos） |
| 231 | 8dfda0dc | 2026-11-25 | feat | export settings to a file and import them back | winc-i18n/locales×4, app/snapshot×3, app/settings×2 等 14 组 | 设置导入导出（input + app/settings + config/transfer + keymap + layout/settings） |

### E 类：排除登记（打包/CI/许可/工作流）（10 条）

| # | 提交 | 日期 | 类型 | 标题 | 关键文件 | 备注 |
| --- | --- | --- | --- | --- | --- | --- |
| 54 | 8da90bb9 | 2026-11-29 | build | ship the Intel macOS remote server as well | .github/workflows×4, release/windows×4, release/linux×3 等 7 组 | 发布 Intel macOS 远程服务端（release/* + .github） |
| 56 | b578a097 | 2026-11-29 | build | ship the macOS remote server in every package | release/linux×5, release/windows×4, release/macos | 每个包都带 macOS 远程服务端 |
| 57 | eba5cc2f | 2026-11-29 | ci | build the remote servers once and share them | .github/workflows×4 | CI 统一构建远程服务端 |
| 58 | 0f5a4dcd | 2026-11-29 | build | build the macOS remote server with the others | xtask/src×3 | xtask 随其他平台构建 macOS 远程服务端 |
| 115 | 9eade1ce | 2026-11-28 | fix | register .axaml in the MSI installer and the macOS app | release/windows, xtask/src | .axaml 注册进 MSI 与 macOS app（release/windows + xtask） |
| 133 | be2eb96c | 2026-11-28 | chore | license winc under GPL-3.0-or-later from 0.2.0 | app/snapshot×2, release/linux×2, winc-i18n/locales×2 等 15 组 | GPL-3.0 许可（VERSION/LICENSE/NOTICE/.github/release） |
| 142 | 75d33726 | 2026-11-27 | feat | register winc.exe under App Paths on Windows | release/windows×3 | Windows App Paths 注册（release/windows 三个脚本） |
| 168 | 27597817 | 2026-11-26 | docs | install winc from the Arch official repository | README.md, README.zh-CN.md, release/README.md 等 4 组 | Arch 官方仓库安装文档（README + release/linux） |
| 224 | b16e0c10 | 2026-11-25 | ci | track issue progress in the project and add triage commands | .github/ISSUE_TEMPLATE×2, .github/CONTRIBUTING.md, .github/labels.json 等 4 组 | .github issue 进度跟踪与 triage 命令 |
| 226 | 27690a30 | 2026-11-25 | ci | sort issues by type, area, platform and status | .github/ISSUE_TEMPLATE×4, .github/workflows×2, .github/CONTRIBUTING.md 等 7 组 | .github issue 排序规则 |

## 5. A 类移植顺序

按「低风险独立 → 高风险跨层」排 11 批。批内顺序即提交顺序，箭头表示必须按此先后应用；同一批内的补丁互不重叠，可单独验证。

| 批次 | 提交（#序号） | 依赖与顺序 | 风险点 |
| --- | --- | --- | --- |
| 1 独立 crate 单点 | #1 #3 #35 #98 #65 #101 #106 #109 #162 #175 #178 | #98 → #65（`crates/winc-preview/src/markdown/emphasis.rs` 连续改动）；其余互不依赖 | #1 与 fork 的 `crates/winc-pty/src/helper.rs`（ConPTY 分支）同文件；#106 同时改 `crates/winc-app/src/app/field.rs`；#35 新增 `crates/winc-watch/tests/watch.rs` |
| 2 终端/工作区/滚动 | #26 #89 #92 #104 #130 #135 #138 #153 #169 #171 #219 #222 | #135 → #138（`app/terminal/**`）；#26 → #171（`crates/winc-editor/src/document.rs`）；#92 先于 #130 | #26、#171、#181、#182、#189 都改 `crates/winc-editor/src/document.rs`，顺序错会反复冲突 |
| 3 PDF 渲染 | #121 → #137 → #170 → #7 | 全部改 `crates/winc-preview/src/pdf/**` | #7 同时改 `crates/winc-app/src/app/preview/pdf.rs`；#137 改 `crates/winc-app/src/view/preview/pdf.rs` |
| 4 渲染层字体 | #185 → #187 → #188 → #165；#183 → #192；#151 | #185/#187/#188/#183/#192 都改 `crates/winc-render/src/text/font.rs` 与 `draw/frame.rs`，#165 的字体回退依赖前四个；#151 连字独立 | 五个提交改同一文件，fork 已改（60d29165）；`crates/winc-render/Cargo.toml` 依赖段逐条冲突（fork 无 `winc-emoji`、`windows-sys`） |
| 5 winc-syntax DFA/语言定义 | 24 → 23 → 13 → 14 → 15 → 16 → 17 → 18 → 19 → 20 → 21，随后 #198、#202、#209、#128 | 整组不可拆：#24 引入 DFA 骨架与语言定义格式，#13–#15 补 DFA 规则，#16 删旧 lexer 并生成语言元数据，#17–#21 移植各语言定义，#23 补 css/markdown/typst 等；#198/#202/#209 修 lexer；#128 把 `.axaml` 识别为 XML（`winc-syntax/src/lang/data.rs`、`crates/winc-app/src/shell_integration/registry.rs`、两个安装器的文件关联） | 唯一必须同步 B 类 #22 的批次：#22 改 5 处调用点（`crates/winc-app/src/app/git/changes.rs`、`shell_integration/registry.rs`、`view/editor/places.rs`、`view/workspace/search_dialog.rs`）与两个安装器脚本，不同步则 `cargo build` 失败。fork 已改 13 个同文件（ea82ac59 Astro） |
| 6 typeset / Markdown 预览 | 189 → 190 → 193 → 181 → 182 → 191 → 205；旁支 #73 #96 #110 #119 #176 #177 | #189 是慢路径基线，#190/#193 增量更新依赖它；#181/#182 改 `app/snapshot/preview/live.rs` 与 `crates/winc-typeset` | #190、#205 改 `crates/winc-app/src/view/preview/markdown.rs`（fork 已改）；#73 改 `crates/winc-typeset/src/lib.rs` |
| 7 查找 find | 39 → 41 → 42 → 43 → 44 → 37；#34 | #39 引入 `crates/winc-editor/src/editing/search.rs` 的匹配范围，#41/#42 是测试与光标，#43 把 range 交给 view，#44 修 Vim 查找，#37 修滚动；#34 是文档与 `crates/winc-search` 匹配器 | #44 改 `crates/winc-app/src/app/vim.rs`；#37 改 `app/editor/find.rs`，与 B 类 #38/#40 同文件 |
| 8 主题 | 78 → 79 → 143 → 126 | #78 引入自定义主题与列表，#79 改调色板/veil，#143 加 One Dark（新增 `crates/winc-app/src/theme/one_dark.rs`），#126 删掉该文件（-71 行）改在 Dusk 上调亮注释与行号，并改 `theme/palettes.rs` | #143/#126 必须成对且有序：只做 #143 会留下随后被删除的模块。fork 已改 `crates/winc-app/src/theme.rs`（053196e2 日志高亮） |
| 9 设置页 / 关于页 | 230 → 227 → 218 → 149 → 91 | #230 系统信息复制，#227 设置页测试拆分，#218 从关于页复制版本与系统信息（新增 `crates/winc-app/src/system/info/registry.rs`，改 `layout/settings/about.rs`），#149 设置分组，#91 设置描述排版 | 五个都改 `crates/winc-app/src/layout/settings.rs`，fork 已改（eb5dec49） |
| 10 Vim | 47 → 49 → 48 | #47/#49 是工作区与日志快照测试，#48 是预览渲染与 markdown 拖拽 | #48 改 `view/preview/markdown.rs`、`app/preview/markdown.rs`，与第 6 批同文件，放在第 6 批之后 |
| 11 其余 | #6 #9 #11 #27 #30 #36 #51 #55 #59 #94 #112 #113 #129 #179 #201 | 各自独立；#51、#55 依赖 B 类 API | #6 新增 `crates/winc-app/src/credentials/**`（`macos.rs`、`secret_service.rs`、`windows.rs` 三套平台后端 + `tests.rs`），并改 `crates/winc-config/src/config/fields.rs` 与两个 `settings.ftl`；#55 依赖 B 类 #80/#81（主题列表进 App），建议暂缓；#51 依赖 B 类 #50/#52/#53 的通知栈改造，建议暂缓；#11 只改 `.gitignore` 与 `.winc/run.json`，可直接合并 |

移植方式沿用上一轮的差异补丁：`git diff <sha>^ <sha> -- <paths> | git apply --reject --whitespace=nowarn`。第 4、5 批涉及整目录重排（删除旧 lexer、改 `Cargo.toml`），用 `git diff --binary` 或按文件 `git checkout <sha> -- <paths>` 更稳。

## 6. A 类里仍与 fork 同文件的冲突

A 类去重 500 个文件，其中 52 个与 `git diff --name-only e7d6fefb dev` 相同；96 条 A 类提交里有 56 条至少命中一个这样的文件。冲突来源集中在 fork 的 7 个移植提交与 1 个合并提交，与自有功能 F01–F21 无关（96 条 A 类对窗口层路径的命中数为 0）。

| 文件（fork 与上游都改） | 命中的 A 类提交 | fork 侧来源 |
| --- | --- | --- |
| `crates/winc-app/src/app/settings.rs` | #6, #51, #218, #230 | eb5dec49 Git 程序设置 |
| `crates/winc-app/src/app/settings/adopt.rs` | #6 | eb5dec49 Git 程序设置 |
| `crates/winc-app/src/app/snapshot/editor/editing.rs` | #44 | ea82ac59 Astro 高亮 |
| `crates/winc-app/src/app/snapshot/editor/navigation.rs` | #59 | bfe4afe9 fork 自有暂存加固 |
| `crates/winc-app/src/app/snapshot/git/question.rs` | #6 | 合并提交 2695b07d |
| `crates/winc-app/src/app/snapshot/preview.rs` | #48, #170 | 60d29165 emoji 字形 |
| `crates/winc-app/src/app/snapshot/preview/live.rs` | #181, #182, #189, #190, #193 | bfe4afe9 fork 自有暂存加固 |
| `crates/winc-app/src/app/snapshot/settings.rs` | #6, #27, #126, #143, #149, #218, #227 | eb5dec49 Git 程序设置 |
| `crates/winc-app/src/app/snapshot/terminal.rs` | #219 | 60d29165 emoji 字形 |
| `crates/winc-app/src/app/snapshot/workspace/session.rs` | #94 | bfe4afe9 fork 自有暂存加固 |
| `crates/winc-app/src/app/terminal.rs` | #222 | bfe4afe9 fork 自有暂存加固 |
| `crates/winc-app/src/layout/settings.rs` | #6, #91, #149, #151, #218, #227, #230 | eb5dec49 Git 程序设置 |
| `crates/winc-app/src/layout/settings/controls.rs` | #91 | eb5dec49 Git 程序设置 |
| `crates/winc-app/src/theme.rs` | #78, #79, #126, #143 | 053196e2 日志高亮 |
| `crates/winc-app/src/view/diff.rs` | #43, #126, #143 | 60d29165 emoji 字形 |
| `crates/winc-app/src/view/editor/area/line.rs` | #44 | 60d29165 emoji 字形 |
| `crates/winc-app/src/view/editor/glyphs.rs` | #151 | 60d29165 emoji 字形 |
| `crates/winc-app/src/view/preview/markdown.rs` | #43, #48, #189, #190, #205 | 60d29165 emoji 字形 |
| `crates/winc-app/src/view/settings.rs` | #6, #218, #230 | eb5dec49 Git 程序设置 |
| `crates/winc-app/src/view/terminal/grid.rs` | #89, #92, #183, #192 | 60d29165 emoji 字形 |
| `crates/winc-config/src/config.rs` | #6, #151 | eb5dec49 Git 程序设置 |
| `crates/winc-config/src/config/fields.rs` | #6, #151 | eb5dec49 Git 程序设置 |
| `crates/winc-config/src/config/tests.rs` | #6, #151 | eb5dec49 Git 程序设置 |
| `crates/winc-core/src/editing/movement/tests.rs` | #106 | 60d29165 emoji 字形 |
| `crates/winc-editor/src/document.rs` | #26, #171, #181, #182, #189 | ea82ac59 Astro 高亮 |
| `crates/winc-i18n/locales/en-US/settings.ftl` | #6, #36, #126, #129, #143, #149, #151, #218, #230 | eb5dec49 Git 程序设置 |
| `crates/winc-i18n/locales/zh-CN/settings.ftl` | #6, #36, #126, #129, #143, #149, #151, #218, #230 | eb5dec49 Git 程序设置 |
| `crates/winc-pty/src/helper.rs` | #1, #101 | 30948bc9 Python 环境 |
| `crates/winc-pty/tests/shells.rs` | #178 | 30948bc9 Python 环境 |
| `crates/winc-pty/tests/windows.rs` | #101, #175 | 30948bc9 Python 环境 |
| `crates/winc-render/src/draw/frame.rs` | #151, #183, #192 | 60d29165 emoji 字形 |
| `crates/winc-render/src/tests.rs` | #183, #192 | 60d29165 emoji 字形 |
| `crates/winc-render/src/text.rs` | #165, #187, #188 | 60d29165 emoji 字形 |
| `crates/winc-render/src/text/font.rs` | #165, #183, #187, #188, #192 | 60d29165 emoji 字形 |
| `crates/winc-render/src/text/font/tests.rs` | #165, #183, #188, #192 | 60d29165 emoji 字形 |
| `crates/winc-render/src/text/glyphs.rs` | #151, #183, #192 | 60d29165 emoji 字形 |
| `crates/winc-render/src/text/glyphs/tests.rs` | #183 | 60d29165 emoji 字形 |
| `crates/winc-syntax/src/lang.rs` | #16, #24, #202, #209 | ea82ac59 Astro 高亮 |
| `crates/winc-syntax/src/lang/data.rs` | #16, #17, #18, #19, #20, #21, #24, #128, #209 | ea82ac59 Astro 高亮 |
| `crates/winc-syntax/src/lang/script.rs` | #16, #19, #20, #209 | afd7bab2 latexmkrc |
| `crates/winc-syntax/src/lang/tests.rs` | #16, #128 | ea82ac59 Astro 高亮 |
| `crates/winc-syntax/src/lexer.rs` | #16, #17, #21, #24, #198, #202, #209 | ea82ac59 Astro 高亮 |
| `crates/winc-syntax/src/lexer/log.rs` | #16 | 053196e2 日志高亮 |
| `crates/winc-syntax/src/lexer/markdown.rs` | #16 | ea82ac59 Astro 高亮 |
| `crates/winc-syntax/src/lexer/markup.rs` | #16 | ea82ac59 Astro 高亮 |
| `crates/winc-syntax/src/lexer/tests.rs` | #16, #17, #18, #19, #20, #21, #202, #209 | ea82ac59 Astro 高亮 |
| `crates/winc-syntax/src/lexer/tests/astro.rs` | #16, #17 | ea82ac59 Astro 高亮 |
| `crates/winc-syntax/src/lib.rs` | #16, #24, #209 | ea82ac59 Astro 高亮 |
| `crates/winc-syntax/src/tests.rs` | #17, #19 | ea82ac59 Astro 高亮 |
| `crates/winc-typeset/src/inline.rs` | #182, #193 | 60d29165 emoji 字形 |
| `crates/winc-typeset/src/raw.rs` | #182, #191 | ea82ac59 Astro 高亮 |
| `crates/winc-typeset/src/tests.rs` | #73, #182, #191, #205 | 60d29165 emoji 字形 |

按成因分：

| fork 侧来源 | 文件数 | 命中批次 | 冲突原因 |
| --- | --- | --- | --- |
| 60d29165（移植上游 38febfeb emoji 字形） | 17 | 第 4 批渲染字体、第 6 批 typeset/Markdown、第 3 批 PDF | fork 把 emoji 组合序列改为自绘：`crates/winc-render/src/text.rs`、`text/glyphs.rs`、`text/font.rs`、`text/font/tests.rs`、`text/glyphs/tests.rs`、`draw/frame.rs`、`src/tests.rs`、`crates/winc-app/src/view/editor/glyphs.rs`、`view/editor/area/line.rs`、`view/terminal/grid.rs`、`view/diff.rs`、`view/preview/markdown.rs`、`app/snapshot/preview.rs`、`app/snapshot/terminal.rs`、`crates/winc-typeset/src/inline.rs`、`crates/winc-typeset/src/tests.rs`、`crates/winc-core/src/editing/movement/tests.rs`。上游同段代码走 `winc-emoji` crate，接口与 fork 不同 |
| ea82ac59（移植上游 0890fa92 Astro 高亮） | 13 | 第 5 批全部（#16–#24、#128、#198、#202、#209） | fork 在旧 lexer 上加了 Astro/格式化识别：`crates/winc-syntax/src/lang.rs`、`lang/data.rs`、`lang/tests.rs`、`lexer.rs`、`lexer/markdown.rs`、`lexer/markup.rs`、`lexer/tests.rs`、`lexer/tests/astro.rs`、`src/lib.rs`、`src/tests.rs`、`crates/winc-editor/src/document.rs`、`crates/winc-app/src/app/snapshot/editor/editing.rs`、`crates/winc-typeset/src/raw.rs`。上游第 5 批删除旧 lexer 文件，冲突表现为「修改/删除」 |
| eb5dec49（移植上游 d7f6831c Git 程序设置） | 11 | 第 9 批设置页、第 8 批主题、第 11 批 #6 | fork 增加 `Setting::GitPath`：`crates/winc-app/src/app/settings.rs`、`app/settings/adopt.rs`、`app/snapshot/settings.rs`、`layout/settings.rs`、`layout/settings/controls.rs`、`view/settings.rs`、`crates/winc-config/src/config.rs`、`config/fields.rs`、`config/tests.rs`、两个 `settings.ftl` |
| bfe4afe9（fork 自有暂存加固） | 4 | 第 2 批 #219、第 6 批 #181/#182/#189/#190/#193、第 11 批 #112 | `crates/winc-app/src/app/snapshot/editor/navigation.rs`、`app/snapshot/preview/live.rs`、`app/snapshot/workspace/session.rs`、`app/terminal.rs` 的测试期望由 fork 改动；本轮把 `git_staging_area != Some(false)` 改回上游语义后这几处需要重跑 |
| 30948bc9（移植上游 6f5811fc Python 环境） | 3 | 第 1 批 #1/#101/#175/#178、第 2 批 #9/#130/#135 | `crates/winc-pty/src/helper.rs`、`winc-pty/tests/windows.rs`、`winc-pty/tests/shells.rs`，fork 侧补齐了 Windows ConPTY 分支 |
| 053196e2（移植上游 d7fd618c 日志高亮） | 2 | 第 8 批 #78/#79、第 5 批 #16/#202/#209 | `crates/winc-app/src/theme.rs`（日志配色）与 `crates/winc-syntax/src/lexer/log.rs`（log lexer 分支） |
| afd7bab2（移植上游 b1d61512 latexmkrc→Perl） | 1 | 第 5 批 #16/#19/#20/#209 | `crates/winc-syntax/src/lang/script.rs` 的脚本语言识别表 |
| 合并提交 2695b07d | 1 | 第 11 批 #6 | `crates/winc-app/src/app/snapshot/git/question.rs` 只在 fork 的合并提交里改过 |

同一文件被多条 A 类提交改动的前 13 位（移植时按批次顺序逐条应用、每步 `cargo check`）：

| 文件 | 命中次数 | 提交 |
| --- | --- | --- |
| `crates/winc-syntax/src/dfa.rs` | 11 | #13 #14 #15 #16 #17 #18 #19 #20 #21 #23 #24 |
| `crates/winc-syntax/src/dfa/rules.bin` | 10 | #13 #14 #15 #17 #18 #19 #20 #21 #23 #24 |
| `xtask/src/syntax/compile.rs` | 9 | #13 #14 #15 #17 #18 #20 #21 #23 #24 |
| `crates/winc-syntax/src/lang/data.rs` | 9 | #16 #17 #18 #19 #20 #21 #24 #128 #209 |
| `crates/winc-i18n/locales/zh-CN/settings.ftl` | 9 | #6 #36 #126 #129 #143 #149 #151 #218 #230 |
| `crates/winc-i18n/locales/en-US/settings.ftl` | 9 | #6 #36 #126 #129 #143 #149 #151 #218 #230 |
| `crates/winc-syntax/src/lexer/tests.rs` | 8 | #16 #17 #18 #19 #20 #21 #202 #209 |
| `crates/winc-syntax/src/dfa/format.rs` | 8 | #14 #16 #17 #18 #20 #21 #23 #24 |
| `crates/winc-syntax/src/lexer.rs` | 7 | #16 #17 #21 #24 #198 #202 #209 |
| `crates/winc-syntax/src/lang/generated.rs` | 7 | #16 #17 #18 #19 #20 #21 #24 |
| `crates/winc-app/src/layout/settings.rs` | 7 | #6 #91 #149 #151 #218 #227 #230 |
| `crates/winc-app/src/app/snapshot/settings.rs` | 7 | #6 #27 #126 #143 #149 #218 #227 |
| `crates/winc-app/src/app/preview/markdown.rs` | 7 | #48 #110 #177 #181 #182 #189 #205 |

命中 5 次的文件：`crates/winc-render/src/text/font.rs`（#165 #183 #187 #188 #192）、`crates/winc-editor/src/document.rs`（#26 #171 #181 #182 #189）、`crates/winc-editor/src/editing/search.rs`（#34 #39 #41 #42 #44）、`crates/winc-app/src/view/preview/markdown.rs`（#43 #48 #189 #190 #205）、`crates/winc-app/src/app/snapshot/preview/live.rs`（#181 #182 #189 #190 #193）、`crates/winc-app/src/layout/settings/pages.rs`（#6 #149 #151 #218 #230）。

## 7. 统计

| 类 | 条数 | feat | fix | perf | refactor | test | docs | build | ci | chore |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A 可移植 | 96 | 23 | 41 | 7 | 10 | 12 | 2 | 0 | 0 | 1 |
| B 窗口/应用 | 98 | 51 | 32 | 3 | 9 | 1 | 1 | 1 | 0 | 0 |
| C Git/暂存 | 21 | 11 | 7 | 1 | 1 | 0 | 1 | 0 | 0 | 0 |
| D 自有功能重叠 | 6 | 1 | 4 | 0 | 0 | 1 | 0 | 0 | 0 | 0 |
| E 排除 | 10 | 1 | 1 | 0 | 0 | 0 | 0 | 3 | 3 | 1 |
| 合计 | 231 | 87 | 85 | 11 | 20 | 14 | 4 | 4 | 3 | 2 |

文件面：

| 指标 | 数量 |
| --- | --- |
| A 类文件改动次数 | 909 |
| A 类去重文件 | 500 |
| A 类命中窗口层文件 | 0 |
| A 类与 fork 已改文件同名 | 52（分布在 56 条提交里） |
| 231 条提交累计去重文件 | 1052 |
| 上游净差异文件（v0.1.970..upstream/main） | 1035 |

A 类覆盖的独立 crate：`winc-pty`、`winc-backend`、`winc-server`、`winc-preview`、`winc-core`、`winc-render`、`winc-syntax`、`winc-typeset`、`winc-editor`、`winc-search`、`winc-config`、`winc-i18n`，共 12 个。
A 类在 `winc-app` 内的落点：`view/editor/**`、`view/preview/**`、`view/status/**`、`view/terminal/**`、`view/overlays.rs`、`view/settings.rs`、`app/settings/**`、`app/preview/**`、`app/editor/**`、`app/vim/**`、`app/workspace/**`、`app/scroll/**`、`app/status/**`、`app/terminal/**`、`app/editor/find.rs`、`app/diff.rs` 以外的 `app/diff/`、`theme.rs`、`theme/**`、`layout/settings/**`、`crates/winc-app/src/system/**`。

## 8. fork 之前移植的上游提交在 target 中的状态

| 上游提交 | fork 移植提交 | 主题 | `git tag --contains` | 本范围（v0.1.970..upstream/main）出现 |
| --- | --- | --- | --- | --- |
| b1d61512 | afd7bab2 | latexmkrc 识别为 Perl | v0.1.970 起 | 0 次 |
| d7fd618c | 053196e2 | 日志文件高亮 | v0.1.789 起 | 0 次 |
| 0890fa92 | ea82ac59 | Astro 高亮与格式化识别 | v0.1.970 起 | 0 次 |
| 6050c459 | 08f4f99e | Arch 安装脚本 | v0.1.970 起 | 0 次 |
| 6f5811fc | 30948bc9 | 项目 Python 环境 | v0.1.789 起 | 0 次 |
| 00baa285 | 2c19085a | 选区格式化 | v0.1.970 起 | 0 次 |
| 38febfeb | 60d29165 | emoji 组合字形 | v0.1.789 起 | 0 次 |
| d7f6831c | eb5dec49 | Git 程序设置 | v0.1.789 起 | 0 次 |

结论：8 个上游提交全部已被 tag `v0.1.970` 包含，且不在这 231 条里；fork 侧对应的移植实现（afd7bab2、053196e2、ea82ac59、08f4f99e、30948bc9、2c19085a、60d29165、eb5dec49）保持原样，本轮不需要重做，也不因上游合并被覆盖。其中 053196e2、ea82ac59、eb5dec49、30948bc9、60d29165 是第 6 节冲突的来源。

## 9. 限制

- 分类依据是提交标题、`--name-only` 路径与目录聚合，没有逐条读补丁。B 类里存在少量「只要改走 fork 的 `winc.rs` 就能移植」的条目（例如 #163 的 `--diff` 命令行同时改 `lib.rs`、`cli.rs`、`winc.rs`），本轮按口径归 B。
- C 组分「暂存相关」与「Git 其他」：暂存相关是 #5 #69 #82 #87 #116 #125 #139 #141 #195 #197 #228，#83 的后半段 #117 #131 #167，其余为提交视图、仓库列表、分支菜单等 Git 功能。
- C 组与 D 组的边界按「是否与 fork 现有行为同一处实现」判定；#82 改 `view/git/changes/hunk.rs` 的行内按钮并新增 F10 的整名隐藏逻辑，标 C 并注明 F10。
- 未验证 `cargo check`／`cargo test` 的结果，也未验证补丁在 CRLF 工作区上的可应用性。

## 10. 方法与复现命令

```bash
git log --no-merges --format='%h %ad %s' --date=short v0.1.970..upstream/main
git show --stat <sha>
git diff --name-only e7d6fefb dev
git diff --name-only v0.1.970 upstream/main
git tag --contains <upstream-sha>
```

统计脚本口径：对每个提交取 `--name-only` 的路径集合，按第 3 节的窗口层前缀计数；`fork 同文件` 用路径是否出现在 `git diff --name-only e7d6fefb dev` 判断。
