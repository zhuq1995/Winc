# 设计：同步上游 v0.2.441

## 1. 边界

| 层 | 本轮处理 | 依据 |
| --- | --- | --- |
| 独立 crate（`winc-lsp` 新建、`winc-editor`、`winc-syntax`、`winc-preview`、`winc-pty`、`winc-typeset`、`winc-render`、`winc-config`、`winc-core`） | A 类 48 条逐条移植；`winc-lsp` 整目录取上游 | 不含 F 实现 |
| `winc-app`／`winc-i18n` 非区文件（编辑器命令、Git 参数与批量读取、视图、设置页、i18n） | B 类 100 条逐条移植，只取不重叠 hunk | 不触碰 F 文件 |
| F 实现文件（`winc.rs`、`app.rs`、`lifecycle/*`、`input/mouse/*`、`input/context_menu/*`、`git/commit/*`、`git/branch*`、`settings.rs`、`view/workspace/panel.rs`、`terminal.rs`、`theme.rs`、`workspace/*`、`locales/*/{workspace,git}.ftl`） | C 类逐 hunk：F 所在 hunk 保留 fork，其余取上游 | 红线「自有功能优先」 |
| 上游多窗口结构（E02） | 不取，登记 | 一窗口一 `App` 与 fork 单窗口多项目不兼容 |
| `.github/workflows/ci.yml`（E01）、`release/linux`（E03） | 不取 | 登记项 |
| `release-windows.yml`、`release/windows/*` | 按 F20 核对后取舍 | 打包链路 |

## 2. 移植机制

1. 每条上游提交单独落地：

   ```bash
   git diff <sha>^ <sha> -- <path>... | git apply --reject --whitespace=nowarn
   ```

   `.rej` 文件逐个手工落地；同文件迁就时先删掉与 F 重叠的 hunk 再 apply。不用 `cherry-pick`：分叉基线上会把上游其他提交一并带入。
2. 整文件取上游只用于确认不含 F 实现的文件（`winc-lsp` 目录、独立 crate 的新文件）；先 `git diff --name-status` 列出，再 `git checkout fcd78edf -- <path>`，并对照保留表说明原有 fork 差异如何落地。
3. 每条提交落地后跑该 crate 的 `cargo test -p <crate>`；每批结束跑全量门禁。
4. 提交说明写目标 SHA、取舍、触碰的 F 编号与检查结果。

## 3. 顺序与依赖

```text
11-30 阶段 2–4（v0.1.970→v0.2.145 A 类批次）合回 dev
  └─ feat/upstream-02441-port 从 dev 建
       ├─ 批次 A1  winc-lsp crate（2500985e → a44dcadf → c12e1df0 → 9c533a36）
       ├─ 批次 A2  winc-editor / winc-syntax / winc-preview / winc-pty / winc-typeset 其余 A 类
       ├─ 批次 B1  编辑器命令与视图
       ├─ 批次 B2  Git 参数处理（02630e3e、39de84e6、e47c4e9d）与批量读取（7db3991d、f7f71047、4eab7062）
       ├─ 批次 B3  LSP 编辑器侧（59b0c8ed、866b6e0c、f01098d9、384aa212、4e603c95）
       ├─ 批次 C1  Git log／compare／分支菜单／终端 dock／主题／设置页／i18n（非窗口类）
       ├─ 批次 C2  LSP 在 winc-app 的接入（a2e301e9、bfdf06f1、664781db、f0758090、87d62f2f、5d1dc8ee 等）
       └─ 登记暂缓：d966bb1c、b54b5000、c4ac2ba0、b34a24eb、ef7c443e
```

- B 类提交以 v0.2.145 代码状态为基线，先补 11-30 阶段 2–4 可减少 hunk 冲突。
- LSP 系列内部保持上游提交顺序；C2 放在 C1 之后，使非窗口类改动先稳定。

## 4. 与 fork 架构的接口

| 上游挂载点（一窗口一 `App`） | fork 落点（单窗口多项目） | 处理 |
| --- | --- | --- |
| `App` 字段持有语言服务器管理器，关闭 `App` 时 shutdown | `Project` 持有按项目工作目录的语言服务器管理器，`Request::CloseProject`（F06）与 `deferred_close`（F07）时 shutdown | C2 研究阶段核对上游字段与生命周期后确定；跨窗口共享（c4ac2ba0）不取 |
| `App` 级输入事件（`input/mouse`、`input/context_menu`）触发 LSP 请求 | `Shell::window_input`（F21）交接后的 `Project` 输入 | 逐 hunk，只取 LSP 分支，保留 fork 路由 |
| 上游设置项新增（LSP 开关、服务器配置） | `settings.rs` 的 `== Some(true)` 判定风格（F10 规则） | 新增默认值按上游，记录到 `fork-features.md` |

## 5. 兼容性

- i18n：en-US 与 zh-CN 键集一致；`git.ftl`、`settings.ftl`、`workspace.ftl` 的新键双语同时落地。
- `winc-lsp` 的 Cargo feature 与平台边界按上游；musl `cargo check` 覆盖 Unix 分支编译。
- 设置文件兼容：新增键缺省时行为与上游一致；fork 独有键不变。

## 6. 回滚

- 每条上游提交对应一个本地提交，可单独 `git revert`。
- 批次失败时在 `feat/upstream-02441-port` 上回退到上一批末尾；`dev` 在合回前不动。
- 合回 `dev` 用 `--no-ff`，整体可一次 revert。
