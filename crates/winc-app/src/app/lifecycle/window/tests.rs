//! 项目交接窗口状态的测试。

use super::*;
use winc_config::WindowFrame;

fn app() -> App {
    App::for_test(Editor::default(), Config::default())
}

#[test]
fn shell_handoff_preserves_frame_controls_modifiers_and_clears_preedit() {
    let mut first = app();
    let frame = WindowFrame {
        position: Some((321.0, 123.0)),
        width: 1010.0,
        height: 720.0,
        scale: 1.5,
        maximized: false,
    };
    first.window.frame = Some(frame);
    first.window.controls = true;
    first.pointer.modifiers = ModifiersState::SHIFT | ModifiersState::ALT;
    first.pointer.option_side = (false, true);
    first.pointer.mouse = (30.0, 40.0);
    first.pointer.cursor_inside = true;
    first.pointer.cursor_icon = CursorIcon::Text;
    first.ime.preedit = "组合".into();
    first.ime.field_preedit = "输入".into();

    let state = first.take_window_state();
    assert!(!first.window.focused);
    assert!(!first.pointer.cursor_inside);
    assert!(first.ime.preedit.is_empty() && first.ime.field_preedit.is_empty());

    let mut second = app();
    second.ime.preedit = "旧组字".into();
    second.ime.field_preedit = "旧输入".into();
    second.put_window_state(state, true);
    assert_eq!(second.window.frame, Some(frame));
    assert!(second.window.controls);
    assert_eq!(
        second.pointer.modifiers,
        ModifiersState::SHIFT | ModifiersState::ALT
    );
    assert_eq!(second.pointer.option_side, (false, true));
    assert_eq!(second.pointer.mouse, (30.0, 40.0));
    assert!(second.pointer.cursor_inside && second.window.focused);
    assert_eq!(second.pointer.cursor_icon, CursorIcon::Text);
    assert!(second.ime.preedit.is_empty() && second.ime.field_preedit.is_empty());

    second.pointer.modifiers = ModifiersState::empty();
    second.pointer.option_side = (false, false);
    let state = second.take_window_state();
    first.put_window_state(state, false);
    assert_eq!(first.window.frame, Some(frame));
    assert_eq!(first.pointer.modifiers, ModifiersState::empty());
    assert_eq!(first.pointer.option_side, (false, false));
    assert!(!first.window.focused);
}

#[test]
fn shell_handoff_applies_current_appearance_to_the_configured_named_theme() {
    let mut first = app();
    let mut second = app();
    // 每次新建的主题表各自持有调色板：按名字取第二个主题，断言时与项目自己的主题表比较。
    let themes = crate::theme::Themes::built_in();
    let light = &themes.list(false)[1];
    let dark = &themes.list(true)[1];
    second.config.light_theme = Some(light.id.to_string());
    second.config.dark_theme = Some(dark.id.to_string());
    second.config.theme = Some(ThemeChoice::Auto);
    second.theme_choice = ThemeChoice::Auto;

    first.set_theme(Theme::Light);
    second.put_window_state(first.take_window_state(), true);
    assert!(std::ptr::eq(
        second.palette.as_ref(),
        second.themes.list(false)[1].palette.as_ref()
    ));
    assert_eq!(second.theme_choice, ThemeChoice::Auto);
    assert_eq!(
        second.config.light_theme.as_deref(),
        Some(light.id.as_ref())
    );

    // 系统切换外观后，重新接上窗口的项目使用当前外观和各自的主题配置。
    second.set_theme(Theme::Dark);
    let state = second.take_window_state();
    first.put_window_state(state, true);
    second.put_window_state(first.take_window_state(), true);
    assert!(std::ptr::eq(
        second.palette.as_ref(),
        second.themes.list(true)[1].palette.as_ref()
    ));
    assert_eq!(second.theme_choice, ThemeChoice::Auto);
    assert_eq!(second.config.dark_theme.as_deref(), Some(dark.id.as_ref()));

    first.theme_choice = ThemeChoice::Dark;
    first.set_theme(Theme::Dark);
    second.config.theme = Some(ThemeChoice::Light);
    second.theme_choice = ThemeChoice::Light;
    second.put_window_state(first.take_window_state(), true);
    assert!(std::ptr::eq(
        second.palette.as_ref(),
        second.themes.list(false)[1].palette.as_ref()
    ));
    assert_eq!(second.theme_choice, ThemeChoice::Light);
    assert_eq!(second.config.theme, Some(ThemeChoice::Light));

    first.theme_choice = ThemeChoice::Light;
    first.set_theme(Theme::Light);
    second.config.theme = Some(ThemeChoice::Dark);
    second.theme_choice = ThemeChoice::Dark;
    second.put_window_state(first.take_window_state(), true);
    assert!(std::ptr::eq(
        second.palette.as_ref(),
        second.themes.list(true)[1].palette.as_ref()
    ));
    assert_eq!(second.theme_choice, ThemeChoice::Dark);
}
