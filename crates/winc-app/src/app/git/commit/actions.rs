//! 提交和回滚：先保存要提交的文件、请用户确认回滚，在后台运行 git 并收下结果。

use std::sync::{Arc, PoisonError};

use winc_editor::format::Cancel;
use winc_editor::git::Synced;
use winc_i18n::t;

use super::*;
use crate::app::git::branch::{Then, keep_changes};
use crate::app::lifecycle::notice::NoticeAction;

/// 回滚的目标。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollbackTo {
    /// 暂存区和工作区都恢复为 `HEAD` 中的内容。
    Head,
    /// 工作区恢复为暂存区中的内容，暂存区不动。
    Index,
}

/// 分支行右端同步控件的状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SyncState {
    /// 仓库没有配置远程。
    NoRemote,
    /// 这时不同步：不在分支上、有进行中的操作，或者在修改上一次提交。
    Hidden,
    /// 和上游一致。
    InSync,
    /// 分支还没有上游：发布到远程。
    Publish,
    /// 领先上游这么多个提交：推送。
    Push(u32),
    /// 落后上游这么多个提交：拉取。
    Pull(u32),
    /// 两边都有新提交：同步。
    Both {
        /// 领先的提交数。
        ahead: u32,
        /// 落后的提交数。
        behind: u32,
    },
}

/// 需要确认的推送（见 [`App::ask_push`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PushIntent {
    /// 把还没有上游的当前分支发布到这个远程，并设为上游。
    Publish(String),
    /// 把当前分支推送到上游。
    Push,
    /// 同步：拉取上游的新提交，再推送本地的提交。
    Sync,
}

/// 推送的确认框里最多列出几个提交的标题：确认框不能滚动，一屏之内读得完；超出的写明个数，
/// 全部提交在「查看提交」打开的日志里。
pub(crate) const PUSH_PREVIEW: usize = 8;

/// 提交成功后按钮显示「✓ 已提交」的时长（经验值）。
///
/// 短于状态栏提示的显示时长，足以让用户确认提交已完成。
pub(in crate::app) const COMMITTED_SHOWN: Duration = Duration::from_millis(1600);

impl App {
    /// 分支和上游的关系决定的同步控件状态。
    pub(crate) fn git_sync_state(&self) -> SyncState {
        let Some(status) = self.git.status.as_ref() else {
            return SyncState::Hidden;
        };
        if self.git.remotes.is_empty() {
            return SyncState::NoRemote;
        }
        let on_branch = matches!(status.head, Some(Head::Branch(_)));
        if !on_branch || status.operation.is_some() || self.git.commit.amend {
            return SyncState::Hidden;
        }
        // 分支列表还没读到时不知道有没有上游。
        if self.git.branches.is_empty() {
            return SyncState::Hidden;
        }
        if !self.has_upstream() {
            return SyncState::Publish;
        }
        match (status.ahead, status.behind) {
            (0, 0) => SyncState::InSync,
            (ahead, 0) => SyncState::Push(ahead),
            (0, behind) => SyncState::Pull(behind),
            (ahead, behind) => SyncState::Both { ahead, behind },
        }
    }

    /// 点击同步控件：有差异时同步，没有上游时发布，其余时候获取远程更新。
    ///
    /// 会推送的发布和同步先确认（[`App::ask_push`]）；只拉取时不确认。
    pub(in crate::app) fn git_sync(&mut self) {
        match self.git_sync_state() {
            SyncState::Publish => self.run_branch_command(MenuCommand::GitPush),
            SyncState::Push(_) | SyncState::Both { .. } => self.ask_push(PushIntent::Sync),
            SyncState::Pull(_) => self.run_git_sync(false),
            SyncState::NoRemote | SyncState::Hidden | SyncState::InSync => {
                self.run_branch_command(MenuCommand::GitFetch);
            }
        }
    }

    /// 在后台同步（[`winc_editor::git::Git::sync`]）；需要强制推送而 `force` 为假时转为询问。
    /// 确认强制推送以后，询问前一并提交了的其他仓库照样推送出去。
    pub(in crate::app) fn run_git_sync(&mut self, force: bool) {
        let others = match force {
            true => std::mem::take(&mut self.git.commit.force_others),
            false => Vec::new(),
        };
        self.run_git_sync_with(others, force);
    }

    /// 同步当前分支，之后把一并提交了的其他仓库 `others` 推送出去（见 [`push_others`]）。
    /// 需要先确认强制推送时记下 `others`，确认以后再推（见 [`App::run_git_sync`]）。
    fn run_git_sync_with(&mut self, others: Vec<PathBuf>, force: bool) {
        self.git.commit.force_others = others.clone();
        self.git_operate_then(t!("git-op-sync").into(), move |git, root| {
            let (synced, then) = keep_changes(git, root, t!("git-op-sync"), |git| {
                git.sync(root, force, None)
            })?;
            Ok(match synced {
                Synced::Done(summary) => {
                    push_others(git, &others)?;
                    (summary, then)
                }
                Synced::NeedsForce(count) => (String::new(), Then::ConfirmForcePush(count)),
            })
        });
    }

    /// 发布、推送或同步当前分支前用提示框确认，写明推到哪个远程仓库；配置项 `git.confirmPush`
    /// 为 `false`（提示框上勾选过「不再询问」）时不询问，直接执行。
    pub(in crate::app) fn ask_push(&mut self, intent: PushIntent) {
        if self.config.git_confirm_push == Some(false) {
            self.run_push(intent);
            return;
        }
        // 先在后台读出会送出的提交，读到以后再问（[`App::take_push_preview`]）：确认框里列出它们，
        // 推送之前看得到送出去的是什么。
        let slot = Arc::clone(&self.git.push_preview);
        let Some(root) = self.git.root.clone() else {
            return;
        };
        self.spawn_git(UserEvent::GitStatus, move |tool| {
            let target = match intent {
                PushIntent::Publish(_) => winc_editor::git::Outgoing::Publish,
                _ => winc_editor::git::Outgoing::Upstream,
            };
            let read = (tool.ok()).map(|git| git.outgoing(&root, target, "HEAD", PUSH_PREVIEW));
            let (subjects, total) = read.and_then(Result::ok).unwrap_or_default();
            *slot.lock().unwrap_or_else(PoisonError::into_inner) = Some((intent, subjects, total));
        });
        // 没有事件循环（测试中）时后台的工作已经就地做完：直接取用。
        self.take_push_preview();
    }

    /// 后台读到了会送出的提交：弹出确认框，说明后面列出这些提交的标题；超出的写明还有几个。
    ///
    /// 第二个按钮「查看提交」打开 Git 日志：送出的就是上游的标记上面的那些提交，点开能看各自
    /// 改了哪些文件。
    pub(in crate::app) fn take_push_preview(&mut self) {
        let preview = (self.git.push_preview.lock())
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let Some((intent, subjects, total)) = preview else {
            return;
        };
        // 推送和发布用推送对话框：可以改远程和目标分支、一并推送标签。同步先拉取再推送，目标
        // 不能改，仍用提示框确认。
        if intent != PushIntent::Sync {
            self.open_push_dialog(intent, subjects, total);
            return;
        }
        let (message, mut detail, button) = self.push_prompt(&intent);
        for subject in &subjects {
            detail.push_str("\n· ");
            detail.push_str(subject);
        }
        if total > subjects.len() {
            let more = total - subjects.len();
            detail.push('\n');
            detail.push_str(&t!("git-push-confirm-more", count = more));
        }
        let buttons = vec![
            AlertButton::new(&button),
            AlertButton::new(t!("git-push-confirm-review")),
            AlertButton::cancel(t!("common-cancel")),
        ];
        let asked = Some((t!("common-dont-ask"), false));
        self.show_alert(
            &message,
            &detail,
            buttons,
            asked,
            move |choice, never| match choice {
                0 => Some(UserEvent::GitPushConfirmed(intent.clone(), never)),
                1 => Some(UserEvent::GitShowLog),
                _ => None,
            },
        );
    }

    /// 提示框中确认了 `intent`：勾选了「不再询问」（`never`）时写入配置，然后执行。
    pub(in crate::app) fn push_confirmed(&mut self, intent: PushIntent, never: bool) {
        if never {
            self.config.git_confirm_push = Some(false);
            self.save_config();
        }
        self.run_push(intent);
    }

    /// 推送对话框按了主按钮：推到 `remote` 的分支 `target`，`tags` 为真时一并推送全部标签；
    /// 勾选了「不再询问」（`never`）时写入配置。
    ///
    /// 目标没有改、也不推送标签时与直接推送相同（[`App::run_push`]）；发布时把目标设为上游。
    pub(in crate::app) fn submit_push(
        &mut self,
        form: super::super::form::PushForm,
        (remote, target): (String, String),
        tags: bool,
        never: bool,
    ) {
        if never {
            self.config.git_confirm_push = Some(false);
            self.save_config();
        }
        if !tags && remote == form.remote && target == form.target {
            self.run_push(form.intent);
            return;
        }
        let track = matches!(form.intent, PushIntent::Publish(_));
        // 同步改了目标或要一并推送标签：仍然先拉取（与同步相同），再按对话框推送，本地落后上游
        // 时推送才不会被拒绝。
        let sync = matches!(form.intent, PushIntent::Sync);
        let what = if sync {
            t!("git-op-sync")
        } else {
            t!("git-op-push")
        };
        self.git_operate_then(what.into(), move |git, root| {
            let then = match sync {
                true => keep_changes(git, root, t!("git-op-pull"), |git| git.pull(root, None))?.1,
                false => Then::Nothing,
            };
            let summary = git.push_to(root, ("HEAD", &remote, &target), tags, track)?;
            Ok((summary, then))
        });
    }

    /// 确认 `intent` 的提示框内容：（标题，说明，确认按钮的文字）。
    pub(in crate::app) fn push_prompt(&self, intent: &PushIntent) -> (String, String, String) {
        let current = self.git.branches.iter().find(|b| b.current && !b.remote);
        let branch = current.map_or("HEAD", |b| b.name.as_str());
        let upstream = current.and_then(|b| b.upstream.as_deref()).unwrap_or("");
        let (ahead, behind) = (self.git.status.as_ref()).map_or((0, 0), |s| (s.ahead, s.behind));
        // 上游写作「远程名/分支名」，远程名本身可以含 `/`，按已知的远程名匹配最长的一个。
        let upstream_remote = (self.git.remotes.iter())
            .filter(|r| upstream.starts_with(&format!("{r}/")))
            .max_by_key(|r| r.len())
            .map(String::as_str);
        // 推送的目标写远程的地址；取不到地址时写远程名。
        let target = |remote: &str| {
            (self.git.remote_list.iter())
                .find(|r| r.name == remote)
                .map_or_else(|| remote.to_owned(), |r| r.url.clone())
        };
        let upstream_target = target(upstream_remote.unwrap_or(upstream));
        let (message, detail, button) = match intent {
            PushIntent::Publish(remote) => (
                t!("git-push-confirm-publish", remote = remote.as_str()),
                t!(
                    "git-push-confirm-publish-detail",
                    branch = branch,
                    target = target(remote)
                ),
                t!("git-push-confirm-publish-button"),
            ),
            PushIntent::Push => (
                t!("git-push-confirm-push", upstream = upstream),
                t!(
                    "git-push-confirm-push-detail",
                    count = ahead,
                    target = upstream_target
                ),
                t!("git-push-confirm-push-button"),
            ),
            PushIntent::Sync => (
                t!("git-push-confirm-sync", upstream = upstream),
                t!(
                    "git-push-confirm-sync-detail",
                    ahead = ahead,
                    behind = behind,
                    target = upstream_target
                ),
                t!("git-push-confirm-sync-button"),
            ),
        };
        (message.to_owned(), detail.to_owned(), button.to_owned())
    }

    /// 执行确认过的 `intent`：发布推到确认时写明的远程。
    pub(in crate::app) fn run_push(&mut self, intent: PushIntent) {
        self.run_push_with(intent, Vec::new());
    }

    /// 按 `intent` 推送当前分支，之后把一并提交了的其他仓库 `others` 推送出去（见
    /// [`push_others`]）。
    fn run_push_with(&mut self, intent: PushIntent, others: Vec<PathBuf>) {
        match intent {
            PushIntent::Publish(remote) => {
                self.git_operate(t!("git-op-push").into(), move |git, root| {
                    let summary = git.publish(root, &remote)?;
                    push_others(git, &others).map(|()| summary)
                });
            }
            PushIntent::Push => self.git_operate(t!("git-op-push").into(), move |git, root| {
                let summary = git.push(root, true)?;
                push_others(git, &others).map(|()| summary)
            }),
            PushIntent::Sync => self.run_git_sync_with(others, false),
        }
    }

    /// 同步需要强制推送：用提示框询问，确认后才替换上游的 `count` 个提交。
    pub(in crate::app) fn confirm_force_push(&mut self, count: usize) {
        let branch = (self.git.branches.iter())
            .find(|b| b.current)
            .map_or("HEAD", |b| b.name.as_str());
        let message = t!("git-force-push-confirm", branch = branch);
        let detail = t!("git-force-push-confirm-detail", count = count);
        let button = t!("git-force-push-confirm-button");
        self.show_confirm(&message, &detail, button, |ok| {
            ok.then_some(UserEvent::GitForcePush)
        });
    }

    /// 提交并推送：可以提交时用提示框询问，写明提交多少文件、推到哪个分支；不能提交时由提交的入口
    /// 说明原因。
    pub(in crate::app) fn confirm_commit_and_push(&mut self) {
        self.git_commit_request(CommitRequest {
            sync: Some(false),
            ..CommitRequest::default()
        });
    }

    /// 提交并同步：可以提交时用提示框询问，写明提交多少文件、在哪个分支上同步；不能提交时由提交的
    /// 入口说明原因。
    pub(in crate::app) fn confirm_commit_and_sync(&mut self) {
        self.git_commit_request(CommitRequest {
            sync: Some(true),
            ..CommitRequest::default()
        });
    }

    /// 「提交并推送」（`sync` 为假）或「提交并同步」的询问。
    fn confirm_commit_scope(
        &mut self,
        root: PathBuf,
        request: CommitRequest,
        scope: Option<CommitScope>,
    ) {
        let Some(sync) = request.sync else {
            return;
        };
        let branch = self
            .git
            .branches
            .iter()
            .find(|b| b.current)
            .map(|b| b.name.clone());
        let count = scope.map(|scope| match scope {
            CommitScope::Staged(count) | CommitScope::All(count) => count,
            CommitScope::Nothing => 0,
        });
        let detail = match (count, branch, sync) {
            (Some(count), Some(branch), false) => t!(
                "git-commit-push-confirm-scope",
                count = count,
                branch = branch.as_str()
            ),
            (Some(count), Some(branch), true) => t!(
                "git-commit-sync-confirm-scope",
                count = count,
                branch = branch.as_str()
            ),
            (_, _, false) => t!("git-commit-push-confirm-detail").to_owned(),
            (_, _, true) => t!("git-commit-sync-confirm-detail").to_owned(),
        };
        // 一并提交的其他仓库也会推送出去：写明是哪几个。
        let others = self.other_commit_names();
        let detail = match others.is_empty() {
            true => detail,
            false => {
                let names = others.join(t!("common-list-separator"));
                let extra = t!(
                    "git-commit-push-others",
                    count = others.len(),
                    names = names
                );
                format!("{detail}\n{extra}")
            }
        };
        let (message, button) = match sync {
            false => (
                t!("git-commit-push-confirm"),
                t!("git-commit-push-confirm-button"),
            ),
            true => (
                t!("git-commit-sync-confirm"),
                t!("git-commit-sync-confirm-button"),
            ),
        };
        let buttons = vec![
            AlertButton::new(button),
            AlertButton::cancel(t!("common-cancel")),
        ];
        self.show_alert(message, &detail, buttons, None, move |choice, _| {
            (choice == 0).then(|| UserEvent::GitCommitConfirmed(root.clone(), request))
        });
    }

    pub(in crate::app) fn confirmed_commit(&mut self, root: &Path, request: CommitRequest) {
        if self.git.root.as_deref() == Some(root) {
            self.git_commit_request(request);
        }
    }

    /// 提交当前范围，空暂存区需要先确认是否暂存全部工作区改动。
    pub(in crate::app) fn git_commit(&mut self) {
        self.git_commit_request(CommitRequest::default());
    }

    pub(super) fn git_commit_resume(&mut self) {
        let sync = std::mem::take(&mut self.git.commit.sync_after);
        let follow_up = std::mem::take(&mut self.git.commit.push_after).then_some(sync);
        self.git_commit_request(CommitRequest {
            sync: follow_up,
            confirmed: true,
        });
    }

    pub(super) fn git_commit_request(&mut self, request: CommitRequest) {
        let Some(root) = self.git.root.clone() else {
            return;
        };
        if self.git.commit.busy {
            return;
        }
        if self.git.commit.staging_active() || self.git.commit.other_staging_active() {
            self.git.commit.commit_queued = Some(request);
            return;
        }
        if self.rollback_busy() {
            return;
        }
        if !self.git.commit.staging() {
            if request.sync.is_some()
                && !request.confirmed
                && self
                    .git
                    .status
                    .as_ref()
                    .is_some_and(|status| self.commit_blocker(status).is_none())
            {
                self.confirm_commit_scope(
                    root,
                    CommitRequest {
                        confirmed: true,
                        ..request
                    },
                    self.commit_scope(),
                );
                return;
            }
            self.set_commit_follow_up(request);
            if !(self.reformat_first(None) || self.check_todo_first()) {
                self.git_commit_picked();
                if !self.git.commit.busy {
                    self.clear_commit_follow_up();
                }
            }
            return;
        }
        let sender = self.git.commit.results.0.clone();
        self.git.commit.busy = true;
        self.run_git_job(move |git, root| {
            let result = git.and_then(|git| git.status(root, &Cancel::default()).map(Box::new));
            let _ = sender.send(Outcome::CommitStatus(result, root.to_path_buf(), request));
        });
    }

    fn set_commit_follow_up(&mut self, request: CommitRequest) {
        self.git.commit.push_after = request.sync.is_some();
        self.git.commit.sync_after = request.sync.unwrap_or_default();
    }

    fn clear_commit_follow_up(&mut self) {
        self.set_commit_follow_up(CommitRequest::default());
    }

    fn commit_with_status(&mut self, root: PathBuf, request: CommitRequest, status: &Status) {
        let message = self.git.commit.message.text().trim().to_owned();
        let rebasing = status.operation == Some(Operation::Rebase);
        if message.is_empty() && !rebasing {
            self.flash(t!("git-commit-message-required"));
            self.focus = Focus::CommitMessage;
            return;
        }
        let amend = self.git.commit.amend;
        let scope = CommitScope::of(status);
        // 修改上次提交、合并或变基暂停时只动当前仓库。其他仓库有暂存的内容时，当前仓库只提交
        // 已暂存的部分，不扩大为全部已跟踪文件。
        let held = amend || status.operation.is_some();
        let others = if held {
            Vec::new()
        } else {
            self.other_staged_roots()
        };
        let conflicted: Vec<PathBuf> = status
            .entries
            .iter()
            .filter(|e| e.conflicted())
            .map(|e| e.path.clone())
            .collect();
        let all = !held && others.is_empty() && matches!(scope, CommitScope::All(_));
        let own = held || all || !conflicted.is_empty() || matches!(scope, CommitScope::Staged(_));
        if !own && !all && others.is_empty() {
            self.flash(t!("git-commit-nothing-checked"));
            return;
        }
        if request.sync.is_some() && !request.confirmed {
            let count = if all {
                None
            } else if others.is_empty() {
                Some(scope)
            } else {
                let current = if let CommitScope::Staged(count) = scope {
                    count
                } else {
                    0
                };
                Some(CommitScope::Staged(current + self.other_staged_count()))
            };
            self.confirm_commit_scope(
                root,
                CommitRequest {
                    confirmed: true,
                    ..request
                },
                count,
            );
            return;
        }
        self.set_commit_follow_up(request);
        if self.reformat_first(Some(status)) || self.check_todo_first() {
            return;
        }
        self.clear_commit_follow_up();
        // 提交全部时按磁盘上的内容提交：这些文件在编辑器里未保存的修改先保存；冲突的文件同样
        // 先保存，下面检查的是磁盘上的内容。
        let mut saved = conflicted.clone();
        if all {
            saved.extend(
                status
                    .entries
                    .iter()
                    .filter(|e| !e.untracked() && !e.conflicted())
                    .map(|e| e.path.clone()),
            );
        }
        if !self.save_dirty_documents(&saved) {
            return;
        }
        // 仍有冲突标记的文件不能提交，否则 `git add` 将其视为已解决，标记和两侧内容会一并进入
        // 提交；这里读取刚保存的磁盘内容，使编辑器刚移除标记、状态尚未刷新时的结果也正确。
        let unresolved = (conflicted.iter())
            .filter(|path| winc_editor::git::merge::file_has_conflicts(path))
            .count();
        if unresolved > 0 {
            self.flash(t!("git-commit-unresolved-conflicts", count = unresolved));
            return;
        }
        // 变基停下来时：解决了的文件标记为已解决，继续变基（git 用原来的提交信息）。
        if rebasing {
            self.git_operate(t!("git-op-continue-rebase").to_owned(), move |git, root| {
                if !conflicted.is_empty() {
                    git.stage(root, &conflicted)?;
                }
                git.continue_operation(root, Operation::Rebase)
            });
            return;
        }
        self.set_commit_follow_up(request);
        let options = winc_editor::git::CommitOptions {
            all,
            amend,
            sign_off: self.commit_signs_off(),
            no_verify: self.git.commit.no_verify,
        };
        let committed: Vec<PathBuf> = others.iter().map(|(root, _)| root.clone()).collect();
        self.git.commit.others_left = self.others_left(&committed);
        self.git.commit.committed_with = committed;
        let sender = self.git.commit.results.0.clone();
        self.git.commit.busy = true;
        self.run_git_job(move |git, root| {
            // 先提交当前仓库，再依次提交其他仓库暂存的内容；其中一个失败就停下，已经提交的保留。
            let result = git.and_then(|git| {
                let mut done = CommittedIn::default();
                if own {
                    if !conflicted.is_empty() {
                        git.stage(root, &conflicted)?;
                    }
                    done.add(root, git.commit_with(root, &message, options)?);
                }
                for (other, sign_off) in &others {
                    let options = winc_editor::git::CommitOptions {
                        all: false,
                        amend: false,
                        sign_off: *sign_off,
                        ..options
                    };
                    let oid = git.commit_with(other, &message, options);
                    done.add(other, oid.map_err(|error| done.failed(other, &error))?);
                }
                Ok(done.first.unwrap_or_default())
            });
            let _ = sender.send(Outcome::Committed(result, message, root.to_path_buf()));
        });
    }

    /// 保存 `paths` 里在编辑器中开着、还没保存的文档，返回是否全部保存成功。
    ///
    /// 有一个保存失败就停下；失败的原因保存时已经说明了。
    pub(in crate::app) fn save_dirty_documents(&mut self, paths: &[PathBuf]) -> bool {
        for path in paths {
            let Some(id) = self.git_document(path).map(|d| d.id) else {
                continue;
            };
            let formatting = self.format.saving_document(id);
            if formatting && !self.wait_for_save_format(id) {
                self.flash(t!("workspace-status-formatting"));
                return false;
            }
            if !self.wait_for_save(id) {
                return false;
            }
            if self.editor.document(id).is_some_and(|d| d.is_dirty())
                && (formatting || !self.write_document(id, None, true))
            {
                return false;
            }
        }
        true
    }

    pub(super) fn git_document(&self, path: &Path) -> Option<&winc_editor::Document> {
        let canonical = winc_editor::canonical_path(path);
        self.editor
            .documents
            .iter()
            .find(|d| d.path.as_deref() == Some(canonical.as_path()))
    }

    /// 确认后中止进行中的合并、变基等操作。
    ///
    /// 中止会丢弃已部分解决的冲突，因此须先确认。
    pub(super) fn confirm_abort(&mut self) {
        let Some(operation) = self.git.status.as_ref().and_then(|s| s.operation) else {
            return;
        };
        let label = operation.label();
        let message = t!("git-abort-confirm", operation = label);
        if self.window.handle.is_some() {
            let detail = t!("git-abort-confirm-detail");
            let button = t!("git-abort-confirm-button", operation = label);
            self.show_confirm(&message, detail, &button, move |ok| {
                ok.then_some(UserEvent::GitAbort)
            });
            return;
        }
        // 没有窗口（测试中）时直接中止。
        self.run_branch_command(crate::app::input::context_menu::MenuCommand::GitAbort);
    }

    /// 确认后跳过变基、拣选等操作停着的这个提交。
    ///
    /// 跳过会丢弃这个提交的更改和为它解决到一半的冲突，因此须先确认。
    pub(super) fn confirm_skip(&mut self) {
        let operation = self.git.status.as_ref().and_then(|s| s.operation);
        if operation.is_none_or(|operation| operation == Operation::Merge) {
            return;
        }
        if self.window.handle.is_some() {
            let message = t!("git-skip-confirm");
            let detail = t!("git-skip-confirm-detail");
            let button = t!("git-skip-confirm-button");
            self.show_confirm(message, detail, button, move |ok| {
                ok.then_some(UserEvent::GitSkip)
            });
            return;
        }
        // 没有窗口（测试中）时直接跳过。
        self.run_branch_command(crate::app::input::context_menu::MenuCommand::GitSkip);
    }

    /// 回滚组 `group` 的文件：暂存区视图中回滚到暂存区，勾选式下回滚到 `HEAD`。
    pub(super) fn ask_rollback(&mut self, group: CommitGroup) {
        let Some(status) = self.git.status.as_ref() else {
            return;
        };
        let staging = self.git.commit.staging();
        let paths: Vec<PathBuf> = status
            .entries
            .iter()
            .filter(|e| group.holds(e, staging) && (staging || self.git.commit.checked(e)))
            .map(|e| e.path.clone())
            .collect();
        if !paths.is_empty() {
            self.confirm_commit_rollback(paths);
        }
    }

    pub(super) fn rollback_busy(&self) -> bool {
        self.git.commit.busy
            || self.git.commit.staging_active()
            || self.git.commit.other_staging_active()
            || self.git.branch.running.is_some()
    }

    /// 读取仓库 `root` 的状态：当前仓库读 `GitState::status`，其他仓库读最近一次读到的状态；
    /// 还没有读到时返回 `None`。
    pub(in crate::app) fn status_in<R>(
        &self,
        root: &Path,
        read: impl FnOnce(&Status) -> R,
    ) -> Option<R> {
        if self.git.root.as_deref() == Some(root) {
            return self.git.status.as_ref().map(read);
        }
        let summaries = (self.git.summaries.lock()).unwrap_or_else(PoisonError::into_inner);
        summaries.get(root).map(read)
    }

    /// 回滚 `paths`：暂存区视图中回滚到暂存区，略过没有未暂存更改的文件；只选了冲突的文件时回滚到
    /// `HEAD`，冲突的文件在暂存区中没有可还原的版本。勾选式下回滚到 `HEAD`。
    pub(in crate::app) fn confirm_commit_rollback(&mut self, paths: Vec<PathBuf>) {
        if !self.git.commit.staging() {
            self.confirm_rollback(paths);
            return;
        }
        let Some(root) = self.git.root.clone() else {
            return;
        };
        let pick = |status: &Status| {
            let paths_where = |keep: fn(&Entry) -> bool| -> Vec<PathBuf> {
                (status.entries.iter())
                    .filter(|e| keep(e) && paths.contains(&e.path))
                    .map(|e| e.path.clone())
                    .collect()
            };
            let unstaged = paths_where(|e| e.unstaged.is_some() && !e.conflicted());
            (unstaged, paths_where(Entry::conflicted))
        };
        let (unstaged, conflicts) = self.status_in(&root, pick).unwrap_or_default();
        if unstaged.is_empty() && !conflicts.is_empty() {
            self.confirm_rollback(conflicts);
            return;
        }
        if unstaged.is_empty() {
            self.flash(t!("git-rollback-nothing-unstaged"));
            return;
        }
        self.confirm_rollback_to(unstaged, RollbackTo::Index);
    }

    /// 确认后把 `paths` 回滚到 `HEAD`。
    fn confirm_rollback(&mut self, paths: Vec<PathBuf>) {
        self.confirm_rollback_to(paths, RollbackTo::Head);
    }

    /// 确认后把 `paths` 回滚到 `to`。
    fn confirm_rollback_to(&mut self, paths: Vec<PathBuf>, to: RollbackTo) {
        if self.rollback_busy() {
            self.flash(t!("git-op-busy"));
            return;
        }
        let message = match paths.as_slice() {
            [one] => {
                let name = winc_editor::display_name(one);
                t!("git-rollback-confirm-one", name = name)
            }
            many => t!("git-rollback-confirm-many", count = many.len()),
        };
        if self.window.handle.is_some() {
            let detail = match to {
                RollbackTo::Head => t!("git-rollback-confirm-detail"),
                RollbackTo::Index => t!("git-rollback-index-detail"),
            };
            let button = t!("git-rollback-confirm-button");
            self.show_confirm(&message, detail, button, move |ok| {
                ok.then(|| UserEvent::GitRollback(paths.clone(), to))
            });
            return;
        }
        // 没有窗口（测试中）时直接回滚。
        self.git_rollback(paths, to);
    }

    /// 把 `paths` 回滚到 `to`，未跟踪的文件移到废纸篓。
    ///
    /// 回滚到 `HEAD` 时，新加入版本管理的文件从暂存区移除并移到废纸篓。已打开的文档由目录监视
    /// 重新读取。
    pub(in crate::app) fn git_rollback(&mut self, paths: Vec<PathBuf>, to: RollbackTo) {
        let Some(root) = self.git.root.clone() else {
            return;
        };
        let sort = |status: &Status| {
            let (mut restore, mut added, mut trash) = (Vec::new(), Vec::new(), Vec::new());
            for entry in status.entries.iter().filter(|e| paths.contains(&e.path)) {
                if entry.untracked() {
                    trash.push(entry.path.clone());
                } else if to == RollbackTo::Index {
                    restore.push(entry.path.clone());
                } else if entry.staged == Some(winc_editor::git::Change::Added) {
                    added.push(entry.path.clone());
                    trash.push(entry.path.clone());
                } else {
                    restore.push(entry.path.clone());
                    restore.extend(entry.from.clone());
                }
            }
            (restore, added, trash)
        };
        let Some((restore, added, trash)) = self.status_in(&root, sort) else {
            return;
        };
        let count = paths.len();
        // 本机的文件在界面线程上移到废纸篓（和文件树的删除同一个入口）；远端主机上的文件在后台
        // 直接删除，删完后再刷新一次状态。git 在后台。
        if let Some(first) = trash.first().cloned() {
            let (to_trash, remote) = (self.trash, winc_backend::is_remote(&first));
            let remove = move || -> Vec<(PathBuf, std::io::Result<()>)> {
                (trash.into_iter())
                    .map(|path| {
                        let result = match winc_backend::is_remote(&path) {
                            true => winc_backend::fs::remove_all(&path),
                            false => to_trash(&path),
                        };
                        (path, result)
                    })
                    .collect()
            };
            self.file_work(&first, remove, move |app, results| {
                for (path, result) in results {
                    if let Err(e) = result {
                        let (name, error) = (winc_editor::display_name(&path), e.to_string());
                        app.notify(t!("git-rollback-file-failed", name = name, error = error));
                    }
                }
                if remote {
                    app.git_refresh();
                    app.git_read_summaries();
                }
            });
        }
        if restore.is_empty() && added.is_empty() {
            self.flash(t!("git-rollback-done", count = count));
            self.git_refresh();
            return;
        }
        let sender = self.git.commit.results.0.clone();
        self.git.commit.busy = true;
        self.run_git_job(move |git, root| {
            let result = git
                .and_then(|git| match to {
                    RollbackTo::Head => git.rollback(root, &restore, &added),
                    RollbackTo::Index => git.discard_unstaged(root, &restore),
                })
                .map(|()| count);
            let _ = sender.send(Outcome::RolledBack(result, root.to_path_buf()));
        });
    }

    /// 收下后台交回来的提交、回滚结果和上一次提交的信息。
    pub(in crate::app) fn poll_commit(&mut self) {
        while let Ok(outcome) = self.git.commit.results.1.try_recv() {
            match outcome {
                Outcome::StashFiles(oid, name, files) => self.stash_files_arrived(oid, name, files),
                Outcome::StashDiff(title, view) => self.stash_diff_arrived(title, view),
                Outcome::LastMessage(message) => {
                    // 等结果的时候用户已经关闭了「修改上一次提交」，就不填。
                    if self.git.commit.amend {
                        self.git.commit.message.set_text(&message);
                        self.git.commit.message.set_caret(message.len(), false);
                    }
                }
                Outcome::CommitStatus(result, root, request) => {
                    if self.git.root.as_deref() == Some(root.as_path()) {
                        self.git.commit.busy = false;
                        if self.git.branch.running.is_some() {
                            self.flash(t!("git-op-busy"));
                        } else if self.git.commit.staging() {
                            match result {
                                Ok(status) => self.commit_with_status(root, request, &status),
                                Err(error) => self.notify(t!("git-commit-failed", error = error)),
                            }
                        }
                    }
                }
                Outcome::Committed(result, message, root) => {
                    // 提交的时候已经换到了别的仓库：只说一声结果，不推送（会推到现在这个仓库）、
                    // 也不动现在这个仓库的提交视图（换的时候已经清过，见 `reset_commit_view`）。
                    if self.git.root.as_deref() != Some(root.as_path()) {
                        let name = winc_editor::display_name(&root);
                        match result {
                            Ok(oid) => self.flash(t!("git-commit-done-in", name = name, oid = oid)),
                            Err(e) => self.notify_with(
                                t!("git-commit-failed-in", name = name, error = e),
                                NoticeAction::GitOutput,
                            ),
                        }
                        continue;
                    }
                    self.git.commit.busy = false;
                    match result {
                        Ok(oid) => {
                            // 一并提交了的其他仓库：清掉它们的勾选，重读状态。没有一并提交的勾选
                            // 留着，并说明一声。
                            let others = self.git.commit.committed_with.clone();
                            let left = std::mem::take(&mut self.git.commit.others_left);
                            if !others.is_empty() {
                                self.clear_committed_checks();
                                self.git_read_summaries();
                            }
                            // 提交期间用户又改了信息，就留着改过的，不清空。
                            self.remember_commit_message(&message);
                            if self.git.commit.message.text().trim() == message {
                                self.git.commit.message.remember();
                                self.git.commit.message.set_text("");
                            }
                            let subject = message.lines().next().unwrap_or_default();
                            // 「提交并推送」「提交并同步」已经确认过，推送、同步不再询问。没有上游
                            // 时同步无从谈起，与推送一样发布到远程。
                            let sync = std::mem::take(&mut self.git.commit.sync_after);
                            if std::mem::take(&mut self.git.commit.push_after)
                                && let Some(intent) = self.push_intent()
                            {
                                match (sync, intent) {
                                    (true, PushIntent::Push) => {
                                        self.run_git_sync_with(others, false)
                                    }
                                    (_, intent) => self.run_push_with(intent, others),
                                }
                            }
                            // 勾上的都提交了；取消勾选的各处改动还在工作区里，下次重新勾选。
                            self.git.commit.skipped.clear();
                            self.git.commit.reset_checks();
                            self.git.commit.amend = false;
                            self.git.commit.no_verify = false;
                            self.git.commit.draft = None;
                            if left > 0 {
                                self.notify(t!("git-commit-others-left", count = left));
                            } else {
                                self.flash(t!("git-commit-done", oid = &oid, subject = subject));
                            }
                            let short: String = oid.chars().take(7).collect();
                            self.git.commit.committed =
                                Some((short, Instant::now() + COMMITTED_SHOWN));
                        }
                        Err(e) => {
                            self.git.commit.push_after = false;
                            self.git.commit.sync_after = false;
                            self.git.commit.committed_with.clear();
                            self.git.commit.others_left = 0;
                            self.notify_with(
                                t!("git-commit-failed", error = e),
                                NoticeAction::GitOutput,
                            );
                            // 失败前可能已经提交了其他仓库：重读它们的状态。
                            if self.commit_shows_others() {
                                self.git_read_summaries();
                            }
                        }
                    }
                    self.git_refresh();
                }
                Outcome::Staged(result, root) => self.staging_finished(result, &root),
                Outcome::IndexText(root, path, version, text) => {
                    self.index_text_arrived(&root, path, version, text);
                }
                Outcome::OtherStaged(result) => self.other_staging_finished(result),
                Outcome::TodoChecked(count, root) => self.todo_checked(count, &root),
                Outcome::Reformatted(count, root) => self.reformatted(count, &root),
                Outcome::Last(last, root) => {
                    let oid = self.git.status.as_ref().and_then(|s| s.oid.as_ref());
                    if self.git.root.as_deref() == Some(root.as_path())
                        && last.as_ref().map(|l| &l.oid) == oid
                    {
                        self.git.commit.last = last;
                    }
                }
                Outcome::Undone(result, last, root) => {
                    let name = winc_editor::display_name(&root);
                    let here = self.git.root.as_deref() == Some(root.as_path());
                    if here {
                        self.git.commit.busy = false;
                    }
                    let tag: String = last.oid.chars().take(7).collect();
                    match result {
                        Ok(()) if here => {
                            if self.git.commit.message.text().trim().is_empty() {
                                self.git.commit.message.set_text(&last.message);
                                let end = last.message.len();
                                self.git.commit.message.set_caret(end, false);
                            }
                            self.flash(t!("git-undo-commit-done", oid = tag));
                        }
                        Ok(()) => self.flash(t!("git-undo-commit-done-in", name = name, oid = tag)),
                        Err(e) => {
                            self.git.commit.last_for = None;
                            self.notify(t!("git-undo-commit-failed", error = e));
                        }
                    }
                    if here {
                        self.git_refresh();
                    }
                }
                Outcome::RolledBack(result, root) => {
                    let here = self.git.root.as_deref() == Some(root.as_path());
                    if here {
                        self.git.commit.busy = false;
                    }
                    if !here {
                        self.git_read_summaries();
                        let name = winc_editor::display_name(&root);
                        match result {
                            Ok(count) => {
                                self.flash(t!("git-rollback-done-in", name = name, count = count))
                            }
                            Err(e) => {
                                self.notify(t!("git-rollback-failed-in", name = name, error = e))
                            }
                        }
                        continue;
                    }
                    match result {
                        Ok(count) => self.flash(t!("git-rollback-done", count = count)),
                        Err(e) => self.notify(t!("git-rollback-failed", error = e)),
                    }
                    // 重新读打开着的文档，顺带刷新仓库状态。
                    self.check_disk();
                }
            }
        }
        self.request_redraw();
    }

    /// 换了仓库：提交视图回到初始的样子（写了一半的信息、「修改上一次提交」、勾选、正在提交都是
    /// 旧仓库的）；列表的显示方式（平铺、收起的分组）保留，旧仓库尚未交回的结果仍然收下。
    pub(in crate::app::git) fn reset_commit_view(&mut self) {
        let old = std::mem::take(&mut self.git.commit);
        self.git.commit.results = old.results;
        self.git.commit.flat = old.flat;
        self.git.commit.sort = old.sort;
        self.git.commit.staging = old.staging;
        self.git.commit.other_checked = old.other_checked;
        self.git.commit.other_skipped = old.other_skipped;
        self.git.commit.other_heads = old.other_heads;
        self.git.commit.other_folds = old.other_folds;
        // 写入其他仓库暂存区的操作按仓库的路径进行，与当前是哪个仓库无关：换仓库时接着做完，
        // 界面上已经按做完的结果显示了。
        self.git.commit.other_stage_queue = old.other_stage_queue;
        self.git.commit.other_stage_running = old.other_stage_running;
        self.git.commit.collapsed = old.collapsed;
        self.git.commit.drafts = old.drafts;
    }

    /// 在后台对打开的仓库做一件提交视图的事（提交、回滚），做完以 [`UserEvent::GitCommit`] 收
    /// 结果（[`App::spawn_git`]）；找不到 git 时 `work` 收到原因。
    pub(super) fn run_git_job(
        &mut self,
        work: impl FnOnce(Result<&Git, String>, &Path) + Send + 'static,
    ) {
        let Some(root) = self.git.root.clone() else {
            return;
        };
        self.spawn_git(UserEvent::GitCommit, move |tool| {
            work(tool.as_ref().map_err(unusable), &root);
        });
    }
}

/// 「提交并推送」「提交并同步」时把一并提交了的其他仓库 `others` 的当前分支依次推到各自的
/// 上游，没有上游时发布。只推送、不拉取。当前仓库这时已经推送了：一个仓库失败不影响其余的，
/// 最后的说明写明当前仓库已推送、哪些仓库失败及原因，由用户到那些仓库同步。
fn push_others(git: &Git, others: &[PathBuf]) -> Result<(), String> {
    let mut failed = Vec::new();
    for other in others {
        let upstream = [
            "rev-parse",
            "--abbrev-ref",
            "--symbolic-full-name",
            "@{upstream}",
        ];
        let tracked = git.operate(other, &upstream).is_ok();
        if let Err(error) = git.push(other, tracked) {
            failed.push(format!("{}: {error}", winc_editor::display_name(other)));
        }
    }
    if !failed.is_empty() {
        let failed = failed.join(t!("common-list-separator"));
        return Err(t!("git-push-others-failed", failed = failed));
    }
    Ok(())
}

/// 一次提交依次写入几个仓库时，已经提交了的：失败时的说明里写明哪些仓库已经提交，用户不会
/// 以为什么都没发生。
#[derive(Default)]
pub(super) struct CommittedIn {
    /// 第一个新提交的提交号。
    pub first: Option<String>,
    /// 已经提交了的仓库的名字。
    names: Vec<String>,
}

impl CommittedIn {
    /// 记下仓库 `root` 已经提交，新提交号是 `oid`。
    pub fn add(&mut self, root: &Path, oid: String) {
        self.first.get_or_insert(oid);
        self.names
            .push(winc_editor::display_name(root).into_owned());
    }

    /// 仓库 `root` 提交失败（原因 `error`）时的说明：写明是哪个仓库，前面已经提交了的一并写出。
    pub fn failed(&self, root: &Path, error: &str) -> String {
        let name = winc_editor::display_name(root);
        if self.names.is_empty() {
            return format!("{name}: {error}");
        }
        let done = self.names.join(t!("common-list-separator"));
        t!(
            "git-commit-partial",
            done = done,
            name = name,
            error = error
        )
    }
}

#[cfg(test)]
mod tests;
