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

- [x] 2.1 分支 `feat/upstream-02441-port` 从 `dev` 的 `22200c42` 建；`old_dev` = `22200c42`。
- [x] 2.2 基线 `target/baseline/test-02441.log`：1966 passed / 0 failed。

## 3. 批次 A（独立 crate）

- [x] 3.1 A1 `winc-lsp` 随阶段 0 的 A 组镜像落地（`crates/winc-lsp` 整目录、workspace 依赖、`winc-editor` 依赖）；`cargo test -p winc-lsp`、`cargo check --target x86_64-unknown-linux-musl -p winc-lsp` 在 0.8 执行。
- [x] 3.2 A2 其余 A 类的 crate 侧随阶段 0 落地。winc-app 侧可行性见 `research/winc-app-port-block.md`：范围内 234 条触碰 `winc-app`／`winc-i18n` 的提交里，全部文件可应用的 4 条已落地（`2db8198c`、`a72d3ad6`、`8d2afb17`、`8bf787b7`），其余 116 条部分可应用、114 条无文件可应用，阻塞在 E02（`winc-app` 基线停在 v0.1.733，缺上游新增的 273 个文件与一窗口一 `App` 结构）。
- [x] 3.3 A 批门禁：`cargo fmt --all --check`、`cargo clippy -p winc-app --all-targets`、`cargo check -p winc-app --all-targets` 通过；落地提交的模块测试 22 + 20 通过。
- [x] 3.4 更新保留表与不合并登记（E08）；提交。

## 4. 批次 B（winc-app／i18n 非区）

- [ ] 4.1 批次 B 全量受阻，原因同 3.2（`research/winc-app-port-block.md`）：B1／B2／B3 的提交写在 v0.2.145 的 `winc-app` 结构上，fork 缺 196 个相关文件与调用侧。
- [ ] 4.2 可人工改写的条目按 `merge-report.md` 2.x 挑选，走方案 C 单独立项；F 相关行记入保留表。

## 5. 批次 C（触碰 F 文件）

- [ ] 5.1 C1／C2a／C2b 全量受阻：C1 的逐 hunk 取舍需要上游 `winc-app` 结构（`view/git/*`、`layout/settings/*`、`app/input/*` 已重排），C2a 的 `app/lsp.rs`、`app/lsp/*`、`view/lsp.rs` 依赖 `app.rs`、`lifecycle/*`、`keymap/*`、设置页的新形态；fork 缺 196 个相关文件。设计见 `design.md` 第 4 节，现状见 `research/winc-app-port-block.md`。
- [x] 5.2 F07／F08／F21 专项回归：`project_switch_transfers_native_hit_test_updates` 1 passed；`closing_the_shared_window_` 2 passed。本轮未改 `winc-app` 结构、窗口层与 F 实现文件。
- [ ] 5.3 musl 检查与评审门随方案决定后执行。

## 6. 交付

- [ ] 6.1 更新 `.agents/skills/winc-merge-upstream/references/fork-features.md`（F 行、已移植清单、不合并登记）、`fork-maintenance.md`、相关 `.trellis/spec/backend/`。
- [ ] 6.2 `git switch dev && git merge --no-ff feat/upstream-02441-port`；提交说明含目标 SHA、取舍、触碰的高频函数、F 编号与检查结果。
- [ ] 6.3 按授权推送；检查远端结果后报告。
- [ ] 6.4 任务产物记录：`merge-report.md`、`fork-preservation.md`、`research/commit-tiers.md`、门禁日志路径；journal 追加条目。

## 回滚点

- 每条上游提交一个本地提交：`git revert <local-sha>`。
- 批次失败：在 `feat/upstream-02441-port` 回退到上一批末尾；`dev` 不动。
- 合回后整体回退：`git revert -m 1 <merge-sha>`。

## 取代关系

阶段 0（独立 crate 基线对齐）与批次 A2 的结果保留在 dev 的历史中（`d6579b29`、`9c30820b`、`0ff66018`）。批次 B/C 因 fork 的 winc-app 停在 v0.1.733 结构而无法按 hunk 移植，改由 `12-05-upstream-base-migration`（以 `fcd78edf` 为基线重做自有功能，2026-12-06）取代。
