//! 项目交接和隐藏窗口时的终端焦点状态。

use super::*;

#[test]
fn handoff_and_hiding_clear_terminal_focus_without_removing_tabs() {
    let mut app = App::for_test(
        winc_editor::Editor::default(),
        winc_config::Config::default(),
    );
    app.terminal.tabs.push(TermTab::new(1, Size::default()));
    app.set_terminal_open(true);
    app.terminal.focus_sent = true;
    app.window.focused = true;

    let state = app.take_window_state();
    assert!(!app.terminal.focus_sent && !app.window.focused);
    assert_eq!(app.terminal.tabs.len(), 1);

    app.put_window_state(state, false);
    #[cfg(target_os = "macos")]
    {
        // macOS 上关闭窗口只是隐藏它：终端同样失去焦点，标签保留。
        app.terminal.focus_sent = true;
        app.window.focused = true;
        app.hide_window();
        assert!(!app.terminal.focus_sent && !app.window.focused);
    }
    assert_eq!(app.terminal.tabs.len(), 1);
}
