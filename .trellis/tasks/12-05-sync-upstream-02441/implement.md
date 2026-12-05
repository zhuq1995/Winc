# 执行计划：同步上游 v0.2.441

固定值：`old_dev` = 建分支时的 `dev` HEAD；`target` = `upstream/main` `fcd78edf`（v0.2.441）；B 组 crate 的目标 = `d970d730^`（上游改用 `cpui-render` 之前的最后一个提交）；三方合并基线 = `e7d6fefb`。

## 0. 阶段 0：独立 crate 基线（用户 2026-12-05 决定：A 组直接取 v0.2.441，B 组取 `d970d730^` 并登记缺口）

- [x] 0.1 前置：`git switch -c feat/upstream-02441-port dev`（`old_dev` = `22200c42`）；基线 `cargo test --workspace --no-fail-fast` → 1966 passed / 0 failed（`target/baseline/test-02441.log`）。
- [x] 0.2 A 组镜像到 `fcd78edf`：`crates/{winc-core,winc-editor,winc-pty,winc-backend,winc-config,winc-search,winc-server,winc-syntax,winc-vim,winc-watch,winc-version,winc-emoji,winc-lsp}` 与 `xtask`；目标存在的文件 `git checkout fcd78edf -- <path>`，目标已删除的 7 个文件 `git rm`。
- [x] 0.3 B 组镜像到 `d970d730^`（`d92e169e`）：`crates/{winc-render,winc-preview,winc-typeset}`；`winc-render` 删除的 `text/sequence.rs` 与 tests 一并 `git rm`。
- [x] 0.4 workspace `Cargo.toml` 取 `fcd78edf` 版本，加回 `winc-render = { path = "crates/winc-render" }` 与 `license = "GPL-3.0-or-later"`；删除未使用的 `cpui-render`／`cpui-icons` 依赖与 `[profile.release.package.cpui-render]` 段；`Cargo.lock` 由 cargo 重新解析。
- [x] 0.5 三方合并（`git merge-file -p <fork> <e7d6fefb> <target>`）：68 个文件 → 取目标 54、目标已删除 7、无差异 1、手工合并 6。保留 F12（`Entry.is_symlink` + `parse.rs` 的 `SYMLINK_MODE` 判定）与 F17（`test_util::quiet`）。记录见 `research/crate-sync-merge.md`。
- [x] 0.6 `cargo check --workspace --all-targets`：EXIT=0，无警告。winc-app 调用侧按上游 API 逐处对齐（Git `pull`/`sync`/`outgoing`/`push_to`/`status`、`State::update(current)`、`winc_editor::proxy`、`config.system_proxy`、`Changes.repository`、`Worktree.oid`、`Askpass.credential_helper`、`show_diff_in(.., None)`、`clone_repository(cancel, progress)`、`FontWeights`、`winc_emoji` 序列函数、`RenderWhitespace::Leading` 绘制、`Session.places`、`Sheet::row_count/row/merges`）；承载 F 的文件只改调用侧。对照表见 `research/crate-sync-merge.md` §「winc-app 调用侧修正」。
- [x] 0.7 `cargo test --workspace --no-fail-fast`：51 个 suite 全 ok，2443 passed / 0 failed / 103 ignored（基线 1966 passed）。失败逐类修：i18n 补 42 键 + 新建 `lsp.ftl`；winc-config 文案取上游；winc-app 5 项按上游行为修正（含 `RenderWhitespace::Leading` 生效）；xtask 7 项恢复 fork 的 `file_types.rs`、删除 `linux_baseline.rs`、dmg 的文件类型断言改为子集。
- [x] 0.8 门禁：`cargo fmt --all --check` EXIT=0、`cargo clippy --workspace --all-targets` 无 error/warning；`fork-features.md` 登记 E06/E07 与阶段 0 说明；提交「chore(upstream): 独立 crate 基线对齐 v0.2.441」。

## 1. 研究与报告（只读，确认前不改代码）

- [x] 1.1 固定范围：`HEAD` = `93f2a3f0`（研究基线，建分支时以 0.1 的 `dev` HEAD 为 `old_dev`）；`upstream/main` = `fcd78edf`；`rev-list --left-right --count` = 71／1271；非 merge 提交 298。
- [x] 1.2 逐提交分类表 `research/commit-tiers.md`（298 行：A 40／B 108／C 150；feat 95）。生成脚本 `%TEMP%\tiers.py`，路径规则见 `research/tier-regex.txt`。
- [x] 1.3 `merge-report.md`：范围、上游功能清单（2.1–2.6）、自有功能影响面、冲突范围（整仓预演 141 个冲突文件，不采用）、验证方案、建议方案。
- [x] 1.4 `fork-preservation.md`：F01–F21 合并前列、目标上游处理；E01–E05；暂缓 5 条（`d966bb1c`、`b54f5000`、`c4ac2ba0`、`b34a24eb`、`ef7c443e`）。
- [x] 1.5 F13 契约核对：菜单入口、忙碌可用、复制真实名称一致；上游多出与 `Rename`／`Delete` 同组及 `git-branch-copied` 提示，fork 测试 `branch_ops_are_grouped_with_separators` 断言独立分组 → 「上游等价（候选）」，分组取舍列入 1.7。
- [x] 1.6 C2 研究 `research/c2-lsp-mount-points.md`：以 `c4ac2ba0^`（`630484be`）的每 `App` 形态为准，`hub.rs` 不取；fork 独有接入点为 F06 `finish_close`、F07 `advance_quit`、F01 `activate` 重置清单、`target_at` 判定顺序、workspace 依赖与 `catalog.rs` `FILES`；已写入 `design.md` 第 4 节。
- [x] 1.7 待决项征询用户（2026-12-05）：① 品牌 `e5a577a3`／`29c77825` → 不取，登记 E06；② F20 `f710085c`、`4480c357`／`c97ca6f3`、`b0a57f6f`、`389a63be` → 全部不取，登记 E04 待决；③ F13 → 采用上游分组与提示，改「上游等价」；④ `a88d32b7` → 不取。决定写入 `fork-preservation.md`「用户决定」节与 `merge-report.md` 2.5。
- [x] 1.8 **评审门**：用户回复「实施」确认方案 A；`54717e6c`／`43355d47` 工作流仓库条件按建议不取。执行 11-30 阶段 2 第 1 批时发现基线缺口（`11-30-sync-upstream-02145/research-baseline-gap.md`），用户改为先做本任务阶段 0（A 组直接取 v0.2.441，B 组取 `d970d730^` 并登记缺口）。

## 2. 建分支

- [ ] 2.1 `git switch -c feat/upstream-02441-port dev`；记录 `old_dev`。
- [ ] 2.2 基线：`cargo test --workspace --no-fail-fast 2>&1 | tee target/baseline/test-02441.log`。

## 3. 批次 A（独立 crate）

- [x] 3.1 A1 `winc-lsp` 随阶段 0 的 A 组镜像落地（`crates/winc-lsp` 整目录、workspace 依赖、`winc-editor` 依赖）；`cargo test -p winc-lsp`、`cargo check --target x86_64-unknown-linux-musl -p winc-lsp` 在 0.8 执行。
- [ ] 3.2 A2 其余 A 类的 crate 侧随阶段 0 落地；剩余 winc-app 侧 hunk 按 `research/commit-tiers.md` 顺序逐条 `git diff <sha>^ <sha> -- crates/winc-app/... | git apply --reject --whitespace=nowarn`，`.rej` 手工落地；每条 `cargo test -p winc-app -- <module>`。
- [ ] 3.3 A 批门禁：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace --no-fail-fast`，与 `target/baseline/test-02441.log` 比对。
- [ ] 3.4 更新保留表中独立 crate 相关行；提交。

## 4. 批次 B（winc-app／i18n 非区）

- [ ] 4.1 B1 编辑器命令与视图；B2 Git 参数处理与批量读取；B3 LSP 编辑器侧。每条只取不重叠 hunk；i18n 新键双语同时落地。
- [ ] 4.2 每批门禁同 3.3；F 相关行记入保留表；提交。

## 5. 批次 C（触碰 F 文件）

- [ ] 5.1 C1 非窗口类：Git log／compare、分支菜单、终端 dock、主题、设置页、i18n。逐 hunk：F 所在 hunk 保留 fork，其余取上游；每条记录取与不取的 hunk。
- [ ] 5.2 C2a LSP 在 winc-app 的接入：`git checkout 630484be -- crates/winc-app/src/app/lsp.rs crates/winc-app/src/app/lsp/ crates/winc-app/src/view/lsp.rs` 与 `crates/winc-i18n/locales/{en-US,zh-CN}/lsp.ftl`（fork 不存在的文件，不含 F）；`catalog.rs` `FILES` 加 `"lsp"`；`Shared` 加 `lsp_asked`；`Project` 加 `lsp: lsp::Manager`；钩子按 `design.md` 第 4 节逐 hunk 接入 `app.rs`、`lifecycle/{startup,events,window,notice,closing}.rs`、`input/*`、`keymap/*`、`layout/settings.rs`、`app/settings*`、`view/settings.rs`。fork 独有三处：F06 `finish_close` 的 `CloseProject` 分支加 `stop_all_lsp()`；F07 `advance_quit` 对所有项目 `stop_all_lsp()` 并返回 `all(!lsp_running())`；F01 `activate` 重置清单加 LSP 悬停／提示清理。`target_at` 的 LSP 目标判定放在项目列表与 `sync_window_input` 之后。快照测试按 fork harness 重写。
- [ ] 5.2b C2b c4ac2ba0 之后的 LSP 提交（`465b1be5`、`a2e301e9`、`db8350c0`、`da2439ef`、`36dcf82e`、`1866e218` 等）逐 hunk 移植到 C2a 形态；`hub.rs` 相关 hunk 不取。
- [ ] 5.3 每批门禁同 3.3；`cargo test -p winc-app -- --list` 确认 F 功能测试被加载；F07／F08／F21 专项回归（实际窗口关闭、进程退出、重启恢复、原生命中交接）。
- [ ] 5.4 `cargo check --target x86_64-unknown-linux-musl -p winc-app --all-targets`。
- [ ] 5.5 **评审门**：逐个核对报告里「可移植」「同文件迁就」提交在结果中有对应实现；「依赖窗口结构」「排除」不在结果树中；向用户报告 F01–F21 结果。

## 6. 交付

- [ ] 6.1 更新 `.agents/skills/winc-merge-upstream/references/fork-features.md`（F 行、已移植清单、不合并登记）、`fork-maintenance.md`、相关 `.trellis/spec/backend/`。
- [ ] 6.2 `git switch dev && git merge --no-ff feat/upstream-02441-port`；提交说明含目标 SHA、取舍、触碰的高频函数、F 编号与检查结果。
- [ ] 6.3 按授权推送；检查远端结果后报告。
- [ ] 6.4 任务产物记录：`merge-report.md`、`fork-preservation.md`、`research/commit-tiers.md`、门禁日志路径；journal 追加条目。

## 回滚点

- 每条上游提交一个本地提交：`git revert <local-sha>`。
- 批次失败：在 `feat/upstream-02441-port` 回退到上一批末尾；`dev` 不动。
- 合回后整体回退：`git revert -m 1 <merge-sha>`。
