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
) {
    let bits_starting_length = bits.len();
    let has_single_quote = string.contains('\'');
    let has_double_quote = string.contains('"');
    // A name that contains both quote characters cannot be wrapped in either
    // delimiter unchanged: `"julia's "file".txt"` is not a valid shell word.
    // GNU ls prints that name as `'julia'\''s "file".txt'`. Do the same, and
    // only when quotes are actually being added (`--no-quotes` shows the raw
    // name).
    // <https://github.com/eza-community/eza/issues/1482>
    let shell_escape_single_quotes =
        quote_style != QuoteStyle::NoQuotes && has_single_quote && has_double_quote;
    let string = if shell_escape_single_quotes {
        string.replace('\'', "'\\''")
    } else {
        string
    };
    let needs_quotes = string.contains(' ') || has_single_quote;
    let quote_bit = good.paint(if has_single_quote && !has_double_quote {
        "\""
    } else {
        "'"
    });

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

    fn rendered(name: &str, quote_style: QuoteStyle) -> String {
        let mut bits = Vec::new();
        escape(
            name.to_owned(),
            &mut bits,
            Style::default(),
            Style::default(),
            quote_style,
        );
        bits.iter().map(ANSIString::as_str).collect()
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

    #[test]
    fn quotes_spaces_in_single_quotes() {
        assert_eq!(
            rendered("file name", QuoteStyle::QuoteSpaces),
            "'file name'"
        );
    }

    #[test]
    fn quotes_single_quote_in_double_quotes() {
        assert_eq!(
            rendered("julia's file", QuoteStyle::QuoteSpaces),
            "\"julia's file\""
        );
    }

    #[test]
    fn leaves_double_quotes_inside_single_quotes() {
        assert_eq!(
            rendered("say \"hi\" there", QuoteStyle::QuoteSpaces),
            "'say \"hi\" there'"
        );
    }

    /// A name containing both quote characters must stay a valid shell word.
    /// GNU ls prints this as `'julia'\''s "file".txt'`.
    /// <https://github.com/eza-community/eza/issues/1482>
    #[test]
    fn shell_escapes_names_with_both_quote_characters() {
        assert_eq!(
            rendered("julia's \"file\".txt", QuoteStyle::QuoteSpaces),
            "'julia'\\''s \"file\".txt'"
        );
    }

    #[test]
    fn shell_escapes_both_quotes_around_control_characters() {
        assert_eq!(
            rendered("a'\n\"b", QuoteStyle::QuoteSpaces),
            "'a'\\''\\n\"b'"
        );
    }

    #[test]
    fn no_quotes_does_not_rewrite_mixed_quotes() {
        assert_eq!(
            rendered("julia's \"file\".txt", QuoteStyle::NoQuotes),
            "julia's \"file\".txt"
        );
    }
}
