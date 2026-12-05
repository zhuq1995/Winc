# 设计：同步上游 v0.2.441

## 1. 边界

| 层 | 本轮处理 | 依据 |
| --- | --- | --- |
| A 组 crate（不依赖渲染器：`winc-core`、`winc-editor`、`winc-pty`、`winc-backend`、`winc-config`、`winc-search`、`winc-server`、`winc-syntax`、`winc-vim`、`winc-watch`、`winc-version`、`winc-emoji`、新建 `winc-lsp`、`xtask`） | 阶段 0 整 crate 镜像到 `upstream/main`；fork 改动过的文件按 `e7d6fefb` 为基线三方合并 | 不含 F 实现（F17 除外，三方合并保留）；探测 142 个 winc-app 编译错误随阶段 0 修完 |
| B 组 crate（依赖渲染器：`winc-render`、`winc-preview`、`winc-typeset`） | 阶段 0 整 crate 镜像到 `d970d730^`；fork 的 `winc-render` emoji 改动三方合并 | 上游 `d970d730` 起改用 crates.io `cpui-render` 并删除 `winc-render`，fork 保留自己的 `winc-render`；此后预览／排版改进登记为缺口 E07 |
| `winc-app`／`winc-i18n` 非区文件（编辑器命令、Git 参数与批量读取、视图、设置页、i18n） | B 类 108 条逐条移植，只取不重叠 hunk | 不触碰 F 文件 |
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
2. 阶段 0 用整 crate 镜像代替逐条提交：对 A／B 组目录 `git diff --name-only HEAD <target> -- <dir>` 列出差异，目标存在的文件 `git checkout <target> -- <path>`，目标已删除的文件 `git rm`；workspace `Cargo.toml` 取 A 组目标版本，再加回 `winc-render` 路径依赖与 `license = "GPL-3.0-or-later"`。
3. fork 改动过的 crate 文件（`git diff --name-only e7d6fefb dev -- crates ':!crates/winc-app' ':!crates/winc-i18n'`）逐个 `git merge-file -p <fork> <e7d6fefb> <target>`：结果等于目标版本的直接取目标（fork 改动是早先移植的上游内容）；无冲突且多出内容的保留合并结果并登记；有冲突的手工处理。fork 独有的 F17（`winc-editor/src/test_util.rs::quiet`）按此保留。
4. 镜像后 `cargo check -p winc-app --all-targets` 的错误按上游同期的 winc-app hunk 修正；承载 F 的文件只改调用侧，不整文件覆盖。
5. 每条提交落地后跑该 crate 的 `cargo test -p <crate>`；每批结束跑全量门禁。
6. 提交说明写目标 SHA、取舍、触碰的 F 编号与检查结果。

## 3. 顺序与依赖

```text
feat/upstream-02441-port 从 dev 建
  ├─ 阶段 0   A 组 crate 镜像到 upstream/main（fcd78edf）、B 组镜像到 d970d730^；修 winc-app 调用侧；全量门禁
  ├─ 批次 A   A 类 40 条中 winc-app 侧尚未随阶段 0 落地的 hunk
  ├─ 批次 B1  编辑器命令与视图
  ├─ 批次 B2  Git 参数处理（02630e3e、39de84e6、e47c4e9d）与批量读取（7db3991d、f7f71047、4eab7062）
  ├─ 批次 B3  LSP 编辑器侧（59b0c8ed、866b6e0c、f01098d9、384aa212、4e603c95）
  ├─ 批次 C1  Git log／compare／分支菜单／终端 dock／主题／设置页／i18n（非窗口类）
  ├─ 批次 C2a LSP 在 winc-app 的接入：以 c4ac2ba0^（630484be）的每 App 形态取 app/lsp.rs、app/lsp/*、view/lsp.rs、lsp.ftl，再逐 hunk 接入 app.rs／lifecycle／input／keymap／settings
  ├─ 批次 C2b c4ac2ba0 之后的 LSP 提交（465b1be5、a2e301e9、db8350c0、da2439ef 等）逐 hunk 移植到 C2a 形态；hub.rs 不取
  └─ 登记暂缓：d966bb1c、b54f5000、c4ac2ba0、b34a24eb、ef7c443e
```

- 阶段 0 的依据：fork 独立 crate 的真实基线是 `e7d6fefb`，11-30 阶段 2–4 的逐条移植在 `e7d6fefb..v0.1.970` 缺口上无法成立（`.trellis/tasks/11-30-sync-upstream-02145/research-baseline-gap.md`）；11-30 阶段 2–4 的 crate 侧由阶段 0 覆盖，winc-app 侧并入批次 A。
- B 类提交以阶段 0 之后的 crate 状态为基线。
- LSP 系列内部保持上游提交顺序；C2 放在 C1 之后，使非窗口类改动先稳定。

## 4. 与 fork 架构的接口

依据：[research/c2-lsp-mount-points.md](research/c2-lsp-mount-points.md)（`P:` = `c4ac2ba0^` = `630484be`，最后一个「每 `App` 自持语言服务器」的上游提交）。

| 上游挂载点（一窗口一 `App`） | fork 落点（单窗口多项目） | 处理 |
| --- | --- | --- |
| `App.lsp: lsp::Manager`（`P: app.rs:1068`；`Manager.servers: HashMap<ServerKey, Server>` 直接持 `Client`） | `Project` 新增同名字段；`Shared` 只加 `lsp_asked: RefCell<HashSet<String>>`（`P: winc.rs:168`） | C2a 以 `P:` 形态为准；`hub.rs`、`Shared::lsp`、`deliver_lsp`、`focus` 不取（c4ac2ba0 暂缓） |
| `UserEvent::Lsp(wake)`／`LspTask` 由所属 `App` 处理（`P: events.rs:510-511`） | `Winc::reserve` 发出的每项目 proxy（`winc.rs:408-416`）已把唤醒定向到所属 `Project::user_event`（`winc.rs:1029-1032` `recipient()`） | `winc.rs` 不加 LSP 分支 |
| 关窗：`close_window_now` → `stop_all_lsp()`（`P: closing.rs:407-412`）；`drop_closed` 保留隐藏窗口直到服务器退出 | F06 `finish_close` 的 `CloseProject` 分支（`closing.rs:379-383`）在保存／终端确认之后、`project_closed = true` 之前调用 `stop_all_lsp()`；`request_close_project` 不动。`settle_projects` 照常立即 `retain(open)` | `stop_all_lsp` 是非阻塞握手（`client.rs:326-336`），写线程 3 s 后终止进程（Windows 作业对象 `KILL_ON_JOB_CLOSE`；Unix 进程组 `SIGKILL`）；`close_lsp_problems`／`forget_lsp_features` 在 `stop_lsp` 内完成 |
| 退出：`advance_quit` 对首个窗口 `stop_all_lsp()` 并返回 `!shared.lsp.running()`（`U: winc.rs:762-765`；`P: winc.rs:690-692`） | F07 `advance_quit`（`winc.rs:525-580`）在回焦 `Quitting::active` 之前对所有项目 `stop_all_lsp()`，返回 `windows.iter().all(\|slot\| !slot.app.lsp_running())` 取代 `true`；`after_event` 继续 `settle` 直到 `Event::Stopped` 唤醒到达 | Unix 下这是避免孤儿服务器的唯一保障；`stop_all_lsp` 同时取消退出协商中回焦触发的 hover 请求 |
| `Winc::activate` → `hub.focus(key)`（`U: winc.rs:571`） | F01 交接重置清单加 `dismiss_lsp_hover()`、`dismiss_lsp_tooltip()`、`overlays.tooltip.lsp_dismissed = false` | `App.lsp.hover/tip/tips` 与 `hits.lsp_*` 属于离开的项目；进入的项目在 `prepare_frame` → `track_lsp()` 重建 |
| 输入：`Target::LspTip`／`Target::LspFix` 在 overlay 检查之后判定（`U: target.rs:436-474`） | `target_at` 中放在项目列表（F02 `project_list_at`）与 `sync_window_input`（F21）之后 | mouse／keyboard／wheel／context_menu 的 LSP 分支逐 hunk 加到 fork 对应文件 |
| 钩子写在 fork 没有的 v0.2.145 文件里（`keymap/presets.rs`、`keymap/action/{english,list}.rs`、`layout/settings/{pages,controls}.rs`、`app/settings/{switches,values,adopt}.rs`、`app/status/motion.rs`、`app/lifecycle/notice/`、`app/input/keyboard/`、`context_menu/{checks,labels}.rs`、`app/hover.rs`、`app/editor/links.rs`、`app/workspace/tab_windows.rs`、`app/preview/markdown/suggest.rs`） | 11-30 阶段 2–4 先补基质；仍缺的文件按 `P:` 版本写进 fork 等价文件（`keymap/table.rs`、`layout/settings.rs`、`context_menu/present.rs`、`status/status_bar.rs`） | C2a 的前置条件 |
| 设置：`lsp.enabled`、`lsp.autoStart`、`lsp.commands.<lang>`；状态 `lspApproved`／`lspIgnored` | 缺省按上游：`enabled` false（`unwrap_or(false)`）、`autoStart` false（`== Some(true)`）、`commands` 空 map，服务器目录 `winc_lsp::SERVERS`（9 个） | `State` JSON 新键旧构建忽略；按项目持有与退出等待是 fork 独有行为，交付时登记为 F22「语言服务器按项目持有」 |
| 依赖：`winc-lsp.workspace = true`（`winc-app`、`winc-editor`）、`globset`、`windows-sys.workspace` | workspace `Cargo.toml` 加 `winc-lsp`、`globset`、`windows-sys = "0.59"`；`crates/winc-app/Cargo.toml:70` 的本地声明改为 `workspace = true` 带 feature 列表 | `workspace = true` 在清单解析期解析，缺条目时 musl `cargo check` 在编译前失败 |
| i18n：`lsp.ftl` 51 键、`settings.ftl` 7 键、`commands.ftl` 9 键；`catalog.rs` `FILES` 含 `"lsp"` | `FILES` 在 `"menu"` 之后加 `"lsp"`；双语同时落地 | 缺 `FILES` 条目时 `t!("lsp-…")` 回退为键名 |
| 测试：`app/lsp/tests.rs`、`app/snapshot/lsp.rs` 基于多窗口 harness；`lsp.rs` 的 `#[cfg(all(test, unix))] mod tests` | unix-only 模块保持；快照测试按 fork 单窗口 harness（`winc/tests.rs`，F17）重写 | musl `cargo check` 不编译测试代码 |
| 通知：上游 `Notices` 队列 | fork `App::notice` 单条 API（`app.rs:932`） | `offer_lsp`／`lsp_module_changed` 经单条 API 投递 `NoticeAction::EnableLsp` |
## 5. 兼容性

- i18n：en-US 与 zh-CN 键集一致；`git.ftl`、`settings.ftl`、`workspace.ftl` 的新键双语同时落地。
- `winc-lsp` 的 Cargo feature 与平台边界按上游；musl `cargo check` 覆盖 Unix 分支编译。
- 设置文件兼容：新增键缺省时行为与上游一致；fork 独有键不变。`State` JSON 新增 `lspApproved`／`lspIgnored`，旧构建忽略未知键。
- `winc-editor` `Folds::edit` 签名随 `document/lsp.rs`（`Attached::edit`）变化，调用点与 `folding.rs` 的 hunk 一起落地。

## 6. 回滚

- 每条上游提交对应一个本地提交，可单独 `git revert`。
- 批次失败时在 `feat/upstream-02441-port` 上回退到上一批末尾；`dev` 在合回前不动。
- 合回 `dev` 用 `--no-ff`，整体可一次 revert。
