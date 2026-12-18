//! Display of JSON text with keys, strings, numbers and literals in their own colors.

use egui_winit::egui::text::{LayoutJob, LayoutSection};
use egui_winit::egui::{
    Align, Color32, FontSelection, TextFormat, TextStyle, TextWrapMode, Ui, WidgetText,
};
use std::ops::Range;

use super::Theme;

/// What a run of JSON text holds.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// Punctuation and whitespace.
    Plain,
    Key,
    String,
    Number,
    /// `true`, `false` or `null`.
    Literal,
}

/// Show JSON `text` in a monospaced font, colored by the theme. Long lines wrap.
pub fn json_view(ui: &mut Ui, theme: &Theme, text: &str) {
    let galley = WidgetText::from(colorized(ui, theme, text)).into_galley(
        ui,
        Some(TextWrapMode::Wrap),
        ui.available_width(),
        FontSelection::Default,
    );
    ui.add(egui_winit::egui::Label::new(galley).selectable(true));
}

/// Give every run of `text` the color of its kind.
fn colorized(ui: &Ui, theme: &Theme, text: &str) -> LayoutJob {
    // The theme's format for monospaced text, in the regular text color.
    let empty = WidgetText::from("").into_layout_job(
        ui.style(),
        FontSelection::Style(TextStyle::Monospace),
        Align::LEFT,
    );
    let mut plain = empty.sections[0].format.clone();
    plain.color = ui.visuals().text_color();
    let colored = |color: Color32| TextFormat {
        color,
        ..plain.clone()
    };
    let key = colored(theme.accent_color());
    let string = colored(theme.accent_complementary_color());
    let number = colored(theme.notice_marker_text_color());
    let literal = colored(theme.warning_marker_text_color());

    layout_job(text, |kind| match kind {
        Kind::Plain => plain.clone(),
        Kind::Key => key.clone(),
        Kind::String => string.clone(),
        Kind::Number => number.clone(),
        Kind::Literal => literal.clone(),
    })
}

/// The JSON text as a layout job, with one section per run in the format of its kind.
fn layout_job(text: &str, format_of: impl Fn(Kind) -> TextFormat) -> LayoutJob {
    let mut job = LayoutJob {
        text: text.to_owned(),
        ..Default::default()
    };
    for (byte_range, kind) in runs(text) {
        job.sections.push(LayoutSection {
            leading_space: 0.0,
            byte_range: byte_range.start.into()..byte_range.end.into(),
            wrap_indent: 0.0,
            format: format_of(kind),
        });
    }
    job
}

/// Split `text` into runs of one kind each. The runs cover the whole text, one after the
/// other, and each starts and ends between characters. Text that is not understood counts
/// as plain, so incomplete JSON is shown as it is.
fn runs(text: &str) -> Vec<(Range<usize>, Kind)> {
    let bytes = text.as_bytes();
    let mut runs: Vec<(Range<usize>, Kind)> = Vec::new();
    let mut added_up_to = 0; // start of the part that is not in a run yet
    let mut i = 0;
    while i < bytes.len() {
        let start = i;
        // where the run ends, and its kind
        let (end, kind) = match bytes[i] {
            b'"' => {
                i += 1;
                while i < bytes.len() {
                    match bytes[i] {
                        // an escaped character: skip the two bytes of the escape, then
                        // the rest of a multi-byte character
                        b'\\' => {
                            i += 2;
                            while i < bytes.len() && bytes[i] & 0xC0 == 0x80 {
                                i += 1;
                            }
                        }
                        b'"' => {
                            i += 1;
                            break;
                        }
                        _ => i += 1,
                    }
                }
                i = i.min(bytes.len());
                // a string followed by a colon is a key
                let kind = if text[i..].trim_start().starts_with(':') {
                    Kind::Key
                } else {
                    Kind::String
                };
                (i, kind)
            }
            b'0'..=b'9' | b'-' => {
                while i < bytes.len()
                    && matches!(bytes[i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
                {
                    i += 1;
                }
                (i, Kind::Number)
            }
            b'a'..=b'z' => {
                while i < bytes.len() && bytes[i].is_ascii_alphanumeric() {
                    i += 1;
                }
                (i, Kind::Literal)
            }
            // punctuation and whitespace stay as they are
            _ => {
                i += 1;
                continue;
            }
        };
        i = end;
        if added_up_to < start {
            runs.push((added_up_to..start, Kind::Plain));
        }
        runs.push((start..i, kind));
        added_up_to = i;
    }
    if added_up_to < bytes.len() || runs.is_empty() {
        runs.push((added_up_to..bytes.len(), Kind::Plain));
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_winit::egui::Style;
    use std::sync::Arc;

    fn kinds(text: &str) -> Vec<(&str, Kind)> {
        runs(text)
            .into_iter()
            .map(|(range, kind)| (&text[range], kind))
            .collect()
    }

    #[test]
    fn json_is_split_by_kind() {
        let text = r#"{"a":"x\"","b":[1,-2.5e3,true,null],"c":"é😀"}"#;
        assert_eq!(
            kinds(text),
            vec![
                ("{", Kind::Plain),
                ("\"a\"", Kind::Key),
                (":", Kind::Plain),
                ("\"x\\\"\"", Kind::String),
                (",", Kind::Plain),
                ("\"b\"", Kind::Key),
                (":[", Kind::Plain),
                ("1", Kind::Number),
                (",", Kind::Plain),
                ("-2.5e3", Kind::Number),
                (",", Kind::Plain),
                ("true", Kind::Literal),
                (",", Kind::Plain),
                ("null", Kind::Literal),
                ("],", Kind::Plain),
                ("\"c\"", Kind::Key),
                (":", Kind::Plain),
                ("\"é😀\"", Kind::String),
                ("}", Kind::Plain),
            ]
        );
    }

    #[test]
    fn a_key_is_known_by_the_colon_that_follows_it() {
        assert_eq!(
            kinds(r#" "key" : "value" "#),
            vec![
                (" ", Kind::Plain),
                ("\"key\"", Kind::Key),
                (" : ", Kind::Plain),
                ("\"value\"", Kind::String),
                (" ", Kind::Plain),
            ]
        );
    }

    #[test]
    fn the_job_carries_the_text_and_one_section_per_run() {
        let style = Arc::new(Style::default());
        let empty =
            WidgetText::from("").into_layout_job(&style, FontSelection::Default, Align::LEFT);
        let format = empty.sections[0].format.clone();
        let text = r#"{"a": 1}"#;
        let job = layout_job(text, |_| format.clone());
        assert_eq!(job.text, text);
        let ranges: Vec<Range<usize>> = job
            .sections
            .iter()
            .map(|s| s.byte_range.start.into()..s.byte_range.end.into())
            .collect();
        assert_eq!(ranges, vec![0..1, 1..4, 4..6, 6..7, 7..8]);
        for range in &ranges {
            assert!(text.is_char_boundary(range.start));
            assert!(text.is_char_boundary(range.end));
        }
    }

    #[test]
    fn runs_cover_the_text_and_end_between_characters() {
        for text in ["", "plain", "b\"é", "\"open", "{\"a\": tru", "12\u{1F600}"] {
            let mut next = 0;
            for (range, _) in runs(text) {
                assert_eq!(range.start, next);
                assert!(text.is_char_boundary(range.start));
                assert!(text.is_char_boundary(range.end));
                next = range.end;
            }
            assert_eq!(next, text.len());
        }
    }
}
