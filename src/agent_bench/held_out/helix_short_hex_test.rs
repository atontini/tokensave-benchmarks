//! Held-out tests for the `helix-short-hex` task, adapted from the tests of
//! Helix commit `e3fd0b17` ("feat(view): shorthand hex color support"). The
//! upstream commit itself fails `theme_colors_ignore_malformed_unicode`.

use helix_view::graphics::Color;
use helix_view::Theme;

#[test]
fn hex_colors_accept_three_digits() {
    assert_eq!(Color::from_hex("#abc"), Some(Color::Rgb(0xaa, 0xbb, 0xcc)));
    assert_eq!(Color::from_hex("#012"), Some(Color::Rgb(0x00, 0x11, 0x22)));
    assert_eq!(Color::from_hex("#F0e"), Some(Color::Rgb(0xff, 0x00, 0xee)));
    assert_eq!(
        Color::from_hex("#01fe3a"),
        Some(Color::Rgb(0x01, 0xfe, 0x3a))
    );
}

#[test]
fn hex_colors_reject_other_forms() {
    for invalid in [
        "", "#", "#a", "#ab", "#abcd", "#abcde", "#abcdefa", "abc", "abcdef", "#ab-", "#g00",
        "#0g0", "#00g", "#abcdeg", "#+12",
    ] {
        assert_eq!(Color::from_hex(invalid), None, "{invalid}");
    }
}

/// The foreground color that a theme gives `ui.text` when it is set to `value`.
fn text_color(value: &str) -> Option<Color> {
    let theme: Theme = toml::from_str(&format!("\"ui.text\" = \"{value}\"")).unwrap();
    theme.get("ui.text").fg
}

#[test]
fn theme_colors_accept_short_forms_and_ignore_alpha() {
    let expected = Some(Color::Rgb(0xaa, 0xbb, 0xcc));
    for value in ["#abc", "#abcd", "#ABC", "#aabbcc", "#aabbcc80"] {
        assert_eq!(text_color(value), expected, "{value}");
    }
    assert_eq!(text_color("42"), Some(Color::Indexed(42)));
    for invalid in [
        "#",
        "#ab",
        "#abcde",
        "#abcdefa",
        "#abcdefabc",
        "#ggg",
        "#gggg",
    ] {
        assert_eq!(text_color(invalid), None, "{invalid}");
    }
}

/// A shorthand form must not slice a string inside a character. `"#abé"` and
/// `"#a€"` are five bytes long, and byte 4 falls inside their last character.
#[test]
fn theme_colors_ignore_malformed_unicode() {
    for invalid in ["#abé", "#a€", "#é", "#aé", "#éé", "#abcdeé"] {
        assert_eq!(text_color(invalid), None, "{invalid}");
    }
}

#[test]
fn themes_resolve_short_colors() {
    let theme: Theme = toml::from_str(
        r##"
"ui.text" = "accent"
"ui.background" = { bg = "#0008" }
"ui.cursor" = { fg = "#fff", bg = "faded" }

[palette]
accent = "#c0e"
faded = "#123a"
"##,
    )
    .unwrap();
    assert_eq!(theme.get("ui.text").fg, Some(Color::Rgb(0xcc, 0x00, 0xee)));
    assert_eq!(theme.get("ui.background").bg, Some(Color::Rgb(0, 0, 0)));
    let cursor = theme.get("ui.cursor");
    assert_eq!(cursor.fg, Some(Color::Rgb(0xff, 0xff, 0xff)));
    assert_eq!(cursor.bg, Some(Color::Rgb(0x11, 0x22, 0x33)));
}
