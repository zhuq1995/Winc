# c2 · LSP mount points on upstream/main (fcd78edf, v0.2.441) and their fork mapping

Conventions used throughout:

| Tag | Meaning |
| --- | --- |
| `U:` | `upstream/main` = fcd78edf (v0.2.441), read with `git show upstream/main:<path>` |
| `P:` | `c4ac2ba0^` = 630484be ("fix: choose one language server root per workspace"), the last per-`App` commit before the shared `Hub`; this is the shape the fork ports |
| `F:` | fork working tree, branch `dev` @ 93f2a3f0 |
| paths | relative to `crates/winc-app/src/` unless a crate prefix is given |

Size facts: `git log --oneline HEAD..v0.2.145 | wc -l` = 799, `HEAD..upstream/main` = 1271, `v0.2.145..upstream/main` = 472; `git diff --name-only v0.2.145 upstream/main -- crates/winc-app/src | wc -l` = 528.

## 0. Conclusions

1. Upstream LSP has five layers: (a) new crate `winc-lsp` (transport, client, protocol, server catalogue); (b) `winc-app` `App.lsp: lsp::Manager` + `app/lsp.rs` + 17 feature files under `app/lsp/`; (c) since c4ac2ba0 a process-wide `Hub` in `winc::Shared::lsp: Rc<RefCell<Hub>>` that owns every server process and files events per window; (d) ~30 hook lines spread over lifecycle, input, editor, workspace, status, view and settings; (e) config keys (`lsp.enabled`, `lsp.autoStart`, `lsp.commands.<lang>`, `lspApproved`, `lspIgnored`), 67 i18n keys and a `SettingsPage::LanguageServices` page. The fork has none of it: no `lsp` module (`F: app.rs:7-27`), no `App.lsp`, no `Shared.lsp`/`Shared.lsp_asked` (`F: winc.rs:183-207`), no `lsp.ftl`, no `winc-lsp` dependency (`F: Cargo.toml`, `F: crates/winc-app/Cargo.toml:11-27`, `F: crates/winc-editor/Cargo.toml:12-17`).
2. The per-`App` shape at `P:` is self-contained and is the right port target: `Manager { servers: HashMap<ServerKey, Server>, … }` where each `Server` holds its own `client: Option<winc_lsp::Client>`; `UserEvent::Lsp(wake)` is handled by the owning `App` (`P: app/lifecycle/events.rs:510`); window close calls `stop_all_lsp()` (`P: app/lifecycle/closing.rs:408`); `Winc::drop_closed` keeps windows with `lsp_running()` (`P: winc.rs:619`) and `advance_quit` returns `!lsp_running()` after `stop_all_lsp()` (`P: winc.rs:690-692`). The fork's `Winc::user_event` fallback `recipient(envelope.to)` (`F: winc.rs:1029-1032`) already routes `UserEvent::Lsp` to the owning `App`, so the `P:` shape needs no `winc.rs` event arm.
3. Collisions with fork features are confined to three fork-only code paths: project close (`F06`: `F: winc.rs:826-833 close_project`, `846-879 settle_projects`; `F: app/lifecycle/closing.rs:355-384 finish_close`, `138-147 request_close_project`), quit negotiation (`F07`: `F: winc.rs:525-580 advance_quit`, `587-597 ask_to_quit`, `599-610 cancel_quit`, `468-489 settle`), and window hand-off (`F01/F21`: `F: winc.rs:803-824 activate`, `F: app/lifecycle/window.rs:151 take_window`, `178-191 put_window`). Every other mount point is a clean add or a co-located hunk.
4. Substrate gap: several upstream LSP hooks live in files that exist at v0.2.145 but not in the fork (`keymap/presets.rs`, `keymap/action/{english,list}.rs`, `layout/settings/{pages,controls}.rs`, `app/settings/{switches,values}.rs`, `app/status/motion.rs` `ModuleFx`, `app/lifecycle/notice/`, `app/input/context_menu/{checks,labels}.rs`, `app/hover.rs`, `app/input/keyboard/`, `app/editor/links.rs`, `app/workspace/tab_windows.rs`, `app/preview/markdown/suggest.rs`). Those hooks need either the v0.2.145 substrate first (11-30 backlog) or a fork-local line in the fork's equivalent file; section 3 names the fork file for each.

## 1. Mount points on upstream/main

### 1.1 `App` struct, `UserEvent`, `AppLink`

| Mount | `U:` ref | Content |
| --- | --- | --- |
| module declaration | `app.rs:16` | `pub(crate) mod lsp;` |
| user events | `app.rs:150-154` | `pub enum UserEvent { /// 语言服务器有事件等待本窗口处理。 Lsp(u64), /// 后台完成服务器查找、项目估算或进程采样。 LspTask(Box<lsp::Background>), … }` |
| field | `app.rs:764-773` | `pub struct App { pub hits: hits::Hits, pub editor: Editor, /// 本窗口的语言服务器和文档同步状态。 pub(crate) lsp: lsp::Manager, (771) pub(crate) terminal: terminal::TerminalPanel, … }` |
| tooltip dismissal | `app.rs:1131` | `self.overlays.tooltip.lsp_dismissed && matches!(hover, Hover::LspDiagnostic(_));` |
| tip drag end | `app.rs:1147` | `self.end_lsp_tip_drag();` |
| link to shell | `app.rs:922-923`, `app/lifecycle.rs:99-111` | `pub(crate) link: lifecycle::AppLink` = `{ pub(in crate::app) proxy: Option<crate::winc::WindowProxy>, #[cfg(target_os = "macos")] traffic_lights: Option<crate::macos::TrafficLights>, pub(crate) key: Option<crate::winc::WindowKey>, pub(crate) shared: std::rc::Rc<crate::winc::Shared> }` |

`U: app/lsp.rs` (856 lines) — the `Hub`-based `Manager`:

| Lines | Item |
| --- | --- |
| 5-21 | `mod actions; pub(crate) mod card; mod commands; mod completion; mod edits; mod features; pub(crate) mod hover; mod hub; mod navigation; mod prompt; mod rename; mod semantic; mod settings; mod signature; mod symbols; pub(crate) mod tip; mod workspace;` |
| 23-37 | imports incl. `use std::rc::Rc;`, `pub(crate) use completion::{CompletionRow, symbol_kind};`, `pub(crate) use hub::Hub;`, `use hub::{Delivery, Owner, Server};`, `pub(crate) use rename::RenameMarks;` |
| 41-59 | `pub struct ServerKey { root: PathBuf, program: PathBuf, args: Vec<OsString> }` + `name()` |
| 63-80 | `pub struct Probe { id, path, language: &'static str, folder: Option<PathBuf>, configured: Option<String>, start: bool, server: Result<ServerKey, String>, own: Option<ServerKey> }` |
| 83-92 | `struct Sent { uri: String, version: i32, revision: u64, counts: (usize, usize) }` |
| 96-101 | `#[derive(Default)] struct Session { documents: HashMap<DocumentId, Sent>, requests: HashMap<features::Lane, features::Pending> }` — the per-window slice of one server |
| 105-146 | `#[derive(Default)] pub(crate) struct Manager { sessions: HashMap<ServerKey, Session>, probes: HashMap<DocumentId, Probe>, pending: HashMap<DocumentId, (PathBuf, &'static str)>, elsewhere: HashSet<DocumentId>, active: Option<DocumentId>, problems: Vec<commands::Problem>, problems_hidden: usize, checks: settings::ServerChecks, hover: hover::HoverState, tip: RefCell<hover::TipLayout>, tips: tip::TipView, signature: signature::SignatureState, completion: completion::CompletionState, actions: actions::Actions, card: card::CardState, rename: Option<rename::Renaming>, semantic: semantic::Semantic, symbols: symbols::Symbols, requested: Option<ServerKey>, previews: Option<navigation::PlacePreviews> }` |
| 148-159 | `impl Manager { fn key(&self, id) -> Option<&ServerKey>; fn own_key(&self, id) -> Option<&ServerKey> }` |
| 163 | `lsp_enabled()` = `self.config.lsp_enabled.unwrap_or(false)` |
| 168-240 | `probe_lsp(&mut self, id, start)` — spawns `UserEvent::LspTask(Box::new(Background::Probe(work)))` through `self.link.proxy` or runs synchronously |
| 243-281 | `lsp_probed(probe)` → `self.link_lsp_probes()`, offer/start, `lsp_start_found`, `sync_lsp_documents()` |
| 288-307 | `fn link_lsp_probes(&mut self)` — `hub.containing(key, &probe.path)` / `hub.join(&running, owner)`, sets `probe.own` |
| 311-319 | `fn unlink_lsp_probes(&mut self, key)` |
| 322-332 | `enable_lsp(key)` (notice action) |
| 335-337 | `pub(super) fn lsp_hub(&self) -> Rc<RefCell<Hub>> { Rc::clone(&self.link.shared.lsp) }` |
| 340-342 | `pub(super) fn lsp_owner(&self) -> Owner { self.link.key }` |
| 345-362 | `fn start_lsp(&mut self, key)` — `hub::Launch { shell, proxy }` → `hub.start(&key, owner, launch)`; on Err `t!("lsp-start-failed", error)` |
| 367-375 | `pub(super) fn stop_lsp(&mut self, key, restart)` → `hub.stop(key, owner, restart)` |
| 390-392 | `pub(crate) fn lsp_running(&self) -> bool { self.link.shared.lsp.borrow().running() }` — process-wide |
| 395-405 | `pub(crate) fn leave_lsp(&mut self)` — window close: `hub.leave(owner)`, drop `sessions`, `doc.detach_lsp()`, `forget_lsp_features(id)`, `close_lsp_problems()` |
| 408-415 | `pub(crate) fn stop_all_lsp(&mut self)` — `hub.stop_all(owner); receive_lsp(); redraw` |
| 418-422 | `lsp_opened(id)` — `if self.link.proxy.is_some() || self.lsp_running() { probe_lsp(id, false) }` |
| 425-440 | `lsp_documents_changed()` |
| 443-496 | `track_lsp()` — hover/signature/features per cursor via `hub.get(key)`, `hub.cancel`, `hub.close` |
| 499-587 | `sync_lsp_documents()` — `hub.servers()` (live + caps), `hub.join`, `hub.open(&key, (owner, doc.id), uri, language, text)`, `elsewhere.insert` when another window owns the URI |
| 590-618 | `lsp_saved(id)` — `did_save` |
| 621-627 | `pub(in crate::app) fn poll_lsp(&mut self, wake: Option<u64>) { let hub = self.lsp_hub(); if hub.borrow().running() { hub.borrow_mut().drain(wake); } self.receive_lsp(); }` |
| 630-733 | `pub(crate) fn receive_lsp(&mut self)` — consumes `hub.take(owner)` mail: `Delivery::Changed/Detached/Diagnostics/Response/ApplyEdit/SemanticRefresh/Failed` |
| 739-760 | `fn take_diagnostics(session: &mut Session, editor, diagnostics) -> (Option<DocumentId>, bool)` |
| 765, 800, 803, 815, 833 | `track_progress`, `const LOG_LINES: usize = 100`, `counts`, `send_changes`, `home_spellings` |
| 844 | `pub enum Background { Probe, Checked(settings::Checked), Workspace(workspace::WorkspaceResult), Semantic(semantic::SemanticResult) }` |

`U: app/lsp/hub.rs` — process-wide `Hub` held by `winc::Shared::lsp`:

| Lines | Item |
| --- | --- |
| 1-5 | module doc: Hub lives in `crate::winc::Shared`, UI thread only; `drain` takes all process events and files them per window by URI owner / requester / server users; each window's `Manager` keeps document links, pending requests and UI state |
| 22 | `pub(crate) type Owner = Option<crate::winc::WindowKey>;` |
| 26 | `pub(super) struct Launch { shell: winc_editor::shell::Shell, proxy: Option<crate::winc::WindowProxy> }` |
| 34 | `pub(super) struct Server { client: Option<Client>, wake: u64, caps: Option<Rc<Capabilities>>, diagnostics: HashMap<String, Diagnostics>, progress: Vec<(ProgressToken, String, Option<u32>)>, stopping: bool, restart: Option<Owner>, error: Option<String>, log: Vec<String>, users: Vec<Owner>, owners: HashMap<String, (Owner, DocumentId)>, askers: HashMap<RequestId, Owner>, … }` |
| 69 | `pub(super) enum Delivery { Changed, Detached, Diagnostics, Response, ApplyEdit, SemanticRefresh, Failed }` |
| 108 | `pub(crate) struct Hub` |
| 141, 146, 151, 156, 161 | `running()`, `get`, `get_mut`, `find(wake)`, `servers()` |
| 166 | `focus(owner)` — called from `Winc::activate` |
| 172, 187 | `containing(key, path)`, `join(key, owner)` |
| 200 | `start(&key, owner, launch)` |
| 260, 286, 299 | `stop(key, by, restart) -> bool`, `revoke(key, by)`, `stop_all(by)` |
| 314 | `leave(owner)` |
| 367, 372, 382 | `known(key)`, `reply_edit`, `forget_exited()` |
| 387, 392, 412, 435 | `owner(key, uri)`, `open(…)`, `close(key, uri, owner)`, `uses(key, owner)` |
| 442, 476 | `request(…)`, `cancel(key, id)` |
| 486, 491, 496, 509 | `has_mail(owner)`, `take(owner) -> Vec<Delivery>`, `post`, `broadcast` |
| 524, 535, 639 | `drain(wake)`, `drain_one(key)`, `exited(key)` |
| 673 | `fn spawn(key, wake, launch) -> Result<Client, String>` (calls `Client::start`) |

`Shared::lsp` and `Shared::lsp_asked` in `U: winc.rs`: 205-206 `pub(crate) lsp_asked: RefCell<std::collections::HashSet<String>>` ("本次运行中已经给出启用提示的项目和服务器"), 207-208 `pub(crate) lsp: Rc<RefCell<crate::app::lsp::Hub>>` ("各窗口共用的语言服务器进程：每个根目录和命令只启动一个进程"). `lsp_asked` is read in `U: app/lsp/prompt.rs:49, 100, 219`.

### 1.2 `winc.rs` (application layer) on upstream/main

| Lines | Hook |
| --- | --- |
| 570-577 | `fn activate(&mut self, key)` begins with `self.shared.lsp.borrow_mut().focus(Some(key));` (571) |
| 591-627 | `fn settle(&mut self)` begins with `self.deliver_lsp();` (592) |
| 633-646 | `fn deliver_lsp(&mut self)` — loops over slots, `if self.shared.lsp.borrow().has_mail(Some(slot.key)) { slot.app.receive_lsp(); delivered = true }` until nothing delivered |
| 683-693 | `fn drop_closed` — doc 686-687 "语言服务器的关闭握手由各窗口共用的 [`Shared::lsp`] 完成"; retains `!slot.app.window.hidden` |
| 700-776 | `fn advance_quit` — when all windows agreed and none edited: 762-765 `if let Some(slot) = self.windows.first_mut() { slot.app.stop_all_lsp(); } return !self.shared.lsp.borrow().running();` |
| 1235-1257 | `fn user_event`: 1256-1257 `// 语言服务器由各窗口共用：取出事件后在收尾时交给各窗口。 UserEvent::Lsp(wake) => self.shared.lsp.borrow_mut().drain(Some(wake)),` |
| 1283-1288 | fallback `self.recipient(envelope.to)` → `app.user_event(event_loop, event)` |
| 1290 | `self.after_event(event_loop)` (→ `settle` → `deliver_lsp`) |

### 1.3 Lifecycle hooks on upstream/main

| File | `U:` line | Hook | `P:` equivalent |
| --- | --- | --- | --- |
| `app/lifecycle/startup.rs` | 68 | `lsp: Default::default(),` (right after `editor,`) | 66 |
| `app/lifecycle/events.rs` | 393-398 | `WindowEvent::ModifiersChanged` → `if !state.difference(self.pointer.modifiers).is_empty() { self.dismiss_lsp_tooltip(); }` (396) | 377 |
| `app/lifecycle/events.rs` | 535-540 | `UserEvent::Definitions => { self.poll_definitions(); self.poll_lsp_places(); }` (537), `UserEvent::Lsp(wake) => self.poll_lsp(Some(wake))` (539), `UserEvent::LspTask(task) => self.lsp_task(*task)` (540) | 510-511 (`Lsp`, `LspTask`; no `poll_lsp_places`) |
| `app/lifecycle/events.rs` | 747-750 | `tick()` → `self.check_lsp_rename();` after `track_navigation()` | none (no rename at `P:`) |
| `app/lifecycle/events.rs` | 946 | `earliest(&mut wake, self.lsp_feature_tick(now));` after `definition_tick` (945) | 908 `self.lsp_feature_tick(now)` |
| `app/lifecycle/closing.rs` | 93-104, 108-113, 117-122 | `restart()`, `ask_quit()`, `request_close_window()` each start with `self.cancel_lsp_rename();` (94, 109, 118) | none |
| `app/lifecycle/closing.rs` | 433-448 | `close_window_now()` (macOS): `… self.close_settings(); self.leave_lsp(); self.hide_window();` (446) | 407-412 `self.stop_all_lsp();` first line |
| `app/lifecycle/closing.rs` | 513 | `remove_tabs`: after `forget_closed_panes()` → `self.lsp_documents_changed();` | none |
| `app/lifecycle/closing.rs` | 531 | `discard_tab`: after `self.editor.close(index)` → `self.lsp_documents_changed();` | none |
| `app/lifecycle/notice.rs` | 23 | `NoticeAction::EnableLsp(crate::app::lsp::ServerKey)` | 23 |
| `app/lifecycle/notice.rs` | 79 | `NoticeAction::EnableLsp(_) => t!("lsp-enable")` (button label) | 79 |
| `app/lifecycle/notice.rs` | 154-158 | `status_text`: `if let Some(committed) = self.lsp_rename_state() { return Some(Cow::Borrowed(match committed { true => t!("lsp-renaming"), false => t!("lsp-rename-hint") })); }` | none |
| `app/lifecycle/notice.rs` | 320 | `NoticeAction::EnableLsp(key) => self.enable_lsp(key)` | 290 |
| `app/lifecycle/window.rs` | 34-35 | `cursor_left()`: `self.dismiss_lsp_hover(); self.overlays.tooltip.lsp_dismissed = false;` | none |
| `app/lifecycle/window.rs` | 825-826, 834 | `prepare_frame()`: `self.check_lsp_rename(); self.track_lsp();` before `vim_sync()`, `self.track_lsp_settings();` after `track_about_logo` | 783 `self.track_lsp();`, 791 `self.track_lsp_settings()` |

`P: app/lifecycle/events.rs:930` and `U: …/events.rs:968` `prepare_exit` contain no LSP calls; `exiting` does not wait for servers. The wait happens only in `advance_quit`.

### 1.4 Input hooks on upstream/main

| File | `U:` lines | Hook |
| --- | --- | --- |
| `app/hover.rs` | 62, 171, 290 | `Hover::LspDiagnostic(usize)`; `| StatusItem::Lsp`; `| Hover::LspDiagnostic(_)` |
| `app/hits.rs` | 53-61, 202-206, 266-270 | `pub(crate) lsp_diagnostics: Vec<DiagnosticHit>, lsp_actions: Option<Rect>, lsp_card: Option<Rect>, lsp_diagnostic_card: Option<DiagnosticCardHit>, lsp_tips: Vec<crate::app::lsp::tip::TipHit>`; constructed in `sync`, cleared in `clear` |
| `app/input/mouse.rs` | 42 | `on_mouse_up`: `if button == MouseButton::Left && self.lsp_tip_mouse_up() { self.update_cursor_icon(); return; }` |
| `app/input/mouse.rs` | 153-160 | wheel: `let over_tip = !self.covered_by_overlay(x, y) && self.lsp_tip_scrolls_at(x, y);` (153), `if over_tip && (!pixels || self.scroll.wheel.on_tip) && self.lsp_tip_wheel(delta) { return; }` (157), `self.dismiss_lsp_tooltip();` (160) |
| `app/input/mouse/click.rs` | 19-22 | `on_mouse_down`: `if self.lsp_renaming() { self.lsp_rename_mouse_down(button, (x, y)); if self.lsp_renaming() && matches!(self.target_at(x, y), Target::LspFix | Target::LspTip(_)) … }` |
| `app/input/mouse/click.rs` | 30-45 | `Target::LspFix if Left => { clear_lsp_tip_selection(); if let Some(card) = self.hits.lsp_diagnostic_card { self.open_lsp_quick_fix(card.doc, card.at); } }`, `Target::LspFix => return`, `Target::LspTip(index) => self.lsp_tip_mouse_down(index, button)`, `_ => self.clear_lsp_tip_selection()`, `self.dismiss_lsp_tooltip(); self.dismiss_lsp_hover();` |
| `app/input/mouse/click.rs` | 56-59, 280-281 | `…lsp_actions` → `show_lsp_actions()`; `Target::LspFix | Target::LspTip(_)` |
| `app/input/mouse/drag.rs` | 25, 29, 38 | `self.overlays.tooltip.lsp_dismissed = false;`; `self.hits.lsp_diagnostic_card.and_then(|card| card.fix)`; `if self.lsp_tip_drag(x, y) {` |
| `app/input/mouse/target.rs` | 5, 252-253, 324-325, 348, 352, 436-437, 464-474, 1159, 1406-1408 | `use crate::app::lsp::tip::TipCard;`; `hover_at`: `if let hover @ Hover::LspDiagnostic(_) = self.pointer.hover && self.lsp_tip_holds(TipCard::Diagnostic)`; `.lsp_diagnostics` hit loop → `Hover::LspDiagnostic(index)`; `.lsp_tip_at(x, y).map_or(Target::Blocked, Target::LspTip)`; `lsp_diagnostic_card…fix` → `Target::LspFix`; `Target` enum variants `LspFix, LspTip(usize)`; `lsp_tip_cursor(x, y)` |
| `app/input/actions.rs` | 28-29 | `if self.lsp_renaming() && !renames_inline(action) { self.commit_lsp_rename(); }` |
| `app/input/actions.rs` | 88, 539-553 | vim key guard `!self.lsp_renaming()`; `LspHover => show_lsp_hover()`, `LspComplete => show_lsp_completion()`, `LspCodeActions => show_lsp_actions()`, `LspRename => show_lsp_rename()`, `LspNextProblem | LspPreviousProblem => step_lsp_problem(…)`, `LspStart | LspStop | LspRestart` → `MenuCommand::Lsp*` → `self.run_lsp_command(command, id)` |
| `app/input/actions.rs` | 768-781, 874 | availability: `Action::LspRename if self.log_focused() => return false`, `LspCodeActions if !self.lsp_code_actions_available() => return false`; `Some(crate::keymap::Module::Lsp) => self.lsp_enabled()` |
| `app/input/keyboard.rs` | 76-79, 104, 128, 135, 168, 178, 233, 252, 264 | `if self.lsp_tip_key(event) {…} self.dismiss_lsp_tooltip();`; `self.check_lsp_rename();`; `self.dismiss_lsp_hover();`; `if self.lsp_rename_key(&event.logical_key)`; `self.escape_lsp_completion() || self.dismiss_lsp_signature()`; `!self.lsp_renaming()`; `fn lsp_tip_key`; `pub(in crate::app) fn lsp_card_stroke(&mut self, key: &Key, stroke: Option<Stroke>) -> bool`; `if copy && self.copy_lsp_tip()` |
| `app/input/keyboard/ime.rs` | 15-16 | `dismiss_lsp_tooltip(); dismiss_lsp_hover();` |
| `app/input/context_menu.rs` | 194-220 | `MenuCommand::{LspStart, LspStop, LspRestart, LspLog, LspProblems, LspRevoke, LspSilence, LspProblem(usize), LspProblemFile(usize), LspProblemsHidden, LspCodeActions, LspApplyAction(usize), LspActionGroup(usize), LspRename}` |
| `app/input/context_menu.rs` | 387-390 | `MenuCommand::LspServerChoice(usize)` (index into `winc_lsp::SERVERS`), `LspDefault` |
| `app/input/context_menu.rs` | 742-755 | labels `cmd-lsp-start/stop/restart`, `lsp-log`, `lsp-problems`, `lsp-revoke`, `lsp-silence`, `cmd-lsp-code-actions`, `cmd-lsp-rename` |
| `app/input/context_menu.rs` | 1029-1030 | `LspServerChoice(i) => winc_lsp::SERVERS.get(i).map_or("", |s| s.name)`, `LspDefault => t!("settings-reset")` |
| `app/input/context_menu.rs` | 1116-1117 | `LspCodeActions => Action::LspCodeActions`, `LspRename => Action::LspRename` |
| `app/input/context_menu.rs` | 1276-1278, 1318-1322 | `MenuTarget::{LspServer(&'static str), AddLspLanguage, Lsp(DocumentId), LspProblems, LspActions}` |
| `app/input/context_menu/checks.rs` | 26-27 | `MenuTarget::LspServer(id) => return Some(self.lsp_menu_checked(id, command))` |
| `app/input/context_menu/labels.rs` | 14-18, 136 | `LspProblem/LspProblemFile/LspProblemsHidden/LspApplyAction/LspActionGroup` labels; `LspServerChoice(i) => self.lsp_server_label(i)` |
| `app/input/context_menu/present.rs` | 460-461, 577-581, 935-937, 1101 | `LspServer(id) => lsp_server_menu(id)`, `AddLspLanguage => lsp_language_menu()`; editor menu extends `lsp_menu(*id, false)` + `lsp_editor_commands(*id)`; `Lsp(id) => lsp_menu(id, true)`, `LspProblems => lsp_problem_menu()`, `LspActions => lsp_action_menu()` |
| `app/input/context_menu/run.rs` | 473-478, 565-575, 754, 783-784 | `LspServer => settings_choose_lsp`, `AddLspLanguage => settings_add_lsp_language`; `Lsp(id) => run_lsp_command(command, id)`, `LspActions => accept_lsp_action(index)`, `LspProblems => show_lsp_problem(i)`; `if self.run_lsp_command(command, id)` in the editor command path; `LspCodeActions => show_lsp_actions()`, `LspRename => show_lsp_rename()` |
| `keymap/action.rs` | 315-331, 491, 774-782, 1097-1105, 1421-1429 | `Action::{LspStart, LspStop, LspRestart, LspNextProblem, LspPreviousProblem, LspHover, LspComplete, LspCodeActions, LspRename}`; `Module::Lsp` (491); titles; grouped arms |
| `keymap/action/english.rs` | 241-249 | English action names |
| `keymap/action/list.rs` | 334-342 | action list entries |
| `keymap/presets.rs` | 413-414, 484-487, 809-812, 832-833 | default bindings: IDEA preset `LspHover f1 | ctrl+q`, `LspComplete ctrl+space`, `LspNextProblem f2`, `LspPreviousProblem shift+f2`, `LspRename shift+f6`, `LspCodeActions alt+enter`; VS Code preset `f8 / shift+f8 / cmd+k cmd+i | ctrl+k ctrl+i / ctrl+space`, `LspRename f2`, `LspCodeActions cmd+. | ctrl+.` |
| `app/scroll/wheel.rs` | 178-181, 192 | `if self.lsp_tip_wheel(delta) {…} self.dismiss_lsp_tooltip();`; `self.dismiss_lsp_hover();` |
| `app/status/status_bar.rs` | 30, 97-99, 114, 263 | `StatusItem::Lsp`; `if item == StatusItem::Lsp && self.reoffer_lsp(id)`; `(StatusItem::Lsp, Some(id)) => MenuTarget::Lsp(id)`; `self.sync_lsp_documents();` |
| `app/status/motion.rs` | 54, 136, 150, 169 | `ModuleFx::Lsp`, `let lsp = self.lsp_enabled();`, `fx.lsp.shown != lsp`, `fx.lsp.track(lsp, clock)` |

### 1.5 Editor, workspace and view hooks on upstream/main

| File | `U:` lines | Hook |
| --- | --- | --- |
| `app/editor/definition.rs` | 36, 240, 839 | `pub protocol_range: Option<(winc_lsp::PositionEncoding, winc_lsp::Range)>`; `if !self.lsp_navigate(false) {` (go to definition falls back to the built-in search); `if !self.lsp_navigate(true) {` (references) |
| `app/editor/links.rs` | 68 | `.filter(|doc| doc.shows_text() && doc.lsp_attached())` |
| `app/editor/editing.rs` | 577-578, 757 | copy/cut during rename (`copy_lsp_rename`), `lsp_rename_command(&command)` |
| `app/editor/format.rs` | 263 | `if self.lsp_format(selection) {` |
| `app/editor/hint.rs` | 26, 56, 65 | `card: Option<crate::app::lsp::card::DiagnosticCard>`, `hint_diagnostic(card)` |
| `app/editor/sticky.rs` | 131 | `match self.lsp_sticky(doc, &rows, partial, max)` |
| `app/editor/scrollbar.rs` | 71-75, 105-107, 136-138 | `ScrollArea::{LspTip, LspHint, LspDoc}` |
| `app/editor/symbols.rs` | 79, 114, 176-180 | `ask_lsp_symbols()`, `lsp_symbols(doc)`, `replace_lsp_symbols()` |
| `app/vim.rs` | 292, 378 | `&& !self.lsp_renaming()` |
| `app/animation/presence.rs` | 96, 120, 136, 150, 169 | `pub lsp: Presence` + `lsp_enabled()` tracking |
| `app/preview/markdown/suggest.rs` | 36, 81-86, 273, 332 | `LanguageServer(CompletionRow)` suggestion source; `doc.lsp_attached()`; `dismiss_lsp_completion()`; `accept_lsp_completion(row.index)` |
| `app/workspace/loading.rs` | 164 | `self.lsp_opened(id);` after a document is loaded |
| `app/workspace/files.rs` | 353, 944, 1054 | `self.lsp_documents_changed();` (tab close), `self.flash(t!("lsp-renaming"));`, `self.lsp_saved(id);` (after save) |
| `app/workspace/tab_windows.rs` | 72 | `self.lsp_documents_changed();` |
| `app/workspace/background_save.rs` | 127 | `self.lsp_saved(id);` |
| `app/workspace/watch.rs` | 597 | `self.sync_lsp_documents();` (file watcher) |
| `app/workspace/global.rs` | 852 | `self.sync_lsp_documents();` |
| `app/workspace/outline.rs` | 469 | `self.lsp_symbols(doc)` |
| `app/workspace/session.rs` | 762 | `Module::Lsp => Setting::LspModule` (settings → module mapping) |
| `app/settings.rs` | 243, 467, 486, 872-873, 999 | `self.reset_lsp_settings();`; `Modules { …, lsp: self.motion.module_fx.lsp.share(self.lsp_enabled()) }`; `Modules { …, lsp: self.lsp_enabled() }`; `Setting::LspCommand(id) => self.config.lsp_commands.get(id).cloned()` (row value); `self.settings_commit_lsp(id, value)` |
| `app/settings/switches.rs` | 11, 77, 111-114, 204, 287-288 | `Setting::LspAutoStart => self.config.lsp_auto_start == Some(true)`, `LspModule => self.lsp_enabled()`, `LspAutoStart => { self.config.lsp_auto_start = Some(on); … self.auto_start_lsp(); }`, `LspModule => self.config.lsp_enabled = Some(on)`, `if setting == Setting::LspModule { self.lsp_module_changed(); }` |
| `app/settings/adopt.rs` | 67, 154-155 | `let lsp_module = old.lsp_enabled != new.lsp_enabled;` → `self.lsp_module_changed()` |
| `app/settings/formatters.rs` | 95-97, 150, 545-549 | keeps `Setting::LspCommand(_)` rows; `spawn_blocking_then(UserEvent::ToolsPlanned, …)`; `Setting::AddLspLanguage => (MenuTarget::AddLspLanguage, …)`; `LspCommand(id) => MenuTarget::LspServer(id)` |
| `app/settings/values.rs` | 165 | `lsp: true,` inside `refresh_changed_settings` (`Modules { git: true, terminal: true, remote: true, lsp: true }`) |
| `layout/settings.rs` | 32, 233-237, 340, 363-370, 484, 525, 531-532, 642-647, 696, 805-808, 925-993, 1104, 1240-1305 | `pub lsp: Vec<&'static str>`; `Setting::{LspAutoStart, LspCommand(&'static str), AddLspLanguage}`; `Setting::LspModule`; `matches()` matches server names via `winc_lsp::servers_for(id)`; keys `"lsp.autoStart"`, `"lsp.enabled"`, `AddLspLanguage | LspCommand(_) => None`; labels `settings-lsp-auto-start`, `settings-lsp-module`; descriptions; page groups; page animation `lsp: f32` |
| `layout/settings/pages.rs` | 22, 41-50, 73, 87, 391-399, 420-430, 531-532, 566 | `SettingsPage::LanguageServices` (after `Format`, before `Git`); `pub struct Modules { git, terminal, remote, lsp: bool }`; `ALL: [SettingsPage; 14]`; `LanguageServices => modules.lsp`; `settings-page-language-services`; Modules page rows; `LanguageServices => { let servers = listed.lsp.iter().map(|&id| S::LspCommand(id)); vec![plain(vec![S::LspAutoStart]), group(t!("settings-section-lsp-servers"), servers.chain([S::AddLspLanguage]).collect())] }` |
| `layout/settings/controls.rs` | 85 | `FormatCommand | FixCommand | LspCommand` share one control kind |
| `view/settings.rs` | 175, 399, 409, 857 | `SettingsPage::LanguageServices => app.motion.module_fx.lsp.opacity(app.lsp_enabled())`; `LspCommand` drawn with format rows; placeholder `settings-lsp-command-placeholder` |
| `view/lsp.rs` | whole file | LSP view (hover card, diagnostics card, rename) — added by 4e603c95 |
| `app/snapshot/lsp.rs` | whole file | LSP snapshot tests — added by 3656f37d |

### 1.6 Settings, config and state keys

| Layer | `U:` ref | Content |
| --- | --- | --- |
| config struct | `crates/winc-config/src/config.rs:404, 407, 409` | `pub lsp_enabled: Option<bool>,` `pub lsp_auto_start: Option<bool>,` `pub lsp_commands: BTreeMap<String, String>,` |
| config fields | `crates/winc-config/src/config/fields.rs:128, 1251-1259` | `("lsp", LSP),` in the section table; `const LSP: &[Field] = &[bool_field!("enabled", lsp_enabled), bool_field!("autoStart", lsp_auto_start), … read_commands(value, name, &mut config.lsp_commands, problems) … write: |config| commands_json(&config.lsp_commands)]` |
| config tests | `crates/winc-config/src/config/tests.rs:599-601` | fixture `lsp_enabled: Some(false), lsp_auto_start: Some(true), lsp_commands: BTreeMap::from([("python", "pylsp")])` |
| state struct | `crates/winc-config/src/state.rs:57, 59, 623-632, 799-814` | `pub lsp_approved: Vec<String>,` `pub lsp_ignored: Vec<PathBuf>,`; JSON keys `lspApproved`, `lspIgnored` |
| settings page | `crates/winc-app/src/layout/settings/pages.rs:22, 73, 420-430` | `SettingsPage::LanguageServices`, gated by `modules.lsp`, rows `LspAutoStart` + group `settings-section-lsp-servers` (`LspCommand(lang)`…, `AddLspLanguage`) |
| modules page | `crates/winc-app/src/layout/settings/pages.rs:391-399` | `LspModule` beside `GitModule`, `TerminalModule`, `RemoteModule` |
| server checks | `crates/winc-app/src/app/lsp/settings.rs:63-392` | `reset_lsp_settings`, `track_lsp_settings`, `refresh_lsp_rows`, `check_lsp_servers`, `lsp_checked`, `lsp_default_server`, `lsp_server_of`, `lsp_row`, `lsp_server_menu`, `lsp_language_menu`, `lsp_menu_checked`, `lsp_server_label`, `settings_choose_lsp`, `settings_commit_lsp`, `settings_add_lsp_language`, `settings_remove_lsp_language`; uses `winc_editor::shell::{LspCheck, VersionCheck}` and `winc_lsp::{SERVERS, Server}` |
| shell checks | `crates/winc-editor/src/tools/shell/lsp.rs:25, 37, 61, 99, 119` | `pub struct LspCheck`, `pub enum VersionCheck`, `pub fn validate_lsp_command(configured) -> Result<(), String>`, `Shell::lsp_command(…)`, `Shell::check_lsp(&self, language, configured: Option<&str>) -> LspCheck` (re-exported at `tools/shell.rs:13-16`) |

### 1.7 i18n keys (`crates/winc-i18n/locales/en-US/` on upstream/main)

| File | Count | Keys |
| --- | --- | --- |
| `lsp.ftl` | 51 | `lsp-idle`, `lsp-idle-name`, `lsp-status-searching`, `lsp-status-missing`, `lsp-unavailable-short`, `lsp-starting`, `lsp-stopping`, `lsp-progress`, `lsp-progress-percent`, `lsp-failed`, `lsp-elsewhere-short`, `lsp-searching`, `lsp-missing`, `lsp-local-only`, `lsp-large-file`, `lsp-unavailable`, `lsp-ready`, `lsp-progress-title`, `lsp-progress-title-percent`, `lsp-failed-reason`, `lsp-elsewhere`, `lsp-menu`, `lsp-log`, `lsp-log-name`, `lsp-problems`, `lsp-no-problems`, `lsp-problem-line`, `lsp-problems-hidden`, `lsp-revoke`, `lsp-silence`, `lsp-offer`, `lsp-offer-trust`, `lsp-enable`, `lsp-exited`, `lsp-command-empty`, `lsp-command-relative`, `lsp-command-invalid`, `lsp-command-not-found`, `lsp-start-failed`, `lsp-cannot-run`, `lsp-command-missing`, `lsp-server-detail`, `lsp-format-failed`, `lsp-no-actions`, `lsp-quick-fix`, `lsp-actions-refactor`, `lsp-actions-other`, `lsp-rename-hint`, `lsp-renaming`, `lsp-rename-unavailable`, `lsp-edit-failed` |
| `settings.ftl` | 7 | `settings-section-lsp-servers` (27), `settings-lsp-module` (228), `settings-lsp-auto-start` (229), `settings-lsp-no-server` (230), `settings-lsp-module-desc` (423), `settings-lsp-auto-start-desc` (424), `settings-lsp-command-placeholder` (464) |
| `commands.ftl` | 9 | `cmd-lsp-start`, `cmd-lsp-stop`, `cmd-lsp-restart`, `cmd-lsp-next-problem`, `cmd-lsp-previous-problem`, `cmd-lsp-hover`, `cmd-lsp-complete`, `cmd-lsp-code-actions`, `cmd-lsp-rename` (242-250) |
| other `.ftl` | 0 | `menu`, `editor`, `format`, `workspace`, `config`, `common`, `preview`, `terminal` contain no `lsp-*` keys |

`zh-CN/` carries the same key set (including `lsp.ftl`). `crates/winc-i18n/src/catalog.rs:30-31` lists `"lsp"` after `"menu"` in `FILES`. The fork has 11 locale files per language without `lsp.ftl`; `F: crates/winc-i18n/src/catalog.rs` `FILES` ends with `"menu"`.

### 1.8 Dependencies

| File | `U:` ref | Content | Fork |
| --- | --- | --- | --- |
| `Cargo.toml` (workspace) | 3, 20, 64, 67-69 | `members = ["crates/*", "xtask"]`; `winc-lsp = { path = "crates/winc-lsp" }`; `libc = "0.2"`; `notify`; `globset = { version = "0.4", default-features = false }` (comment: LSP file-watch globs) | no `winc-lsp`, no `globset` (`F: Cargo.toml:32` ropey, `52` libc, `55` notify) |
| `crates/winc-lsp/Cargo.toml` | whole file | `globset.workspace`, `notify.workspace`, `ropey.workspace`; `[target.'cfg(unix)'.dependencies] libc.workspace` (按进程组终止服务器及其派生的进程); `[target.'cfg(windows)'.dependencies] windows-sys = { workspace = true, features = ["Win32_Foundation", "Win32_Security", "Win32_System_JobObjects", "Win32_System_Threading"] }` | crate absent |
| `crates/winc-app/Cargo.toml` | 20, 86 | `winc-lsp.workspace = true` (between `winc-editor` 19 and `winc-preview` 21); `windows-sys = { workspace = true, features = […] }` | deps at `F: …/Cargo.toml:11-27` without `winc-lsp`; `windows-sys` declared locally at `F: …/Cargo.toml:70` |
| `crates/winc-editor/Cargo.toml` | 14-17 | `winc-lsp.workspace = true`, `winc-search.workspace`, `winc-config.workspace` | `F: …/Cargo.toml:12-17` (backend, core, syntax, config, preview, i18n), `24` notify, `30` libc |
| `crates/winc-lsp/src/` | — | `client.rs`, `client/{files.rs, reader.rs, tests.rs, writer/}`, `json.rs`, `json/`, `lib.rs`, `position.rs`, `protocol.rs`, `protocol/`, `server.rs`, `server/`, `transport.rs`, `transport/tests.rs` | crate absent |

`winc-lsp` public surface used by `winc-app`: `lib.rs:10-13` `pub use client::{Client, DocumentChanges, Event, Request, RequestError, RequestId, Response}; pub use position::{Change, Position, PositionEncoding, Range}; pub use protocol::*; pub use server::{…}`; `client.rs:166-170` `pub fn start(root: PathBuf, command: impl FnOnce() -> io::Result<Command> + Send + 'static, wake: impl Fn() + Send + Sync + 'static) -> io::Result<Self>`; `client.rs:212` `drain(&self) -> Vec<Event>`; `235-259` `did_open/did_change/did_save/did_close`; `326` `shutdown()`; `339-344` `impl Drop for Client { fn drop(&mut self) { self.shutdown(); } }`; `server.rs:36` `pub const SERVERS: &[Server]` = rust-analyzer, basedpyright-langserver, pyright-langserver, pylsp, clangd, gopls, typescript-language-server, texlab, lua-language-server; `94` `servers_for(language)`, `102` `server_with_command(language, configured)`, `107` `language_id(language, file)`, `124` `root_markers(language)`, `176` `pub fn root_for(…)`.

Editor side: `crates/winc-editor/src/document.rs:49` `pub(crate) mod lsp;`, `551` `pub(crate) lsp: Option<Box<lsp::Attached>>,`, `682` `lsp: None,`; `document/lsp.rs:16` `pub(crate) struct Attached`, `35` `pub struct ProblemLines` (re-exported `lib.rs:34`), `86` `Attached::edit(…)`, `137` `supports_lsp`, `158` `attach_lsp(encoding, sync) -> Option<Rope>`, `174` `detach_lsp`, `179` `lsp_attached`, `184` `drain_lsp_changes -> Option<DocumentChanges>`, `217` `set_lsp_diagnostics(revision, items) -> bool`, `236` `lsp_problem_lines`; `editing/folding.rs:716-723` `pub lsp: &'a mut Option<Box<crate::document::lsp::Attached>>` + `if let Some(lsp) = self.lsp { lsp.edit(self.text.rope(), start, removed, inserted); }`; `document/disk.rs:951` and `document/disk/append.rs:194` `self.reset_lsp_text();`; `lib.rs:560` `document.detach_lsp();`.

### 1.9 Commit attribution (`v0.2.145..upstream/main`, `git log --no-merges --reverse -G"[lL]sp|LSP"`)

| Path group | Commits (oldest first) |
| --- | --- |
| `winc-lsp/` crate (Cargo.toml, client.rs, client/reader.rs, client/tests.rs, client/writer.rs, json.rs, json/tests.rs, lib.rs, position.rs, position/tests.rs, protocol.rs, server.rs, server/tests.rs, transport.rs, transport/tests.rs) | added by 2500985e |
| `app/lsp/commands.rs`, `app/lsp/prompt.rs`, `en-US/lsp.ftl` | bfdf06f1 |
| `app/lsp/navigation.rs` | 664781db |
| `app/lsp/hover.rs`, `app/lsp/signature.rs` | 87d62f2f |
| `app/lsp/completion.rs` | 59b0c8ed |
| `app/lsp/{actions.rs, edits.rs, edits/tests.rs, features.rs, workspace.rs}` | f0758090 |
| `app/lsp/rename.rs`, `view/lsp.rs` | 4e603c95 |
| `app/lsp/semantic.rs` | 866b6e0c |
| `app/lsp/symbols.rs` | f01098d9 |
| `app/lsp/settings.rs` | cce8a252 |
| `app/snapshot/lsp.rs` | 3656f37d |
| `app/lsp/{card.rs, card/tests.rs, tip.rs, tip/tests.rs, completion/doc.rs, rename/edit.rs, actions/tests.rs}`, `winc-lsp/src/client/writer/interactive/tests.rs` | a2e301e9 |
| `app/lsp/tests.rs` | a44dcadf |
| `winc-lsp/src/client/files.rs`, `client/tests.rs` | 9c533a36 |
| `winc-lsp/src/client/writer/interactive.rs`, `protocol/interactive.rs` | c12e1df0 |
| `app/lifecycle/window_icon.rs` | 8d2afb17 |
| `app/input/keyboard/ime.rs` | 060b79c2 |
| `app/lsp/hub.rs` | c4ac2ba0 |
| `app/lsp.rs` + `app/lsp/*` (all touching commits) | bfdf06f1, 45aaf4fd, 664781db, b8c23afe, cce8a252, f0758090, 384aa212, 87d62f2f, 59b0c8ed, 4e603c95, 866b6e0c, f01098d9, a7e6655b, 5a00e204, c4e690c6, e00a29f1, cf3d9fc8, 0beb1370, b36e482f, 2bc55b70, 21584c91, 4957a68d, ad119102, a44dcadf, d3993c7e, 1107136e, 5d1dc8ee, 1774cc9c, 630484be, c4ac2ba0, 465b1be5, a2e301e9, 801a5d36, 1866e218, 36dcf82e, db8350c0, da2439ef |
| `winc.rs` | bfdf06f1, 45aaf4fd, c4ac2ba0 |
| `app.rs` | bfdf06f1, 664781db, a2e301e9, db4a5299 |
| `app/lifecycle/{startup,events,closing,notice,window}.rs` + `lifecycle.rs` | bfdf06f1, 45aaf4fd, 664781db, f0758090, 87d62f2f, 5d1dc8ee, c4ac2ba0, a2e301e9, ef7c443e |
| `app/input/**`, `app/hover.rs`, `app/hits.rs`, `app/scroll/wheel.rs`, `app/status/**` | bfdf06f1, 45aaf4fd, 664781db, b8c23afe, 060b79c2, f0758090, 87d62f2f, 59b0c8ed, 4e603c95, a7e6655b, c4e690c6, d3993c7e, 1107136e, 5d1dc8ee, 1774cc9c, 465b1be5, a2e301e9, db4a5299 |
| `keymap/**` | bfdf06f1, 664781db, f0758090, 87d62f2f, 59b0c8ed, 4e603c95, c4e690c6, 1107136e, 82a42483 |
| `layout/**`, `view/settings.rs` | cce8a252, 5a00e204, c4e690c6, 1107136e, 5d1dc8ee |
| `winc-config/**` | 269f6720, 77d28e1f, 5a00e204, c4e690c6, 1107136e |
| `winc-editor/**` | 5e854f5e, dff918a8, 1107136e, 5d1dc8ee, a2e301e9, 5e1e9afa, d966bb1c |
| `view/**`, `app/snapshot/**` | bfdf06f1, 45aaf4fd, 664781db, cce8a252, 3656f37d, f0758090, 384aa212, 87d62f2f, 59b0c8ed, 4e603c95, 866b6e0c, f01098d9, a7e6655b, 5a00e204, c4e690c6, e00a29f1, cf3d9fc8, 0beb1370, 2bc55b70, d3993c7e, 1107136e, 5d1dc8ee, 1774cc9c, 630484be, c4ac2ba0, 465b1be5, a2e301e9, e29eed79, 801a5d36, b3deee58, 49cbd0d5, c443fe93, da2439ef |
| `crates/winc-i18n/**`, `Cargo.toml`, `crates/*/Cargo.toml` | 2500985e, 5e854f5e, bfdf06f1, 45aaf4fd, 664781db, b8c23afe, cce8a252, f0758090, 87d62f2f, 59b0c8ed, 4e603c95, 5a00e204, c4e690c6, cf3d9fc8, 1107136e, 5d1dc8ee, 1774cc9c, c4ac2ba0, 465b1be5, a2e301e9, 9c533a36 |

Per-string origin (`git log -S`): `lsp_asked` → 45aaf4fd; `lsp-renaming` → a2e301e9; `Shared::lsp: Rc<RefCell<Hub>>` and `fn deliver_lsp` → c4ac2ba0. Files carrying LSP hooks but predating v0.2.145 (`keymap/presets.rs`, `keymap/action/{english,list}.rs`, `layout/settings/{pages,controls}.rs`, `app/settings/{values,switches,adopt}.rs`, `app/status/motion.rs`, `app/lifecycle/notice/`, `app/input/keyboard/`, `app/input/context_menu/{checks,labels}.rs`, `app/hover.rs`, `app/editor/links.rs`, `app/workspace/tab_windows.rs`, `app/preview/markdown/suggest.rs`) exist at `v0.2.145` and are absent from the fork.

## 2. The per-`App` shape before c4ac2ba0 (`P:` = 630484be)

c4ac2ba0 ("share language servers across windows") introduces `Shared::lsp: Rc<RefCell<Hub>>` and `Winc::deliver_lsp` (`git log -S`). Before it every `App` owns its server processes.

### 2.1 Types (`P: app/lsp.rs`, 871 lines)

| Lines | Item | Difference from `U:` |
| --- | --- | --- |
| 1 | `//! 窗口内的语言服务器会话，处理文档关联与后台协议事件。` | `U:` says "本窗口" slice of a shared hub |
| 3-16 | mods: `actions, commands, completion, edits, edits/, features, hover, navigation, prompt, rename, semantic, settings, signature, symbols, tests, workspace` | no `card`, `tip`, `hub`, `completion/`, `rename/` (added later by a2e301e9, 4e603c95, 59b0c8ed) |
| 18-26 | `use winc_lsp::{Capabilities, Client, Diagnostics, Event, ProgressToken, ProgressValue};` | `U:` imports `hub::{Delivery, Owner, Server}` instead |
| 29-48 | `pub struct ServerKey { root: PathBuf, program: PathBuf, args: Vec<OsString> }` + `name()` | same |
| 51-67 | `pub struct Probe { id, path, language: &'static str, folder: Option<PathBuf>, configured: Option<String>, start: bool, server: Result<ServerKey, String> }` | no `own: Option<ServerKey>` |
| 69-79 | `struct Sent { uri, version: i32, revision, counts: (usize, usize) }` | becomes `Session` in `U:` |
| 81-105 | `struct Server { client: Option<Client>, wake: u64, caps: Option<Capabilities>, documents: HashMap<DocumentId, Sent>, diagnostics: HashMap<String, Diagnostics>, progress: Vec<(ProgressToken, String, Option<u32>)>, stopping: bool, restart: bool, error: Option<String>, log: Vec<String>, requests: HashMap<features::Lane, features::Pending> }` — private to `lsp.rs`, one per running process, owned by this `App` | `U:` moves this into `hub::Server` with `caps: Option<Rc<Capabilities>>`, `restart: Option<Owner>`, `users`, `owners`, `askers` |
| 107-146 | `#[derive(Default)] pub(crate) struct Manager { servers: HashMap<ServerKey, Server>, probes: HashMap<DocumentId, Probe>, pending: HashMap<DocumentId, (PathBuf, &'static str)>, running: usize, last_wake: u64, active: Option<DocumentId>, problems: Vec<commands::Problem>, problems_hidden: usize, checks: settings::ServerChecks, hover: hover::HoverState, tip: RefCell<hover::TipLayout>, signature: signature::SignatureState, completion: completion::CompletionState, actions: actions::Actions, rename: Option<rename::RenameInput>, semantic: semantic::Semantic, symbols: symbols::Symbols, requested: Option<ServerKey> }` | `U:` replaces `servers`, `running`, `last_wake` by `sessions`, `elsewhere`; adds `tips`, `card`, `previews`; `rename: Option<rename::Renaming>` |
| 148-153 | `impl Manager { fn key(&self, id) -> Option<&ServerKey> }` | `U:` adds `own_key` |
| 155-159 | `lsp_enabled()` = `self.config.lsp_enabled.unwrap_or(false)` | same |
| 161-233 | `probe_lsp(&mut self, id, start)` — guards, spawns `UserEvent::LspTask(Box::new(Background::Probe(work)))` via `self.link.proxy` or runs synchronously; uses `self.format.formatter.shell().lsp_command(language, &root, configured)` and `winc_lsp::root_for(&path, language, folder, &homes)` | same |
| 235-275 | `lsp_probed(probe)` — insert, `if auto_starts_lsp(&key) { start_lsp } else { offer_lsp }`, `lsp_start_found(id)`, `sync_lsp_documents()` | `U:` adds `link_lsp_probes()` |
| 277-288 | `enable_lsp(key)` | same |
| 290-352 | `fn start_lsp(&mut self, key: ServerKey)` — returns if disabled or `servers` already has a client; `last_wake += 1`; `Client::start(key.root.clone(), move || { shell.command(&program).args(args); Ok(command) }, move || { proxy.send_event(UserEvent::Lsp(wake)) })`; on Ok `self.lsp.running += 1`; on Err notify `t!("lsp-start-failed", error)`; inserts `Server { … }`; `lsp_documents_changed()` | `U:` delegates to `hub.start` |
| 354-385 | `pub(super) fn stop_lsp(&mut self, key, restart)` — drain documents (`did_close`, `detach_lsp`), `stopping = true`, `restart = restart`, clear diagnostics, cancel requests, `client.shutdown()`, `forget_lsp_features`, `close_lsp_problems()` | `U:` → `hub.stop` |
| 393-396 | `pub(crate) fn lsp_running(&self) -> bool { self.lsp.running != 0 }` — per `App` | `U:` asks the hub (process-wide) |
| 398-413 | `pub(crate) fn stop_all_lsp(&mut self)` — stop each live server (`client.is_some() && (!stopping || restart)`) | `U:` → `hub.stop_all(owner)` |
| 415-420 | `lsp_opened(id)` — `if self.link.proxy.is_some() || self.lsp.running != 0 { probe_lsp(id, false) }` | same semantics |
| 422-438, 440-487, 489-563, 565-595 | `lsp_documents_changed()`, `track_lsp()` (on `self.lsp.servers.get_mut(key)`, returns when `caps.is_none() || stopping`), `sync_lsp_documents()` (direct `client.did_open(uri, language, 1, text)` / `did_close` / `diagnostics.remove`), `lsp_saved(id)` | `U:` routes through the hub and skips documents owned by another window |
| 597-727 | `pub(in crate::app) fn poll_lsp(&mut self, wake: Option<u64>)` — returns if `running == 0`; iterates `self.lsp.servers`, skips servers whose `wake` differs; `for event in client.drain()` matches `Event::Ready(caps)` → `server.caps = Some(caps)`, `Event::Diagnostics` → `take_diagnostics(…)`, `Event::Progress`, `Event::Log` (`LOG_LINES` cap), `Event::Stopped { error }` → `stopped` (error `or_else(!stopping → t!("lsp-exited"))`), `Event::Response { id, uri, revision, result }` → `responses.push((server.wake, pending, result))`, `Event::ApplyEdit { id, edit }` → `edits.push((server.wake, id, edit))`; on stop: `self.lsp.running -= 1`, `server.exited(&mut self.editor, &mut detached)`, `if server.restart { restart.push(key) } else if !enabled { gone.push(key) }`; then `forget_lsp_features`, `close_lsp_problems` if exited, remove gone servers, `start_lsp` for restart, `apply_lsp_workspace(wake, edit, workspace::AfterEdit::Reply(id))`, `sync_lsp_documents()`, `lsp_response(wake, pending, result)`, redraw | `U:` splits into `poll_lsp` (hub drain) + `receive_lsp` (`Delivery` match) |
| 730-760 | `fn take_diagnostics(documents, cache, editor, diagnostics) -> Option<DocumentId>` (caches by URI unconditionally) | `U:` takes a `&mut Session` and returns `(Option<DocumentId>, bool)` |
| 762-793 | `track_progress` | same |
| 795-810 | `impl Server { fn exited(&mut self, editor, detached) }` — clears client/caps/diagnostics/progress/requests, drains documents with `detach_lsp` | `U:` `hub.exited(key)` |
| 815-855 | `const LOG_LINES: usize = 100`, `counts`, `send_changes`, `home_spellings` | same |
| 857-868 | `pub enum Background { Probe(Probe), Checked(settings::Checked), Workspace(workspace::WorkspaceResult), Semantic(semantic::SemanticResult) }` | same |
| 870-871 | `#[cfg(all(test, unix))] mod tests;` | same |

`P: app/lsp/prompt.rs` touches `self.link.shared.lsp_asked` (47-48, 98), `self.link.proxy` (226, 303) and `self.lsp.running` (417); it does not touch `Shared::lsp`. `P: app/lsp/settings.rs`, `commands.rs`, `features.rs`, `hover.rs`, `navigation.rs`, `semantic.rs`, `symbols.rs`, `workspace.rs` reference only `self.lsp.*` fields that still exist in the `P:` `Manager`.

### 2.2 Lifecycle at `P:`

| Mount | `P:` ref | Content |
| --- | --- | --- |
| `App` field | `P: app.rs:1068` | `pub(crate) lsp: lsp::Manager,` |
| `UserEvent` | `P: app.rs:148, 150` | `Lsp(u64),` `LspTask(Box<lsp::Background>),` |
| init | `P: app/lifecycle/startup.rs:66` | `lsp: Default::default(),` |
| events | `P: app/lifecycle/events.rs:377, 510-511, 908` | `self.dismiss_lsp_tooltip();` (ModifiersChanged), `UserEvent::Lsp(wake) => self.poll_lsp(Some(wake)),`, `UserEvent::LspTask(task) => self.lsp_task(*task),`, `earliest(&mut wake, self.lsp_feature_tick(now));` |
| tab close | `P: app/lifecycle/closing.rs:468, 485` | `self.lsp_documents_changed();` (remove tabs / discard tab) |
| window close (macOS) | `P: app/lifecycle/closing.rs:407-412` | `fn close_window_now(&mut self) { self.stop_all_lsp(); self.vim_persist(); …` |
| notice | `P: app/lifecycle/notice.rs:23, 79, 290` | `EnableLsp(ServerKey)`, label `t!("lsp-enable")`, `NoticeAction::EnableLsp(key) => self.enable_lsp(key)`; no rename status text |
| frame | `P: app/lifecycle/window.rs:34-35, 783, 791` | `dismiss_lsp_hover(); overlays.tooltip.lsp_dismissed = false;` in `cursor_left`; `self.track_lsp();`, `self.track_lsp_settings();` in `prepare_frame` |
| `Shared` | `P: winc.rs:168` | `pub(crate) lsp_asked: RefCell<HashSet<String>>,` — no `lsp` field |
| event routing | `P: winc.rs` `user_event` | `UserEvent::Lsp` reaches the owning `App::user_event` through the generic `recipient(envelope.to)` path; no `drain`/`deliver_lsp` |
| quit | `P: winc.rs:690-692` | `advance_quit`: `slot.app.stop_all_lsp();` on the first remaining window, `return self.windows.iter().all(|slot| !slot.app.lsp_running());` — the event loop exits only after every server has stopped |
| hidden windows | `P: winc.rs:619` | `drop_closed`: `.retain(|slot| !slot.app.window.hidden || slot.app.lsp_running());` — a hidden (macOS closed) window stays in the list while its servers shut down |

## 3. Fork mapping

### 3.1 Fork files touched by LSP and the fork features they implement

| Fork file | Fork features in the file (per `fork-features.md`) | LSP-relevant content today |
| --- | --- | --- |
| `crates/winc-app/src/winc.rs` (1097 lines) | F01 (`Slot`, `Project`, `Shared::projects`, `Winc::activate`), F03 (`Request::MoveProject`, `move_project`), F04 (`project_label`, `refresh_shared`), F05 (`open_targets`, `project_for`), F06 (`Request::CloseProject`, `close_project`, `settle_projects`), F07 (`Quitting::active`, `advance_quit`, `ask_to_quit`), F08 (`remember_windows`, `restore_windows`, `is_blank`, `blank_window`), F21 (`Shell::window_input`) | `Shared` 183-207 has `roots`, `projects`, `requests`, `cut_files`, `ask_on_quit`, `update`, `update_state`, `wallpaper`; no `lsp_asked`, no `lsp`. `settle` 468-489 (no `deliver_lsp`, no `drop_closed`); `advance_quit` 525-580 returns `true` after re-activating the quitting project (566-571), no server wait; `user_event` 997-1036 has no `Lsp` arm, fallback 1029-1032 `recipient(envelope.to)` → `app.user_event` |
| `crates/winc-app/src/app.rs` (1183 lines) | F01/F02/F03 project fields `projects_hits/projects_close/projects_keys/projects_scroll/projects_reveal` 842-850; F06 `project_closed` 924; F07 `deferred_close` 922 | mods 7-27 without `lsp`; `UserEvent` 129; `App` 789 with `editor` 794 directly before `terminal` 796 (the `U: app.rs:771` slot); `link` 938; `notice` 932 (fork: single `Notice`, upstream: `Notices`) |
| `crates/winc-app/src/app/lifecycle.rs` | — (shared by F01/F21 through `AppLink`) | `AppLink` 77-88 = `{ proxy, #[cfg(macos)] traffic_lights, key: Option<WindowKey>, shared: Rc<Shared> }` — same shape as `U: app/lifecycle.rs:99-111` |
| `crates/winc-app/src/app/lifecycle/startup.rs` | F08 (`restore_at_launch` wiring) | `App::new` 9; struct literal 50 `editor,` 51 `terminal: …default()` — the `U: …:68` insertion point |
| `crates/winc-app/src/app/lifecycle/events.rs` (827 lines) | F07/F08 (`prepare_exit` saves every project's session) | 12 `exiting` → `prepare_exit()`; 295 `user_event`; 369-378 `ModifiersChanged` (no difference check); 448-599 `handle_event` (`Definitions` 453, `FilesChanged` 455); 605-613 `tick()` (`track_navigation` 607); 768-782 `earliest` chain (`format_progress_tick` 774, `log_tick` 776) |
| `crates/winc-app/src/app/lifecycle/closing.rs` (544 lines) | F06 (`CloseRequest::CloseProject` 24, `request_close_project` 138-147, `finish_close` arm 355-384), F07 (`deferred_close`, `defer_close` 149, `resume_deferred_close` 165, `closing_pending` 115) | `request_quit` 79; `finish_close` 355-384; `close_window_now` 397-409 (macOS, no `stop_all_lsp`); `remove_all_tabs` 411-414; `remove_tabs` 418-433; `discard_tab` 435-449 (`editor.close` 443); `remove_tab` 451-484 (`editor.close` 461) — tab-close hooks (`lsp_documents_changed`) belong at 443/461 |
| `crates/winc-app/src/app/lifecycle/notice.rs` | F07 (notice ownership: `Notice` per `App`) | `NoticeAction` has no `EnableLsp`; `status_text` has no rename text |
| `crates/winc-app/src/app/lifecycle/window.rs` | F01 (`has_window`, `take_window` 151, `put_window` 178-191, `take_window_state` 82, `put_window_state` 119), F16, F21 (`take_window` moves `touch.window_input`, `put_window` re-installs it) | `cursor_left` 31-37 (`set_hover(Hover::None)` only); `redraw` 748-769 = upstream `prepare_frame` (`vim_sync; settle_animations; …; relayout`) — the `U: …:825-826, 834` insertion point |
| `crates/winc-app/src/app/input/mouse.rs` | F03 (`Drag::Project` release at 53-60) | `on_mouse_up` 41 (45-47 diagram, 48-51 tree/tab release, 53-60 project drop); `wheel` 146-152 |
| `crates/winc-app/src/app/input/mouse/click.rs` | F02/F03 (project list press/drag 30-31) | `on_mouse_down` 8; guards 10-28 |
| `crates/winc-app/src/app/input/mouse/drag.rs` | F03 (drag threshold 4.0) | — |
| `crates/winc-app/src/app/input/mouse/target.rs` | F21 (`sync_window_input` 12), F02 (`project_list_at`, `project_at`) | `hover_at` 180, `target_at` 279, `pub(super) enum Target` 890 (no `LspFix`/`LspTip`) |
| `crates/winc-app/src/app/input/mouse/regions.rs` | F02 (`project_list_at`, `project_at`) | — |
| `crates/winc-app/src/app/hits.rs` | — | `pub struct Hits` 9, fields 13-93, `clear` 100 — no `lsp_*` fields |
| `crates/winc-app/src/app.rs` (`Hover` enum 446), `app/status/status_bar.rs` (`StatusItem` 18) | — | fork has no `app/hover.rs`; `Hover::LspDiagnostic` and `StatusItem::Lsp` go here |
| `crates/winc-app/src/app/input/actions.rs` | — | `GoToDefinition/FindReferences` arms 99-100; module availability 514-519 (`Module::Git/Terminal/Remote` → `_ => true`) |
| `crates/winc-app/src/app/input/keyboard.rs` (no `keyboard/` dir) | — | `ime` handling inline; no `ime.rs` |
| `crates/winc-app/src/app/input/context_menu.rs` | F06 (`MenuCommand::CloseProject`), F14 (`MenuTarget::Location` 799) | `MenuCommand` 79 (`GoToDefinition, FindReferences` 149-150); labels 639-640; `MenuTarget` 743 (`Project` 755, `AddLanguage(Task)` 757, `Tool(Task, &'static str)` 785, status-bar targets 786-793) |
| `crates/winc-app/src/app/input/context_menu/{present.rs, run.rs}` | F06 (`MenuTarget::Project` present 395, run 147), F14 (`Location` run) | `present.rs`: `Editor(id)` 182/442, `AddLanguage` 367, `Tool` 389/1177/1325; `run.rs`: `run_menu_command` 9, `Editor(id)` 105, `AddLanguage` 170, `Tool` 276. No `checks.rs`/`labels.rs` |
| `crates/winc-app/src/keymap/action.rs` | F06 (`Action::CloseProject`) | `Action` 11 (`GoToDefinition, FindReferences` 16-17); `Module { Git, Terminal, Remote }` 267-274 (no `Lsp`); `title()` 278; `module()` 956-1006 |
| `crates/winc-app/src/keymap/table.rs` | — | default bindings `t.one(GoToDefinition, Editor, key(none, F(12)))` 154, `FindReferences shift+F12` 155 — the fork's preset format (upstream uses `keymap/presets.rs`) |
| `crates/winc-app/src/layout/settings.rs` | F10 (staging switch) | `Modules { git, terminal }` 39-42; `ALL: [SettingsPage; 8]` 46 (Appearance, Editor, Format, Git, Terminal, Modules, Keys, About); `listed()` 58-63; Modules page 179-183 (`GitModule, TerminalModule, RemoteModule`); Format page 184-212; `ToolLanguages { format, fix }` 238-244; `Setting` enum 352-364 (no `Lsp*`); `matches()` 411-414; `page()` 443; `label()` 522; `description()` 604; `SettingControl` 730; no `key()` |
| `crates/winc-app/src/app/settings.rs` | F10 | `tool_rows` 53, `tool_row` 137, `tool_setting` 146-152 (`Task::Format`/`Task::Fix`), `settings_commit_field` 1006, `settings_commit_command(task, id, command)` 1037; `app/settings/` = `adopt.rs`, `formatters.rs`, `tests.rs` (no `switches.rs`, `values.rs`) |
| `crates/winc-app/src/app/status/motion.rs` | — | no `ModuleFx` |
| `crates/winc-app/src/app/workspace/{files.rs, loading.rs, background_save.rs, watch.rs, global.rs, outline.rs}` | F08 (`session.rs`), F15 (`editor/format.rs`) | `loading.rs` `finish_load` 83 → `sync_documents` 88 (no `lsp_opened`); `files.rs` save result 717-720 (`flash`, `blame_saved`, `run_file_saved`); `background_save.rs` `saved_in_background` 93 (107-108 same trio); `watch.rs` `files_changed` 180, `sync_documents` 253; `global.rs` `poll_replace_all` 854, `finish_replace_all` 883; no `tab_windows.rs`, no `editor/links.rs`, no `preview/markdown/suggest.rs` |
| `crates/winc-editor/src/{document.rs, lib.rs, editing/folding.rs, tools/shell/}` | F17 (`test_util.rs`) | `document.rs` mods 38-46 (no `lsp`), `Document` 427, `revision` 487; `lib.rs` `pub use` 24-41; `editing/folding.rs` `Folds::edit` 636 (`start, removed, inserted, lines`, no lsp param); `tools/shell/` = `environment`, `process`, `tests.rs` (no `lsp.rs`) |
| `crates/winc-config/src/{config.rs, config/fields.rs, state.rs}` | — | no `lsp_*` fields, no `lspApproved`/`lspIgnored` |
| `crates/winc-i18n/src/catalog.rs`, `locales/{en-US,zh-CN}/*.ftl` | F04 (`workspace-projects-start-page`), F06/F07 texts | 11 `.ftl` per locale, no `lsp.ftl`; `FILES` lacks `"lsp"` |

### 3.2 Classification per mount point

Classification key: (a) clean add — new file/module or a hunk in a file that carries no fork feature; (b) co-located — same file as a fork feature, different hunk, no shared lines; (c) colliding — overlaps the fork's window hand-off, project switching or project-closing logic.

| # | Upstream mount point (`U:`) | Fork location (`F:`) | Class | Note |
| --- | --- | --- | --- | --- |
| 1 | `crates/winc-lsp/**` (added by 2500985e …) | new crate `crates/winc-lsp/` + workspace `Cargo.toml` member entry `winc-lsp = { path = "crates/winc-lsp" }` + `globset` | (a) | `members = ["crates/*", "xtask"]` already globs it; only the `[workspace.dependencies]` lines are new |
| 2 | `app/lsp.rs` + `app/lsp/*.rs` at `P:` | new `crates/winc-app/src/app/lsp.rs` + `app/lsp/` | (a) | `app.rs:16` `pub(crate) mod lsp;` inserted in the alphabetical list (`F: app.rs:7-27`, after `input` 13 / before `lifecycle` 14) |
| 3 | `app.rs:771` `lsp: lsp::Manager` + `app.rs:152-154` `UserEvent::{Lsp, LspTask}` | `F: app.rs:794-796` (between `editor` and `terminal`), `F: app.rs:129` enum | (b) | F01/F02/F03/F06/F07 fields live at 842-850 and 922-924; the `lsp` field goes at 795, different hunk |
| 4 | `app/lifecycle/startup.rs:68` `lsp: Default::default()` | `F: app/lifecycle/startup.rs:50-51` | (b) | F08 wiring is elsewhere in the same file |
| 5 | `app/lifecycle/events.rs:539-540` `UserEvent::Lsp/LspTask` arms | `F: app/lifecycle/events.rs:453` (`Definitions` arm neighbourhood) | (a) | `P:` shape: `Lsp(wake) => self.poll_lsp(Some(wake))`; the `U:` `poll_lsp_places` line (537) needs navigation.rs (664781db) — include or drop with that module |
| 6 | `events.rs:396` `dismiss_lsp_tooltip` in `ModifiersChanged` | `F: events.rs:369-370` | (a) | needs the `state.difference(self.pointer.modifiers)` check (upstream-only refactor) or a simpler `dismiss_lsp_tooltip()` before the assignment |
| 7 | `events.rs:750` `check_lsp_rename`, `946` `lsp_feature_tick` | `F: events.rs:607`, `776` | (a) | `check_lsp_rename` arrives with rename.rs (4e603c95); `lsp_feature_tick` exists at `P:` (908) |
| 8 | `winc.rs:205-208` `Shared::{lsp_asked, lsp}` | `F: winc.rs:183-207` `Shared` — add `lsp_asked` only (`P:` shape) | (b) | F04/F06/F07 fields (`projects`, `ask_on_quit`) are different lines; `Shared` is `#[derive(Default)]` so `RefCell<HashSet>` fits |
| 9 | `winc.rs:571` `shared.lsp.focus` in `activate` | not needed for `P:` shape | — | `F: winc.rs:803-824 activate` stays untouched |
| 10 | `winc.rs:592, 633-646` `deliver_lsp` in `settle` | not needed for `P:` shape | — | `F: winc.rs:468-489 settle` stays untouched |
| 11 | `winc.rs:1256-1257` `UserEvent::Lsp` → `hub.drain` in `user_event` | not needed; `F: winc.rs:1029-1032` fallback already delivers `Lsp(wake)` to `recipient(envelope.to)` | — | the `Lsp(u64)` wake carries no `Recipient`; the `P:` `Client::start` closure captures a `WindowProxy` built with `WindowProxy::to(key)` (per-window proxy, as the fork's `add_project` already builds for each `App`) |
| 12 | `winc.rs:619` `drop_closed` keeps `lsp_running()` windows | fork has no `drop_closed`; macOS hidden-window path is `F: closing.rs:397-409 close_window_now` + `F: winc.rs:846-879 settle_projects` (removes `project_closed` slots at 870-871 `self.windows.retain(open)`) | (c) | Overlap: `settle_projects` drops the `App` right after `request_close_project`; in the `P:` shape `stop_all_lsp()` only starts the shutdown handshake (`Client::shutdown()` → `Event::Stopped` arrives later). Dropping the `App` drops `Manager.servers` → `Client` → `impl Drop for Client { self.shutdown(); }` (`U: winc-lsp/src/client.rs:339-344`), which sends `shutdown` and waits `SHUTDOWN_TIMEOUT`; the process is killed by `Process::drop` (`transport.rs:190-194`). Net effect: closing a project with running servers blocks the UI thread for the shutdown timeout per server unless `settle_projects` keeps the slot until `!app.lsp_running()` |
| 13 | `winc.rs:762-765` `advance_quit`: `stop_all_lsp()` then `return !shared.lsp.borrow().running()` | `F: winc.rs:525-580 advance_quit` (F07: `Quitting::active`, `ask_to_quit` activates each project) | (c) | Overlap: F07 re-activates the quitting project at 566-571 and returns `true` immediately; the `P:` shape needs `for slot in &mut self.windows { slot.app.stop_all_lsp(); }` before 566 and `return self.windows.iter().all(|slot| !slot.app.lsp_running());` after it, so the event loop exit waits for every project's servers. `after_event` (668-682) loops `settle` → `exit()`, so a `false` return keeps polling; `settle` must then also call `app.receive`/`poll_lsp` for each slot to drain `Event::Stopped` (the `Lsp` wake arrives via `user_event`, so no extra call is strictly needed) |
| 14 | `winc.rs:683-693` `drop_closed` doc comment only | — | — | documentation |
| 15 | `app/lifecycle/closing.rs:408 (P:) / 446 (U:)` `stop_all_lsp()` / `leave_lsp()` in `close_window_now` | `F: closing.rs:397-409` (`#[cfg(macos)]`) | (b) | insert `self.stop_all_lsp();` as first line, same as `P:` |
| 16 | `app/lifecycle/closing.rs:513, 531` `lsp_documents_changed()` after tab close | `F: closing.rs:443` (`discard_tab`) and `461` (`remove_tab`); also `remove_tabs` 418-433 | (b) | F06/F07 live in `finish_close` 355-384 and `request_close_project` 138-147; tab close functions are shared code |
| 17 | `app/lifecycle/closing.rs:94, 109, 118` `cancel_lsp_rename()` in `restart/ask_quit/request_close_window` | fork: `request_quit` 79, `ask_before_close`, `request_close_window` (F07: Windows/Linux `request_close_window` → `request_quit`) | (b) | only with rename.rs; add to `request_close_project` 138 too so a deferred project close (F07 `defer_close`) also ends the rename |
| 18 | `app/lifecycle/closing.rs:355-384 finish_close(CloseProject)` (fork-only arm) | `F: closing.rs:379-383` | (c) | Add `self.stop_all_lsp();` before `self.project_closed = true;` (380) — upstream has no project-close path; without it the servers keep running until the `App` is dropped in `settle_projects` (row 12) |
| 19 | `app/lifecycle/notice.rs:23, 79, 320` `EnableLsp` | `F: app/lifecycle/notice.rs` `NoticeAction` | (a) | F07 notice ownership is in `closing.rs`/`deferred_close`, not in `NoticeAction` |
| 20 | `notice.rs:154-158` rename status text (`lsp-renaming`, `lsp-rename-hint`) | `F: notice.rs` `status_text` | (a) | only with rename.rs |
| 21 | `app/lifecycle/window.rs:34-35` `dismiss_lsp_hover` + `lsp_dismissed = false` in `cursor_left` | `F: window.rs:31-37` | (b) | same function as F01 hand-off state reset (`set_hover(Hover::None)`), different lines |
| 22 | `app/lifecycle/window.rs:825-826, 834` `check_lsp_rename; track_lsp;` / `track_lsp_settings` in `prepare_frame` | `F: window.rs:748-769 redraw` (`vim_sync` 762 first call) | (b) | insert `self.track_lsp();` before 762 and `self.track_lsp_settings();` at the end of the chain (after `git_follow_active()` 767); F21 `sync_window_input` is called from `target.rs`, not here |
| 23 | `app/hover.rs` `Hover::LspDiagnostic`, `app/status/status_bar.rs` `StatusItem::Lsp` + `reoffer_lsp` + `MenuTarget::Lsp` + `sync_lsp_documents` | `F: app.rs:446` `Hover`, `F: app/status/status_bar.rs:18` `StatusItem` (and its hit-testing / menu mapping) | (a) | fork has no `app/hover.rs`; co-located with F02/F03 status-bar hits if any |
| 24 | `app/hits.rs:53-61, 202-206, 266-270` `lsp_*` hit fields | `F: app/hits.rs:9-93` + `clear` 100 | (b) | `project` hit field 25 (F02) is in the same struct; new fields append |
| 25 | `app/input/mouse.rs:42, 153-160` tip mouse-up / wheel | `F: mouse.rs:41` (`on_mouse_up`), `140-152` (`wheel`) | (b) | F03 `Drag::Project` release at 53-60 sits between the two LSP hooks; order: `lsp_tip_mouse_up` check first (42), project drop later |
| 26 | `app/input/mouse/click.rs:19-45, 56-59, 280-281` rename mouse-down, `Target::LspFix/LspTip` | `F: click.rs:8` (`on_mouse_down`), guards 10-28, project press 30-31 | (b) | F02/F03 project-list press is a separate guard; LSP targets resolve after `target_at` |
| 27 | `app/input/mouse/drag.rs:25, 29, 38` | `F: drag.rs` (F03 threshold) | (b) | different hunks |
| 28 | `app/input/mouse/target.rs` `Target::{LspFix, LspTip}`, `lsp_tip_at`, `lsp_diagnostics` hits, `lsp_tip_cursor` | `F: target.rs:890` enum, `180 hover_at`, `279 target_at`, `1159`-equivalent cursor icon | (b) | F21 `sync_window_input` (12) and F02 `project_list_at` checks run at the top of `target_at`; LSP targets are resolved after them so the project list keeps priority |
| 29 | `app/input/actions.rs:28-29, 88, 539-553, 768-781, 874` | `F: actions.rs:99-100` (definition arms), `514-519` (module availability) | (a) | `Module::Lsp` must be added to `F: keymap/action.rs:267-274` and `module()` 956-1006 |
| 30 | `app/input/keyboard.rs:76-79 … 264`, `keyboard/ime.rs:15-16` | `F: keyboard.rs` (single file) | (a) | ime hooks go where the fork handles IME enable/disable |
| 31 | `app/input/context_menu.rs:194-220, 387-390, 742-755, 1029-1030, 1116-1117, 1276-1322` | `F: context_menu.rs:79` (`MenuCommand`), 639-640 (labels), 705-706 (→ `Action`), 743-793 (`MenuTarget`) | (b) | F06 `CloseProject` and F14 `Location` sit in the same enums; `MenuTarget::LspServer(&'static str)` replaces the fork's `MenuTarget::Tool(Task, &'static str)` usage for LSP rows (`Tool` 785 is format/fix only) |
| 32 | `context_menu/{checks.rs, labels.rs}` | fork has neither file | (a) with substitute | fork equivalents: `present.rs` (label/check building inline) — add `lsp_menu_checked`/`lsp_server_label` calls where `present.rs` builds the `Tool`/`AddLanguage` menus (367, 389, 1177, 1325) |
| 33 | `context_menu/present.rs:460-461, 577-581, 935-937, 1101`; `run.rs:473-478, 565-575, 754, 783-784` | `F: present.rs:182/442` (editor menu), `367/389`; `run.rs:9/105` (`run_menu_command`/`run_editor_command`), `170/276` | (b) | F06 `Project` arms (`present.rs:395`, `run.rs:147`) are separate match arms |
| 34 | `keymap/action.rs:315-331, 491, 774-782, 1097-1105, 1421-1429`; `action/{english,list}.rs` | `F: keymap/action.rs:11` (`Action`), `267-274` (`Module`), `278` (`title`), `508-509` (English titles), `956` (`module`) | (a) | fork has no `action/` dir; F06 `Action::CloseProject` is a sibling variant |
| 35 | `keymap/presets.rs:413-414, 484-487, 809-812, 832-833` default bindings | `F: keymap/table.rs:154-155` (next to `GoToDefinition F12`, `FindReferences ⇧F12`) | (a) with substitute | fork uses `keymap/table.rs` rows, not `presets.rs`; upstream default keys (`F1` hover, `Ctrl+Space` complete, `F2`/`⇧F2` problems, `⇧F6`/`F2` rename, `Alt+Enter`/`Ctrl+.` code actions) must be re-expressed in `table.rs` format; check conflicts with existing `F12`/`⇧F12` rows |
| 36 | `app/scroll/wheel.rs:178-181, 192` | `F: app/scroll/wheel.rs` (`scroll_projects` is F02 here) | (b) | different function |
| 37 | `app/status/motion.rs:54, 96-169` `ModuleFx::Lsp` | fork has no `ModuleFx` | (a) with substitute | optional page-fade effect; `U: app/settings.rs:467` reads `motion.module_fx.lsp` — drop that read in the fork port |
| 38 | `app/editor/definition.rs:36, 240, 839` `lsp_navigate` fallback + `protocol_range` | `F: app/editor/definition.rs` (`go_to_definition`/`find_references`) | (a) | hook: try LSP first, fall back to the built-in search |
| 39 | `app/editor/{links.rs, editing.rs, format.rs, hint.rs, sticky.rs, scrollbar.rs, symbols.rs}` hooks | fork `editor/` has `editing.rs, format.rs, hint.rs, sticky.rs, scrollbar.rs, symbols.rs`, no `links.rs` | (a) | `hint.rs` 26/56/65 (`DiagnosticCard`) and `scrollbar.rs` `ScrollArea::{LspTip, LspHint, LspDoc}` are additive |
| 40 | `app/vim.rs:292, 378` `!self.lsp_renaming()` | `F: app/vim.rs` | (a) | only with rename.rs |
| 41 | `app/preview/markdown/suggest.rs` `LanguageServer(CompletionRow)` | fork has no `markdown/suggest.rs` | (a) with substitute | optional; skip unless the fork has an equivalent suggestion source |
| 42 | `app/workspace/loading.rs:164` `lsp_opened(id)` | `F: loading.rs:83-88` after `finish_load` | (b) | F08 session restore runs through `restore_windows`, different hunk |
| 43 | `app/workspace/files.rs:353, 944, 1054`; `tab_windows.rs:72`; `background_save.rs:127` | `F: closing.rs:443/461` (tab close), `F: files.rs:717-720` + `background_save.rs:107-108` (save result: add `lsp_saved(id)` after `blame_saved`) | (a) | fork has no `tab_windows.rs`; `flash(t!("lsp-renaming"))` only with rename.rs |
| 44 | `app/workspace/watch.rs:597`, `global.rs:852` `sync_lsp_documents()` | `F: watch.rs:253 sync_documents` callers / `files_changed` 180; `F: global.rs:854 poll_replace_all` / `883 finish_replace_all` | (a) | upstream calls it at the end of the disk-sync batch (after `finish_take_disk_version`) and before `finish_replace_all` |
| 45 | `app/workspace/outline.rs:469` `lsp_symbols(doc)`; `editor/symbols.rs:79-180` | `F: workspace/outline.rs`, `F: editor/symbols.rs` | (a) | symbols.rs added by f01098d9 |
| 46 | `app/settings.rs:243, 467, 486, 872-873, 999`; `settings/{switches,values,adopt}.rs` | `F: app/settings.rs:53 tool_rows, 137 tool_row, 146-152 tool_setting, 1006 settings_commit_field, 1037 settings_commit_command`; `app/settings/{adopt.rs, formatters.rs}` | (b) | F10 staging switch lives in `layout/settings.rs` Modules page and `app/settings.rs`; LSP adds `Setting::LspCommand(id)` to the `Tool`-row machinery (`tool_setting` 146-152 returns `(Task, id)` — LSP needs a third kind or a separate `settings_commit_lsp`), `switches.rs`/`values.rs` have no fork counterpart (`values.rs` only drives the "changed" marker — skip) |
| 47 | `layout/settings.rs` `Setting::{LspAutoStart, LspCommand, AddLspLanguage, LspModule}`, `ToolLanguages.lsp`, `matches()` server names | `F: layout/settings.rs:352-364` (`Setting`), `238-244` (`ToolLanguages`), `411-414` (`matches`), `184-212` (Format page), `179-183` (Modules page) | (b) | F10 `Setting::Staging…` is a sibling variant in the Modules page (179-183) |
| 48 | `layout/settings/pages.rs` `SettingsPage::LanguageServices`, `Modules { lsp }`, `ALL` 14 pages | fork has no `pages.rs`; `F: layout/settings.rs:39-42` (`Modules { git, terminal }`), `46` (`ALL` 8 pages), `58-63` (`listed`) | (a) with substitute | add `LanguageServices` page + `modules.lsp` in the single fork file; F02 project list width (`Layout::projects`) affects page width — page layout code must account for `PROJECTS_WIDTH = 190.0` when >1 project |
| 49 | `layout/settings/controls.rs:85`, `view/settings.rs:175, 399, 409, 857` | fork `view/settings.rs` (no `controls.rs`) | (a) with substitute | `LspCommand` rows render like `FormatCommand` rows |
| 50 | `app/lsp/settings.rs` (server checks, `settings_choose_lsp`, `settings_commit_lsp`, `settings_add/remove_lsp_language`) | new file | (a) | depends on `winc-editor/src/tools/shell/lsp.rs` (row 52) |
| 51 | `winc-config` `lsp_enabled`, `lsp_auto_start`, `lsp_commands`, `lsp_approved`, `lsp_ignored` | `F: crates/winc-config/src/config.rs`, `config/fields.rs` (`("lsp", LSP)` section), `state.rs` | (a) | additive fields; `State` JSON keys `lspApproved`/`lspIgnored` are per-project state — fits F08's per-project `State` records |
| 52 | `winc-editor` `document/lsp.rs`, `Document.lsp`, `Folds::edit` lsp param, `reset_lsp_text`, `tools/shell/lsp.rs`, `winc-lsp` dep | `F: crates/winc-editor/src/document.rs:38-46` (mods), `427` (`Document`), `lib.rs:24-41`, `editing/folding.rs:636` (`Folds::edit`), `tools/shell/` (new `lsp.rs`), `Cargo.toml:12-17` | (a) | `Folds::edit` signature change touches every caller in `winc-editor` |
| 53 | `winc-i18n` `lsp.ftl` (51), `settings.ftl` (7), `commands.ftl` (9), `catalog.rs` `FILES` `"lsp"` | `F: crates/winc-i18n/locales/{en-US,zh-CN}/` (new `lsp.ftl`, additions to `settings.ftl`/`commands.ftl`), `src/catalog.rs` `FILES` | (b) | F04/F06/F07 texts sit in `workspace.ftl`/`menu.ftl`; `settings.ftl` and `commands.ftl` get additive keys |
| 54 | `view/lsp.rs`, `app/snapshot/lsp.rs`, `view/tooltip.rs`, `view/editor/hint/card.rs` | new files + `F: view/tooltip.rs`, `view/editor/hint.rs` | (a) | snapshot tests follow the fork's `app/snapshot/` layout (`projects.rs`, `windows/`) |
| 55 | `app/animation/presence.rs:96-169` | fork `app/animation/` (no `presence.rs`) | (a) with substitute | optional; tied to `ModuleFx` (row 37) |
| 56 | `app/workspace/session.rs:762` `Module::Lsp => Setting::LspModule` | `F: app/workspace/session.rs` (F08) | (b) | F08's session restore code is in the same file; one match arm |
| 57 | `app/lifecycle/window_icon.rs` (8d2afb17) | fork has no `window_icon.rs` | — | unrelated to LSP behaviour (icon load path touched by the grep) |

Rows 12, 13 and 18 are the only colliding items; all three reduce to one rule: a project that leaves `Winc::windows` must first stop its servers, and `Winc::after_event` must keep looping `settle` until every remaining `App` reports `!lsp_running()` before `event_loop.exit()`.

## 4. Settings defaults inherited from upstream/main

| Key / field | Storage | Default on upstream/main | Effective behaviour | `U:` ref |
| --- | --- | --- | --- | --- |
| `lsp.enabled` | `Config.lsp_enabled: Option<bool>` | unset → `false` | `lsp_enabled()` = `self.config.lsp_enabled.unwrap_or(false)`; `Setting::LspModule` switch writes `Some(on)`; toggling calls `lsp_module_changed()`; the `LanguageServices` page is listed only when on | `winc-config/src/config.rs:404`; `app/lsp.rs:163`; `app/settings/switches.rs:77, 204, 287-288`; `layout/settings/pages.rs:73` |
| `lsp.autoStart` | `Config.lsp_auto_start: Option<bool>` | unset → off | switch state `== Some(true)`; `auto_starts_lsp(&key)` = `lsp_enabled() && !state.lsp_ignored.contains(&key.root) && (lsp_auto_start == Some(true) \|\| state.lsp_approved.contains(&key.record())) && !(server previously failed)`; otherwise the server is offered through a notice (`lsp-offer`, button `lsp-enable`) | `winc-config/src/config.rs:407`; `app/settings/switches.rs:11, 111-114`; `app/lsp/prompt.rs:63-70, 42, 73` |
| `lsp.commands.<language>` | `Config.lsp_commands: BTreeMap<String, String>` | empty map | per-language command line; absent → the built-in server from `winc_lsp::SERVERS` (`server_with_command(language, configured)`); validated by `validate_lsp_command` (empty / relative / invalid / not found → `lsp-command-empty`, `lsp-command-relative`, `lsp-command-invalid`, `lsp-command-not-found`); edited from the `LanguageServices` page rows `Setting::LspCommand(lang)` (`settings_commit_lsp`) | `winc-config/src/config.rs:409`; `winc-lsp/src/server.rs:102`; `winc-editor/src/tools/shell/lsp.rs:61`; `app/lsp/settings.rs:313` |
| `lspApproved` | `State.lsp_approved: Vec<String>` (per project state file) | empty | `ServerKey::record()` strings of servers the user approved once; makes `auto_starts_lsp` true for that server | `winc-config/src/state.rs:57, 623-632, 799-814`; `app/lsp/prompt.rs:13-19, 73` |
| `lspIgnored` | `State.lsp_ignored: Vec<PathBuf>` (per project) | empty | roots silenced from the server menu (`lsp-silence` → `silence_lsp`); excluded from `auto_starts_lsp` and from `link_lsp_probes` | `winc-config/src/state.rs:59`; `app/lsp/prompt.rs:239`; `app/lsp.rs:288-307` |
| `SettingsPage::LanguageServices` | runtime | hidden when `lsp.enabled` is off | rows: `LspAutoStart` + group `settings-section-lsp-servers` (`LspCommand(lang)` for each listed language, `AddLspLanguage`) | `layout/settings/pages.rs:22, 73, 420-430` |
| `SettingsPage::Modules` row `LspModule` | runtime | listed beside Git/Terminal/Remote modules | same switch as `lsp.enabled` | `layout/settings/pages.rs:391-399` |
| listed server languages | `settings.listed.lsp: Vec<&'static str>` | languages with a configured command or an installed built-in server (`refresh_lsp_rows`), plus languages added via `settings_add_lsp_language` | rebuilt by `refresh_lsp_rows`, sorted by `winc_syntax::languages()` order | `layout/settings.rs:31-32`; `app/lsp/settings.rs:86-113, 345` |
| built-in server catalogue | `winc_lsp::SERVERS` | rust-analyzer (rust), basedpyright-langserver (python), pyright-langserver (python), pylsp (python), clangd (c, cpp), gopls (go), typescript-language-server (typescript, tsx, javascript), texlab (latex), lua-language-server (lua) | `servers_for(language)` iterates candidates in that order; `--version`/`version` probes feed `Shell::check_lsp` (`VersionCheck`) | `winc-lsp/src/server.rs:36-93, 94-107`; `winc-editor/src/tools/shell/lsp.rs:25-37, 119` |
| key bindings | keymap presets | IDEA preset: `LspHover F1 \| Ctrl+Q`, `LspComplete Ctrl+Space`, `LspNextProblem F2`, `LspPreviousProblem ⇧F2`, `LspRename ⇧F6`, `LspCodeActions Alt+Enter`; VS Code preset: `LspNextProblem F8`, `LspPreviousProblem ⇧F8`, `LspHover ⌘K ⌘I \| Ctrl+K Ctrl+I`, `LspComplete Ctrl+Space`, `LspRename F2`, `LspCodeActions ⌘. \| Ctrl+.` | `LspStart/LspStop/LspRestart` have no default binding (menu/command palette only) | `keymap/presets.rs:413-414, 484-487, 809-812, 832-833` |
| timeouts | `winc-lsp` constants | `INITIALIZE_TIMEOUT = 15 s`, `SHUTDOWN_TIMEOUT = 3 s` (`300 ms` under `cfg!(test)`) | init failure → `lsp-start-failed`; shutdown handshake → forced kill after the timeout | `winc-lsp/src/client.rs:29, 33, 326-336` |
| log cap | `LOG_LINES = 100` per server | — | `lsp-log` notice shows the tail | `app/lsp.rs:800` |

The fork inherits these values unchanged when it ports the `P:` code: `P:` has the same `lsp_enabled()`/`auto_starts_lsp` logic (`P: app/lsp.rs:155-159`, `P: app/lsp/prompt.rs`), the same config fields (`lsp.commands` appeared with bfdf06f1/2500985e) and the same `SERVERS` catalogue (crate added by 2500985e; later commits only added servers or checks). Per-project `State` records (`lspApproved`, `lspIgnored`) fit the fork's per-project state files (F08) without changes.

## 5. Risks

### 5.1 One-window-per-`App` assumptions in upstream LSP

| Assumption | Where | Fork situation | Handling |
| --- | --- | --- | --- |
| `Shared::lsp: Rc<RefCell<Hub>>` exists and `App::lsp_hub()`/`lsp_owner()` read it | `U: winc.rs:207-208`; `U: app/lsp.rs:335-342` | `F: winc.rs:183-207` `Shared` has no `lsp`; `#[derive(Default)]` | port the `P:` shape (`Manager.servers`), skip `hub.rs` entirely; only `Shared::lsp_asked: RefCell<HashSet<String>>` (`P: winc.rs:168`) is added |
| `Winc::activate` notifies the hub (`shared.lsp.focus(key)`) | `U: winc.rs:571` | `F: winc.rs:803-824 activate` is the F01 hand-off (`take_window`/`put_window`) | no hub call; the hand-off reset list (F01 contract "清理拖动、悬停、提示") must also run `dismiss_lsp_hover()`, `dismiss_lsp_tooltip()` and set `overlays.tooltip.lsp_dismissed = false`, because `App.lsp.hover/tip/tips` and `hits.lsp_*` belong to the outgoing project and the incoming project's `prepare_frame` (`track_lsp()`) rebuilds its own |
| `Winc::settle` calls `deliver_lsp()` every iteration | `U: winc.rs:592, 633-646` | `F: winc.rs:468-489 settle` | not needed: at `P:` the wake goes to the owning `App` (`F: winc.rs:1029-1032` → `recipient()` 449-457 → `App::user_event` → `handle_event`) |
| `Winc::user_event` has a `UserEvent::Lsp` arm that drains the hub | `U: winc.rs:1256-1257` | `F: winc.rs:997-1036` has no such arm | keep it absent; the per-project proxy from `Winc::reserve` (`F: winc.rs:408-416`, `to: Recipient::Window(key)` at 412) is what `P: app/lsp.rs:303` captures (`self.link.proxy.clone()`), so the wake is already addressed |
| `App::lsp_running()` is process-wide | `U: app/lsp.rs:390-392` | fork needs per-project | `P: app/lsp.rs:393-396` is per `App` (`self.lsp.running != 0`) |
| `drop_closed` keeps a hidden window while its servers stop | `P: winc.rs:619`; `U: winc.rs:683-693` | fork has no `drop_closed`; `F: winc.rs:846-879 settle_projects` removes `project_closed` slots at 872 `self.windows.retain(open)` in the same `settle` pass | the `App` is dropped right after `stop_all_lsp()`; see 5.2 for what the drop does |
| `advance_quit` waits for every server before `event_loop.exit()` | `P: winc.rs:690-692`; `U: winc.rs:762-765` | `F: winc.rs:525-580 advance_quit` (F07) returns `true` at 566-571 after re-activating `Quitting::active`; `after_event` 668-682 then calls `event_loop.exit()` at 672 | add `stop_all_lsp()` on every slot before 566 and return `self.windows.iter().all(|slot| !slot.app.lsp_running())` instead of `true`; `after_event` re-runs `settle` until the wakes (`Event::Stopped` → `poll_lsp` → `running -= 1`) arrive |
| `Shared::lsp_asked` dedups offers per process | `P: winc.rs:168`; `U: app/lsp/prompt.rs:49, 100, 219` | fork `Shared` lives for the whole process (`F: winc.rs:288 Winc.shared`) | same semantics: a server is offered once per run even if two projects share a root |
| `Owner = Option<WindowKey>` / `AppLink.key` | `U: app/lsp/hub.rs:22`; `U: app/lifecycle.rs:105` | `F: app/lifecycle.rs:85` `key: Option<WindowKey>` exists; `WindowKey` is the project key (`F: winc.rs:33`, `reserve` 409) | only relevant if the hub is ported later; keys are monotonic (`next_key += 1`, 410), so a late wake for a removed project resolves to `None` in `recipient()` and is dropped |
| `Shared` shape differences | `U: winc.rs:199-251` has `documents`, `count`, `remote_copy`, `clipboard_writes`, `remote_project`, `windows`, `failed`, `cursor_window`; `U: winc.rs:96-109` `Request::{MoveToNewWindow, DragOver, DropOn, …}` | `F: winc.rs:88` `Request::{NewWindow, Focus, MoveProject, CloseProject, Moved}`; no `documents`/`count` | LSP code at `P:` touches only `shared.lsp_asked`; nothing else in `Shared` |
| tests assume one `App` per window | `U: app/lsp/tests.rs` (a44dcadf), `app/snapshot/lsp.rs` (3656f37d), `winc-lsp/src/*/tests.rs` (2500985e, 9c533a36, c12e1df0, a2e301e9) | fork tests live under `app/snapshot/{projects.rs, windows/}` (F02/F06/F07/F21) | `#[cfg(all(test, unix))] mod tests` in `lsp.rs` stays unix-only; snapshot LSP tests must be written against the fork's single-window `Winc` test harness (`F: crates/winc-app/src/winc/tests.rs`), not upstream's multi-window one |

### 5.2 What `stop_all_lsp()` and dropping an `App` actually do (refines §3.2 rows 12–13)

- `stop_all_lsp()` (`P: app/lsp.rs:398-413`) → `stop_lsp(key, false)` (`354-385`) → `client.shutdown()` (`U: winc-lsp/src/client.rs:326-336`): sets `stopping`, stores a deadline `now + SHUTDOWN_TIMEOUT` (3 s), notifies the writer thread and sends `Input::Shutdown`. The call is non-blocking; the UI thread never waits.
- The writer thread (`U: winc-lsp/src/client/writer.rs:38 process(…)`, `354-361 Input::Shutdown`) sends `shutdown`/`exit` and calls `process.kill()` (`149, 167, 171`) when the deadline passes or the server exits; `Process::kill` (`U: winc-lsp/src/transport.rs:164-185`) sends `SIGKILL` to the process group (`-pgid`, unix) or `TerminateJobObject` (windows) and `Process::drop` (`190-194`) reaps with `wait()`.
- Dropping the `App` (as `F: winc.rs:872 retain(open)` does) drops `Manager.servers` → `Server.client` → `impl Drop for Client { fn drop(&mut self) { self.shutdown(); } }` (`U: winc-lsp/src/client.rs:339-344`), which is the same non-blocking handshake. The writer thread keeps running until the deadline and kills the server; nothing blocks the UI thread. Consequences for the fork:
  - the `Event::Stopped` for that server can no longer be polled (the `App` is gone); the wake arrives at `recipient()` → `None` and is dropped (`F: winc.rs:1029-1032`);
  - `close_lsp_problems()`/`forget_lsp_features` run inside `stop_lsp` before the drop, so no stale notices survive;
  - a project closed while the last server is still shutting down is invisible to `advance_quit`'s `all(!lsp_running)` check — harmless, because the writer thread owns the kill.
- At process exit the situation differs by platform: on Windows the job object is created with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` (`U: winc-lsp/src/transport.rs:213-246`), so closing the handle at process exit kills the server; on Unix the server is in its own process group (`transport.rs:136-137 process_group(command, 0)`) and survives the parent's exit unless the writer thread reached `process.kill()` first. Hence the `P:` `advance_quit` wait (`P: winc.rs:690-692`) is what prevents orphaned servers on Linux/macOS; the fork's `advance_quit` must keep that wait (`F: winc.rs:566-571`).

### 5.3 Platform-specific code and `cargo check --target x86_64-unknown-linux-musl`

| Item | `U:` ref | Effect on the musl check |
| --- | --- | --- |
| workspace `windows-sys = "0.59"` + `winc-lsp` `windows-sys.workspace = true` | `Cargo.toml:49`; `crates/winc-lsp/Cargo.toml` `[target.'cfg(windows)'.dependencies]` | the fork has no workspace `windows-sys` entry (`F: Cargo.toml`; `F: crates/winc-app/Cargo.toml:70` declares it locally). Cargo resolves `workspace = true` at manifest time for every target, so the missing workspace entry fails the check before compilation; either add `windows-sys = "0.59"` to `[workspace.dependencies]` (and move the fork's local declaration to `workspace = true` with its feature list) or point `winc-lsp` at a local `windows-sys = { version = "0.59", features = […] }` |
| `globset = { version = "0.4", default-features = false }` | `Cargo.toml:67-69` | new workspace dependency; pure Rust; adds entries to `Cargo.lock` |
| `libc` under `[target.'cfg(unix)'.dependencies]` | `crates/winc-lsp/Cargo.toml` | fork workspace already has `libc = "0.2"` (`F: Cargo.toml:52`); musl provides `kill`, `getpgid`, `pid_t` (`transport.rs:169-174, 203-209`) |
| `std::os::unix::process::CommandExt::process_group(command, 0)` | `transport.rs:136-137` | std API (stable since 1.64); both workspaces use edition 2024 / rust-version 1.89 |
| `creation_flags(CREATE_NEW_PROCESS_GROUP \| CREATE_NO_WINDOW)`, job object | `transport.rs:139-156, 213-246` (`#[cfg(windows)]`) | not compiled for the musl target |
| `notify.workspace` for file watching (`client/files.rs`, 9c533a36) | `crates/winc-lsp/Cargo.toml` | fork workspace `notify = { version = "8", default-features = false, features = ["macos_fsevent"] }` (`F: Cargo.toml:55`); musl uses the inotify backend |
| `ropey.workspace` (`did_open(uri, language, version, text: Rope)`) | `client.rs:235`; `Cargo.toml:39` | fork `ropey = { version = "1.6", default-features = false, features = ["simd", "cr_lines"] }` (`F: Cargo.toml:32`); unchanged |
| `#[cfg(all(test, unix))]` LSP tests | `app/lsp.rs:870-871` (`P:`), `app/lsp/tests.rs`, `winc-lsp/src/*/tests.rs` | `cargo check --target …` does not build test code; `cargo test --target x86_64-unknown-linux-musl` needs a musl toolchain and would compile these tests (they spawn real servers via `winc-editor` test utilities, F17) |
| `winc-app` cfg(unix) branches near LSP hooks | `app/lifecycle/events.rs:532-533` (`PickFailed`), `app/lsp.rs:379-387` test-only helpers | unchanged by LSP |

### 5.4 Other porting risks

| Risk | Evidence | Mitigation |
| --- | --- | --- |
| Substrate mismatch: upstream hooks are written against v0.2.145 files the fork lacks | §1.9 last paragraph; §3.2 rows 32, 35, 37, 41, 48, 49, 55 | port the `P:`-era versions of those hooks (`git show 630484be:<path>`) into the fork's equivalent files (`keymap/table.rs`, `layout/settings.rs`, `app/input/context_menu/present.rs`, `app/status/status_bar.rs`), or land the v0.2.145 substrate first (11-30 backlog) |
| F02 project list steals LSP targets | `F: app/input/mouse/target.rs:279 target_at` checks `project_list_at`/`project_at` first (F02), F21 `sync_window_input` at 12 | resolve `Target::LspTip`/`Target::LspFix` after the project-list checks, as upstream does after overlay checks (`U: target.rs:436-474`) |
| F07 quit negotiation activates every project (`ask_to_quit` → `activate(key)`) | `F: winc.rs:587-597` | each activation runs `prepare_frame` → `track_lsp()` for the newly active project, which can issue hover requests during quit; `stop_all_lsp()` before the final activation (566) cancels them (`P: stop_lsp` → `cancel` + `forget_lsp_features`) |
| F06 `CloseProject` with a deferred close (F07 `defer_close`) | `F: closing.rs:149 defer_close`, `355-384 finish_close` | `stop_all_lsp()` goes in the `CloseProject` arm of `finish_close` (after the save/terminal confirmation, before `project_closed = true`), not in `request_close_project`, so a cancelled close keeps the servers |
| `Folds::edit` signature change touches every `winc-editor` caller | `U: winc-editor/src/editing/folding.rs:716-723` vs `F: …/folding.rs:636` | port the upstream folding.rs hunk together with `document/lsp.rs` (`Attached::edit`) |
| i18n: 67 keys + `FILES` entry | §1.7 | `catalog.rs` `FILES` without `"lsp"` makes `t!("lsp-…")` fall back to the key name; add `"lsp"` after `"menu"` as upstream (`U: catalog.rs:30-31`) |
| `State` JSON gains `lspApproved`/`lspIgnored` | `U: winc-config/src/state.rs:623-632, 799-814` | fork `State` is shared with F08 session files; unknown keys are ignored by older builds, so the format change is forward-compatible |
| `App::notice` (fork) vs `App::notices` (upstream) | `F: app.rs:932`; `U: app/lifecycle/notice.rs` `Notices` | `offer_lsp`/`lsp_module_changed` post `NoticeAction::EnableLsp` notices through the fork's single-`Notice` API |

## 6. Proposed mapping

| Upstream mount point (`U:` unless marked `P:`) | Fork location (`F:`) | Class | Upstream commits touching it |
| --- | --- | --- | --- |
| `crates/winc-lsp/**` + workspace `Cargo.toml` (`winc-lsp`, `globset`, `windows-sys`) | new `crates/winc-lsp/`; `Cargo.toml` `[workspace.dependencies]` | (a) | 2500985e, 9c533a36, c12e1df0, a2e301e9, 5e854f5e, dff918a8, 5d1dc8ee, 5e1e9afa, d966bb1c |
| `app/lsp.rs` + `app/lsp/{actions,commands,completion,edits,features,hover,navigation,prompt,rename,semantic,settings,signature,symbols,workspace,tests}.rs` at `P:` | new `crates/winc-app/src/app/lsp.rs` + `app/lsp/` (port `git show 630484be:…`) | (a) | bfdf06f1, 664781db, 87d62f2f, 59b0c8ed, f0758090, 4e603c95, 866b6e0c, f01098d9, cce8a252, a44dcadf, 630484be (and the pre-v0.2.145 history) |
| `app/lsp/{hub.rs, card.rs, tip.rs, completion/, rename/}` | not ported in the `P:` shape (hub) / port later (card, tip, completion/doc, rename/edit from a2e301e9, 59b0c8ed, 4e603c95) | — | c4ac2ba0, a2e301e9, 59b0c8ed, 4e603c95 |
| `app.rs:16, 152-154, 771` (`mod lsp`, `UserEvent::{Lsp, LspTask}`, `lsp: lsp::Manager`) | `app.rs:13-14` (mod list), `app.rs:129` (enum), `app.rs:794-796` (field) | (b) | bfdf06f1, 664781db, a2e301e9, db4a5299 |
| `app.rs:1131, 1147` (tooltip dismissal, tip drag end) | `app.rs` corresponding `update_hover`/frame-end sites | (a) | a2e301e9 |
| `app/lifecycle/startup.rs:68` | `app/lifecycle/startup.rs:50-51` | (b) | bfdf06f1 |
| `app/lifecycle/events.rs:396, 539-540, 946` | `app/lifecycle/events.rs:369-370, 453, 776` | (a) | bfdf06f1, 45aaf4fd, f0758090, 87d62f2f, 5d1dc8ee, c4ac2ba0, a2e301e9, ef7c443e |
| `app/lifecycle/events.rs:537 (poll_lsp_places), 750 (check_lsp_rename)` | `events.rs:453`, `events.rs:607` — only with navigation.rs / rename.rs | (a) | 664781db, 384aa212, 4e603c95 |
| `app/lifecycle/closing.rs:408 (P:) stop_all_lsp in close_window_now` | `app/lifecycle/closing.rs:397-409` (`#[cfg(macos)]`) | (b) | bfdf06f1 |
| `P: closing.rs:468, 485 lsp_documents_changed` (U: 513, 531) | `app/lifecycle/closing.rs:443` (`discard_tab`), `461` (`remove_tab`) | (b) | bfdf06f1, 45aaf4fd, f0758090, 5d1dc8ee, a2e301e9 |
| `U: closing.rs:94, 109, 118 cancel_lsp_rename` | `closing.rs:79 request_quit`, `request_close_window`, `138-147 request_close_project` (F06/F07) — only with rename.rs | (b) | 4e603c95, a2e301e9 |
| (none upstream) project close with running servers | `app/lifecycle/closing.rs:379-383` `CloseProject` arm of `finish_close`: add `self.stop_all_lsp();` before `self.project_closed = true;` | (c) | — (fork-only path, F06) |
| `app/lifecycle/notice.rs:23, 79, 320 EnableLsp` | `app/lifecycle/notice.rs` `NoticeAction` + `status_text`/action dispatch | (a) | bfdf06f1, 45aaf4fd, 5d1dc8ee |
| `app/lifecycle/notice.rs:154-158` rename status | `notice.rs` `status_text` — only with rename.rs | (a) | a2e301e9 |
| `app/lifecycle/window.rs:34-35, 825-826, 834` | `app/lifecycle/window.rs:31-37` (`cursor_left`), `748-769` (`redraw`: `track_lsp` before `vim_sync` 762, `track_lsp_settings` after `git_follow_active` 767) | (b) | bfdf06f1, 45aaf4fd, 664781db, f0758090, 87d62f2f, 5d1dc8ee, c4ac2ba0, a2e301e9, ef7c443e |
| `P: winc.rs:168 Shared::lsp_asked` | `winc.rs:183-207` `Shared` (+ field) | (b) | 45aaf4fd |
| `U: winc.rs:207-208 Shared::lsp`, `571 focus`, `592/633-646 deliver_lsp`, `1256-1257 Lsp drain` | not ported (hub-only) | — | c4ac2ba0 |
| `U: winc.rs:1283-1288` generic `recipient` → `app.user_event` | `winc.rs:1029-1032` (exists; `reserve` 408-416 builds the per-project proxy) | (a) — no change | bfdf06f1 |
| `P: winc.rs:619 drop_closed` / `U: winc.rs:683-693` | `winc.rs:846-879 settle_projects` (slot removed at 872; `stop_all_lsp` already called in `finish_close`) | (c) | 45aaf4fd, c4ac2ba0 |
| `P: winc.rs:690-692` / `U: winc.rs:762-765` quit waits for `!lsp_running()` | `winc.rs:525-580 advance_quit`: `stop_all_lsp()` on all slots before 566; return `self.windows.iter().all(\|s\| !s.app.lsp_running())` after 571; `after_event` 668-682 loops | (c) | 45aaf4fd, c4ac2ba0 |
| `app/hover.rs`, `app/status/status_bar.rs:30, 97-99, 114, 263` | `app.rs:446 Hover` (+`LspDiagnostic`), `app/status/status_bar.rs:18 StatusItem` (+`Lsp`, `reoffer_lsp`, `MenuTarget::Lsp`) | (a) | bfdf06f1, 45aaf4fd, 664781db, b8c23afe, f0758090, 87d62f2f, 59b0c8ed, 4e603c95, a7e6655b, c4e690c6, d3993c7e, 1107136e, 5d1dc8ee, 1774cc9c, 465b1be5, a2e301e9, db4a5299 |
| `app/hits.rs:53-61, 202-206, 266-270` | `app/hits.rs:9-93` (+ fields), `100 clear` | (b) | same group as above |
| `app/input/mouse.rs:42, 153-160`; `mouse/click.rs:19-45, 56-59, 280-281`; `mouse/drag.rs:25, 29, 38`; `mouse/target.rs` (5, 252-253, 324-352, 436-474, 1159, 1406-1408) | `app/input/mouse.rs:41, 140-152`; `mouse/click.rs:8-31`; `mouse/drag.rs`; `mouse/target.rs:12 (F21), 180, 279, 890` | (b) | same group as above |
| `app/input/actions.rs:28-29, 88, 539-553, 768-781, 874` | `app/input/actions.rs:99-100, 514-519` | (a) | same group as above |
| `app/input/keyboard.rs:76-79 … 264`, `keyboard/ime.rs:15-16` | `app/input/keyboard.rs` (single file) | (a) | 060b79c2, a2e301e9, 4e603c95 |
| `app/input/context_menu.rs:194-220, 387-390, 742-755, 1029-1030, 1116-1117, 1276-1322` | `app/input/context_menu.rs:79, 639-640, 705-706, 743-793` | (b) | bfdf06f1, 45aaf4fd, 664781db, f0758090, 87d62f2f, 59b0c8ed, 4e603c95, c4e690c6, 1107136e, a2e301e9 |
| `context_menu/{checks.rs, labels.rs}` (26-27; 14-18, 136) | `context_menu/present.rs:367, 389, 1177, 1325` (inline check/label building) | (a) with substitute | 664781db, f0758090, c4e690c6 |
| `context_menu/present.rs:460-461, 577-581, 935-937, 1101`; `run.rs:473-478, 565-575, 754, 783-784` | `context_menu/present.rs:182, 442`; `run.rs:9, 105` | (b) | 664781db, f0758090, 87d62f2f, 59b0c8ed, 4e603c95, c4e690c6, a2e301e9 |
| `keymap/action.rs:315-331, 491, 774-782, 1097-1105, 1421-1429`; `action/{english,list}.rs` | `keymap/action.rs:11, 267-274, 278, 508-509, 956-1006` | (a) | bfdf06f1, 664781db, f0758090, 87d62f2f, 59b0c8ed, 4e603c95, c4e690c6, 1107136e, 82a42483 |
| `keymap/presets.rs:413-414, 484-487, 809-812, 832-833` | `keymap/table.rs:154-155` (next to `F12`/`⇧F12`) | (a) with substitute | (v0.2.145 substrate) |
| `app/scroll/wheel.rs:178-181, 192` | `app/scroll/wheel.rs` (`scroll_projects` F02 is a different fn) | (b) | a2e301e9, db4a5299 |
| `app/status/motion.rs ModuleFx::Lsp`, `app/animation/presence.rs:96-169` | no fork counterpart | (a) — optional, skip | 1107136e, 5d1dc8ee, 1774cc9c |
| `app/editor/definition.rs:36, 240, 839` | `app/editor/definition.rs` | (a) | 664781db, 384aa212 |
| `app/editor/{editing.rs:577-578, 757; format.rs:263; hint.rs:26-65; sticky.rs:131; scrollbar.rs:71-138; symbols.rs:79-180}`; `app/vim.rs:292, 378` | fork `app/editor/{editing,format,hint,sticky,scrollbar,symbols}.rs`, `app/vim.rs` | (a) | 87d62f2f, f01098d9, 4e603c95, 866b6e0c, a2e301e9 |
| `app/editor/links.rs:68`, `app/preview/markdown/suggest.rs` | no fork counterpart | (a) — optional, skip | 59b0c8ed |
| `app/workspace/loading.rs:164 lsp_opened` | `app/workspace/loading.rs:83-88` | (b) | bfdf06f1 |
| `app/workspace/files.rs:353, 944, 1054`; `tab_windows.rs:72`; `background_save.rs:127` | `closing.rs:443/461`; `files.rs:717-720`; `background_save.rs:107-108` | (a) | bfdf06f1, 45aaf4fd, f0758090, 5d1dc8ee, a2e301e9 |
| `app/workspace/watch.rs:597`, `global.rs:852 sync_lsp_documents` | `watch.rs:253 sync_documents` callers / `180 files_changed`; `global.rs:854/883` | (a) | 45aaf4fd, f0758090, 5d1dc8ee |
| `app/workspace/outline.rs:469` | `app/workspace/outline.rs` | (a) | f01098d9 |
| `app/workspace/session.rs:762` | `app/workspace/session.rs` (F08) | (b) | cce8a252 |
| `app/settings.rs:243, 467, 486, 872-873, 999`; `settings/{switches,values,adopt}.rs`; `settings/formatters.rs:95-97, 545-549` | `app/settings.rs:53, 137, 146-152, 1006, 1037`; `app/settings/{adopt.rs, formatters.rs}` | (b) | cce8a252, 5a00e204, c4e690c6, 1107136e, 5d1dc8ee |
| `app/lsp/settings.rs` (server checks, choose/commit/add/remove) | new file + `view/settings.rs` row rendering | (a) | cce8a252, 5a00e204, c4e690c6, 1107136e |
| `layout/settings.rs` (`Setting::Lsp*`, `ToolLanguages.lsp`, `matches`, `key()`), `layout/settings/{pages.rs, controls.rs}` | `layout/settings.rs:39-42, 46, 58-63, 179-183, 238-244, 352-364, 411-414, 730` (+ `LanguageServices` page) | (b) | cce8a252, 5a00e204, c4e690c6, 1107136e, 5d1dc8ee |
| `view/settings.rs:175, 399, 409, 857`; `view/lsp.rs`; `view/tooltip.rs`; `view/editor/hint/card.rs` | `view/settings.rs`, new `view/lsp.rs`, `view/tooltip.rs`, `view/editor/hint.rs` | (a) | 4e603c95, a2e301e9, e29eed79, 801a5d36, b3deee58, 49cbd0d5, c443fe93, da2439ef |
| `app/snapshot/lsp.rs` | new `app/snapshot/lsp.rs` against the fork's `Winc` harness | (a) | 3656f37d, a44dcadf |
| `winc-config` (`lsp_enabled`, `lsp_auto_start`, `lsp_commands`, `LSP` fields, `lsp_approved`, `lsp_ignored`) | `crates/winc-config/src/{config.rs, config/fields.rs, state.rs, config/tests.rs, state/tests.rs}` | (a) | 269f6720, 77d28e1f, 5a00e204, c4e690c6, 1107136e |
| `winc-editor` (`document/lsp.rs`, `Document.lsp`, `Folds::edit`, `reset_lsp_text`, `tools/shell/lsp.rs`, `winc-lsp` dep) | `crates/winc-editor/src/{document.rs:38-46/427, lib.rs:24-41, editing/folding.rs:636, document/disk.rs, tools/shell/}`, `Cargo.toml:12-17` | (a) | 5e854f5e, dff918a8, 1107136e, 5d1dc8ee, a2e301e9, 5e1e9afa, d966bb1c |
| `winc-i18n` (`lsp.ftl` 51 keys, `settings.ftl` 7, `commands.ftl` 9, `catalog.rs` `FILES`) | `crates/winc-i18n/locales/{en-US,zh-CN}/`, `src/catalog.rs` | (b) | 2500985e, 5e854f5e, bfdf06f1, 45aaf4fd, 664781db, b8c23afe, cce8a252, f0758090, 87d62f2f, 59b0c8ed, 4e603c95, 5a00e204, c4e690c6, cf3d9fc8, 1107136e, 5d1dc8ee, 1774cc9c, c4ac2ba0, 465b1be5, a2e301e9, 9c533a36 |
| `crates/winc-app/Cargo.toml:20`, `crates/winc-editor/Cargo.toml:14` | `crates/winc-app/Cargo.toml:11-23`, `crates/winc-editor/Cargo.toml:12-17` (+ `winc-lsp.workspace = true`) | (a) | 2500985e, 5e854f5e |
