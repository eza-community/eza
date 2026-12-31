// SPDX-FileCopyrightText: 2024 Christina Sørensen
// SPDX-License-Identifier: EUPL-1.2
//
// SPDX-FileCopyrightText: 2023-2024 Christina Sørensen, eza contributors
// SPDX-FileCopyrightText: 2014 Benjamin Sago
// SPDX-License-Identifier: MIT
use super::file_name::QuoteStyle;
use nu_ansi_term::{AnsiString as ANSIString, Style};
use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};

pub fn escape(
    string: String,
    bits: &mut Vec<ANSIString<'_>>,
    good: Style,
    bad: Style,
    quote_style: QuoteStyle,
    dim_quotes: bool,
) {
    let bits_starting_length = bits.len();
    let needs_quotes = string.contains(' ') || string.contains('\'');
    // The quotes are added by eza, not part of the name, so dim them to
    // make that visible at a glance. Only do so when colours are enabled:
    // a plain theme would otherwise gain ANSI codes it should not emit.
    let quote_paint_style = if dim_quotes { good.dimmed() } else { good };
    let quote_bit = quote_paint_style.paint(if string.contains('\'') { "\"" } else { "\'" });

    if string
        .chars()
        .all(|c| c >= 0x20 as char && c != 0x7f as char)
    {
        bits.push(good.paint(string));
    } else {
        for c in string.chars() {
            // The `escape_default` method on `char` is *almost* what we want here, but
            // it still escapes non-ASCII UTF-8 characters, which are still printable.

            // TODO: This allocates way too much,
            // hence the `all` check above.
            if c >= 0x20 as char && c != 0x7f as char {
                bits.push(good.paint(c.to_string()));
            } else {
                bits.push(bad.paint(c.escape_default().to_string()));
            }
        }
    }

    if quote_style != QuoteStyle::NoQuotes && needs_quotes {
        bits.insert(bits_starting_length, quote_bit.clone());
        bits.push(quote_bit);
    }
}

const HYPERLINK_ESCAPE_CHARS: &AsciiSet = &CONTROLS.add(b' ');
const HYPERLINK_OPENING_START: &str = "\x1B]8;;";
const HYPERLINK_OPENING_END: &str = "\x1B\x5C";
// Combination of both above tags
pub const HYPERLINK_CLOSING: &str = "\x1B]8;;\x1B\x5C";

pub fn get_hyperlink_start_tag(abs_path: &str) -> String {
    let abs_path = utf8_percent_encode(abs_path, HYPERLINK_ESCAPE_CHARS).to_string();

    // On Windows, `std::fs::canonicalize` adds the Win32 File prefix, which we need to remove
    #[cfg(target_os = "windows")]
    let abs_path = abs_path.strip_prefix("\\\\?\\").unwrap_or(&abs_path);

    format!("{HYPERLINK_OPENING_START}file://{abs_path}{HYPERLINK_OPENING_END}")
}

#[cfg(test)]
mod test {
    use super::*;
    use nu_ansi_term::AnsiStrings;
    use nu_ansi_term::Color::Blue;

    fn escaped(name: &str, good: Style, dim_quotes: bool) -> String {
        let mut bits = Vec::new();
        escape(
            name.to_string(),
            &mut bits,
            good,
            Style::default(),
            QuoteStyle::QuoteSpaces,
            dim_quotes,
        );
        AnsiStrings(&bits).to_string()
    }

    #[test]
    fn quotes_are_dimmed_when_colours_enabled() {
        // Normal files use the default style even with colours on, so the
        // quotes should still come out dimmed.
        assert_eq!(
            escaped("file name", Style::default(), true),
            "\u{1b}[2m'\u{1b}[0mfile name\u{1b}[2m'\u{1b}[0m"
        );
        // A coloured name keeps its colour; only the quotes get dimmed
        // on top of it.
        assert_eq!(
            escaped("dir name", Blue.bold(), true),
            "\u{1b}[1;2;34m'\u{1b}[0m\u{1b}[1;34mdir name\u{1b}[2m'\u{1b}[0m"
        );
    }

    #[test]
    fn quotes_are_plain_when_colours_disabled() {
        assert_eq!(escaped("file name", Style::default(), false), "'file name'");
    }

    #[test]
    fn double_quotes_are_dimmed_too() {
        assert_eq!(
            escaped("it's here", Style::default(), true),
            "\u{1b}[2m\"\u{1b}[0mit's here\u{1b}[2m\"\u{1b}[0m"
        );
    }

    #[test]
    fn hyperlink_start_tag_escape_spaces() {
        assert_eq!(
            get_hyperlink_start_tag("/folder name/file name").to_string(),
            format!(
                "{HYPERLINK_OPENING_START}file:///folder%20name/file%20name{HYPERLINK_OPENING_END}"
            ),
        );
    }
}
