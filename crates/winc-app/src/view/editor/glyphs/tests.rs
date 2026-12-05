//! `glyphs` 的测试：空白符在各个选项下是否显示、行首与行尾空白分别从哪一列起止。

use super::*;

#[test]
fn whitespace_follows_the_chosen_mode() {
    use RenderWhitespace::{All, Leading, None, Selection, Trailing};
    // 行首空白两列，单词之间一个空格，行尾一个制表符和一个空格。
    let chars: Vec<char> = "  a b \t ".chars().collect();
    let boundary = |mode| whitespace_boundary(mode, &chars);
    assert_eq!(boundary(Leading), 2);
    assert_eq!(boundary(Trailing), 5);
    assert_eq!(boundary(All), 8);
    assert_eq!(boundary(None), 8);

    let shown = |mode, col, selected| whitespace_shown(mode, col, boundary(mode), || selected);
    assert!(!shown(None, 0, true));
    assert!(shown(Leading, 1, false));
    assert!(!shown(Leading, 3, true));
    assert!(!shown(Trailing, 1, true));
    assert!(shown(Trailing, 5, false));
    assert!(shown(All, 0, false));
    assert!(shown(All, 4, false));
    assert!(shown(Selection, 1, true));
    assert!(!shown(Selection, 1, false));
}

#[test]
fn lines_without_trailing_whitespace_end_at_their_length() {
    assert_eq!(trailing_whitespace(&['a', ' ', 'b']), 3);
    assert_eq!(trailing_whitespace(&[]), 0);
    // 全是空白的行整行都算行尾，也整行都算行首。
    assert_eq!(trailing_whitespace(&[' ', '\t']), 0);
    assert_eq!(
        whitespace_boundary(RenderWhitespace::Leading, &[' ', '\t']),
        2
    );
    // 没有行首空白时行首模式什么都不显示。
    assert_eq!(
        whitespace_boundary(RenderWhitespace::Leading, &['a', ' ']),
        0
    );
}
