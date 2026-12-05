---
name: winc-merge-upstream
description: 维护 Winc fork 的上游检查、合并、合并后回归与本地 Windows 打包。合并只取不影响自有功能（F01–F21）的上游改动，默认按功能逐条移植，不做覆盖式整仓合并；用于“检查上游更新”“同步上游”“合并 upstream/main 或 upstream/dev”“合并后自有功能缺失”“给 Winc 打包”，先调查并输出可合并内容报告、经确认后再实施合并；合并以自有功能优先，仅当上游实现完全一致时才替换，并按自有功能清单核对无冲突文件、设置默认值、菜单入口和窗口架构迁移，同时核对当前分支的工具文件版本管理。
---

# Winc 上游同步

## 0. 红线与确认门槛

| 红线 | 内容 |
| --- | --- |
| 自有功能优先 | 合并结果保留功能清单 F01–F21 的行为、入口与默认值。任一功能因本轮合并消失、降级或需要重做，本轮视为未完成。 |
| 合并范围 | 只取不触碰自有功能的改动。上游提交落在 F01–F21 的实现文件或行为上时，整条不取；同一个提交里既有无关改动又有触碰自有功能的改动时，只取前者。默认做法是按功能逐条移植。 |
| 采用上游实现的唯一条件 | 上游实现了与自有功能**完全一致**的功能（如真实 Git 索引提交），且逐项核对行为、入口、默认值与失败处理一致，才可替换并删除 fork 副本。功能只是相近或只覆盖一部分时保留 fork 实现。 |
| 禁止覆盖式合并 | 整仓 `git merge` 与 `checkout --theirs` 只用于不承载自有功能的文件。承载自有功能的文件不得整文件取上游；以「先合过来再改回去」的方式覆盖自有实现在本技能内不成立。 |
| 先调查后实施 | 报告的合并方案经用户确认前，只做只读调查（fetch、diff、merge-tree、日志、编译探测），不改冲突文件、不建合并提交、不建合并分支。 |
| 范围纪律 | `.github/workflows/ci.yml` 保持删除；禁止对 dev rebase、force push 或用硬重置清除用户改动；推送按授权执行。 |
| 记录纪律 | 决策与取舍写入任务产物；过程记录归 `docs/notes/`。 |

## 1. 调查并汇报（未获确认不实施合并）

1. 读取仓库通用 `AGENTS.md`、当前 Trellis 工作流、[维护规则](references/fork-maintenance.md) 与 [自有功能清单](references/fork-features.md) 全文。Fork 规则集中在本技能 references。按当前任务状态接续；创建任务遵守当前会话的授权。
2. 用户只要求检查时，执行获取远端引用、差异分析和报告。用户限制只用本地引用时跳过 fetch。合并、改代码、打包、安装与推送各按授权执行；仅打包时直接使用 [Windows 打包步骤](references/windows-packaging.md) 和 F20，记录构建 HEAD 与产物结果。
3. 记录当前工作区的分支、HEAD、脏文件和本地领先提交：

   ```bash
   git status --short --branch
   git remote -v
   git worktree list
   git rev-parse HEAD
   timeout 30 git fetch upstream --prune
   git rev-list --left-right --count HEAD...upstream/main
   git log --oneline HEAD..upstream/main
   git log --oneline upstream/main..upstream/dev
   ```

4. 默认目标为 `upstream/main`。仅在用户明确要求开发线时选 `upstream/dev`；若 main 已含 dev，使用 main。把目标解析成固定提交，记为 `target`，把合并前 dev 记为 `old_dev`，后续比较使用这两个值。
5. 读取当前 `VERSION` 与目标版本，统计文件变化并预演冲突：

   ```bash
   git diff --stat "$old_dev" "$target"
   git diff --name-status "$old_dev" "$target"
   git merge-tree --write-tree --name-only "$old_dev" "$target"
   ```

   `merge-tree` 返回 1 且列出冲突时，按预演结果处理；其他执行错误单独排查。
6. 整理可合并内容，写进任务 `merge-report.md`，结构见 [合并报告模板](references/merge-report.md)。必含：

   | 部分 | 内容 |
   | --- | --- |
   | 范围 | `old_dev`、`target`、版本、提交数、文件与行数统计 |
   | 上游功能清单 | `git log --no-merges --oneline "$old_dev".."$target" --grep='^feat'` 逐条分类：可移植（不依赖窗口层）、依赖窗口重写、与自有功能重叠、排除（登记在 [不合并登记](references/fork-features.md#不合并的上游功能登记)） |
   | 自有功能影响面 | 每个 F 编号：本轮上游是否改动其实现文件、上游是否有等价实现、合并风险、保留方式 |
   | 冲突范围 | 冲突文件清单、hunk 数、按「取上游 / 保留 fork / 手工三方」分组 |
   | 验证方案 | 每类改动对应的门禁命令与平台边界 |
   | 建议方案 | 默认推荐按功能移植（只取不触碰自有功能的提交）。整仓合并仅在报告逐文件证明「不承载自有功能」时作为备选，并单列会对 F01–F21 造成的影响与恢复代价。上游改动写在结构与 fork 差异过大的文件上时，另列基线迁移（以 `target` 为基底重做 F01–F21，见 3.8）并估算工作量。每个方案标明工作量与风险 |
7. 向用户报告结论与建议方案，等待确认。用户确认前不进入第 2 步之后的任何写操作；用户只要求检查时到此结束。

## 2. 建立功能保留表

1. 在任务中保存 `fork-preservation.md`，为 reference 中每个功能编号建立一行：

   | ID | 行为、入口及默认值 | 合并前实现与测试 | 目标上游的处理 | 合并后实现与检查结果 | 状态 |
   | --- | --- | --- | --- | --- | --- |

2. 状态使用「保留」「上游等价」「原有缺口」「待验证」「回归」。每行写具体文件、函数、命令及结果；不适用的配置默认值写明原因。
3. 先盘点现有 fork 差异，再看本轮上游变动，覆盖自动合并成功的文件：

   ```bash
   git log --no-merges --oneline "$target..$old_dev"
   git diff --name-status "$target" "$old_dev"
   git log --oneline "$old_dev..$target"
   ```

4. 逐项对照当前代码、相关提交和实际加载的测试。文件存在、符号存在、编译通过都只算定位依据。核对 `mod tests`、`cfg` 条件和测试枚举，检查默认配置与显式配置两条路径。
5. 把 reference 的回归覆盖边界列入合并前基线。现有缺口保持可见；本轮引入的缺失标为回归。新增 fork 行为追加稳定编号，已有编号保留。

## 3. 实施（默认按功能移植）

1. 开始修改前确认规划和任务已激活、应用工作区干净。已有本地改动按归属处理，保留用户尚未提交的内容。
2. 默认按功能移植：从 `dev` 建 `feat/upstream-<版本>-port`，每条上游提交单独落地并提交，只取报告「可移植」与「同文件迁就」清单里的提交：

   ```bash
   git diff <sha>^ <sha> -- <path>... | git apply --reject --whitespace=nowarn
   ```

   移植方式说明见 [功能清单的已移植清单](references/fork-features.md#已移植的上游提交)。不用 `git cherry-pick`：分叉基线上它会把上游其他提交的内容一并带入。
3. 整仓 `git merge` 属于例外路径，仅在报告逐文件证明「冲突文件都不承载自有功能」且用户批准后执行；main 试验方案使用 `merge/upstream-main` 分支：

   ```bash
   git switch -c merge/upstream-main dev
   git merge --no-ff --no-commit "$target"
   ```

   已有同名分支先查归属，再选不冲突名称。
4. 取舍按红线执行：fork 自有功能所在代码默认保留 fork 实现；只有上游实现了完全一致的功能，才改取上游并删除 fork 副本。同一个文件里两类改动共存时逐个 hunk 决定，写入保留表。
5. 承载自有功能的文件不整文件覆盖。确需取上游整文件时，先确认该文件不含任何 F 实现，并对照保留表说明原有 fork 差异如何落地；`checkout --theirs` 只更新工作区，整文件覆盖还会删去自动合并保留的内容，需要重新核对并暂存。取上游导致某项 F 功能在结果树中不存在时，本轮不再继续，回到报告向用户说明。
6. 按 reference 重点检查：窗口句柄、渲染器与 Windows `WindowInput` 一同交接（F01/F21）、系统关闭退出全部项目及重启恢复（F07/F08）、提示与异步保存、暂存区四处默认值、两个复制菜单、关闭入口、双语键集、CI 删除与工具文件跟踪。
7. 上游重写窗口生命周期时，按维护规则转为 tag 补丁集或向上游提交功能，把窗口交接的重新推导写入任务设计；后续范围遵守用户已作出的决定，交接未完成时保持试验分支，结果不合成到 dev。
8. 基线迁移属于独立设计任务，经用户确认后执行：`git switch -c feat/upstream-base "$target"`，先恢复仓库级差异（工具文件、E 登记的删除项、fork 的 README），再做基线提交并保存基线门禁结果；非窗口层 F 按 reference 重做，窗口层按 `git merge-file` 以分叉点为 base、`dev` 为 theirs 做三方合并后逐个解析冲突，冲突取舍写入保留表。验收与交付同第 4、5 节；合回 dev 后 `target` 是 dev 的祖先。

## 4. 验收

1. 运行范围检查（整仓合并路径先确认 `git diff --name-only --diff-filter=U` 为空）：

   ```bash
   git diff --name-only --diff-filter=U
   git diff --check
   cargo fmt --all --check
   cargo clippy --workspace --all-targets
   cargo test --workspace --no-fail-fast
   ```

   格式差异只修本次触碰范围，避免全仓无关改动。Windows Git Bash 的测试 PATH 含 Git 的 `cmd` 目录；临时仓库保持 LF，使用进程级配置或 fixture 配置，保留机器全局设置。
2. 用 `cargo test -p winc-app -- --list` 确认功能测试被加载，按 reference 运行对应检查。Windows 上的 `cargo check --target x86_64-unknown-linux-musl -p winc-app --all-targets` 只检查 Unix 分支编译；运行 Unix/macOS 行为测试需要对应环境。
3. 实际核对项目切换、终端继续运行、保存/退出确认、暂存索引与复制菜单。Windows 窗口或退出路径受影响时，执行 reference 的 F07/F08/F21 专项回归，包含实际窗口关闭、进程退出和重启恢复。离屏快照只覆盖绘制或请求时，在保留表注明其范围。
4. 逐个核对报告里列为「可移植」「同文件迁就」的上游提交在结果中有对应实现；列为「排除」「依赖上游窗口结构」的确认结果树中没有它们的改动。
5. 每个 F 编号给出结果。回归及本轮受影响的待验证项阻止合回 dev；原有缺口另列后续任务，保留基线证据。已知测试失败也需与基线比较，不能据测试名直接豁免。

## 5. 提交与交付

1. 在本轮分支提交，说明目标提交、取与不取的取舍、触碰的上游高频函数、F 编号及检查结果。按功能移植的分支检查通过后 `--no-ff` 合回 dev；整仓合并的分支另需 `git merge-base --is-ancestor "$target" dev` 成立。
2. 按授权推送准确的分支；检查远端结果后才报告推送完成。失败时保留试验分支，按合并状态使用 `git merge --abort`；禁止对 dev rebase、force push 或用硬重置清除用户改动。
3. 更新本技能 references 的实现位置、默认值、维护规则与覆盖范围，以及相关 spec。Fork 说明集中在本技能中维护。`.trellis/`、`.agents/`、`.pi/` 随项目在当前开发分支直接版本管理；按任务范围显式暂存技能、规范、任务、journal 和应用文件。
4. 报告版本与提交、功能保留表、检查结果、未解决项和分支状态。检查结果逐项列「实际运行／只编译／静态定位／待验证」及平台；格式化与原生窗口相关项明确说明 Unix 条件、Windows 测试和 musl 编译各自的覆盖边界。用户要求打包时，按 Windows 打包步骤与 F20 检查包内主程序和当前构建的哈希，并提供产物路径。
