#![allow(clippy::unwrap_used)]

// IronXL: a currency tag, `[$<symbol>]` or `[$<symbol>-<locale>]`, keeps its whole symbol, and
// the symbol shows in its place in the section, as Excel shows it.

use crate::{
    formatter::{
        format::{format_number, format_text},
        lexer::{Lexer, Token},
    },
    locale::{get_locale, Locale},
};

fn get_default_locale() -> &'static Locale {
    get_locale("en").unwrap()
}

// Each case is a value, a code, and the text that Excel shows.
fn assert_texts(cases: &[(f64, &str, &str)]) {
    let locale = get_default_locale();
    for &(value, code, expected) in cases {
        let formatted = format_number(value, code, locale);
        assert_eq!(formatted.text, expected, "{value} with {code}");
        assert_eq!(formatted.error, None, "{value} with {code}");
    }
}

#[test]
fn lexer_reads_the_whole_symbol_of_a_currency_tag() {
    let cases = [
        ("[$USD]", "USD"),
        ("[$USD-409]", "USD"),
        ("[$US$-409]", "US$"),
        ("[$\u{20ac}]", "\u{20ac}"),
        ("[$\u{20ac}-fr-FR]", "\u{20ac}"),
        ("[$CHF ]", "CHF "),
    ];
    for (code, symbol) in cases {
        let mut lexer = Lexer::new(code);
        assert_eq!(
            lexer.next_token(),
            Token::Currency(symbol.to_string()),
            "{code}"
        );
        assert_eq!(lexer.next_token(), Token::EOF, "{code}");
    }
}

#[test]
fn lexer_refuses_a_currency_tag_without_a_symbol_or_without_the_bracket() {
    for code in ["[$USD", "[$USD-409", "[$]", "[$-409]", "[$"] {
        let mut lexer = Lexer::new(code);
        assert_eq!(lexer.next_token(), Token::ILLEGAL, "{code}");
    }
}

#[test]
fn a_symbol_of_more_than_one_character_shows_before_the_number() {
    assert_texts(&[
        (5.0, "[$USD] 0", "USD 5"),
        (-5.0, "[$USD] 0", "-USD 5"),
        (1234.5, "[$USD-409] #,##0.00", "USD 1,234.50"),
        (5.0, "[$US$-409]0", "US$5"),
        (-5.0, "[$US$-409]0;([$US$-409]0)", "(US$5)"),
    ]);
}

#[test]
fn a_symbol_after_the_number_shows_after_the_number() {
    assert_texts(&[
        (1234.5, "#,##0.00 [$\u{20ac}-1]", "1,234.50 \u{20ac}"),
        (-1234.5, "#,##0.00 [$\u{20ac}-1]", "-1,234.50 \u{20ac}"),
        (5.0, "0 [$USD]", "5 USD"),
        (5.0, "0[$USD]0", "0USD5"),
    ]);
}

#[test]
fn a_symbol_of_one_character_keeps_its_text() {
    assert_texts(&[
        (5.0, "[$\u{20ac}] 0", "\u{20ac} 5"),
        (-5.0, "[$\u{20ac}] 0", "-\u{20ac} 5"),
        (1234.5678, "[$\u{20ac}-409]0.00", "\u{20ac}1234.57"),
        (1234.25, "[$$-409]0.00", "$1234.25"),
        (
            1234.5,
            "[$$-en-US]#,##0.00_);[Red]([$$-en-US]#,##0.00)",
            "$1,234.50 ",
        ),
    ]);
}

#[test]
fn a_symbol_shows_in_its_place_in_a_general_section() {
    assert_texts(&[
        (5.0, "[$USD-409]General", "USD5"),
        (5.0, "[$\u{20ac}]\"x\"General", "\u{20ac}x5"),
        (5.0, "General [$USD]", "5 USD"),
    ]);
}

#[test]
fn a_symbol_shows_in_its_place_in_a_date_section() {
    assert_texts(&[
        (45000.0, "[$\u{20ac}]dd", "\u{20ac}15"),
        (45000.0, "dd [$USD-409]", "15 USD"),
    ]);
}

#[test]
fn a_symbol_shows_in_its_place_in_a_text_section() {
    assert_eq!(
        format_text("abc", "[$\u{20ac}]@"),
        Some("\u{20ac}abc".to_string())
    );
    assert_eq!(format_text("abc", "[$USD]@"), Some("USDabc".to_string()));
    assert_eq!(format_text("abc", "@ [$USD]"), Some("abc USD".to_string()));
}

#[test]
fn a_currency_tag_without_the_bracket_is_an_error() {
    let locale = get_default_locale();
    for code in ["[$USD", "[$USD 0", "[$] 0"] {
        let formatted = format_number(5.0, code, locale);
        assert!(formatted.error.is_some(), "{code}");
    }
}
