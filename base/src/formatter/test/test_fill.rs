#![allow(clippy::unwrap_used)]

// IronXL: a fill `*x` gives nothing, as in Excel `TEXT`: the text has no column width to fill.
// A space `_x` gives one space.

use crate::{
    formatter::{
        dates::DateSystem,
        format::{format_number, format_text, format_text_number},
    },
    locale::{get_locale, Locale},
};

fn get_default_locale() -> &'static Locale {
    get_locale("en").unwrap()
}

const ACCOUNTING: &str = "_($* #,##0.00_);_($* (#,##0.00);_($* \"-\"??_)";

// Each case is a value, a code, and the Excel 16.0 text. The cell path and the `TEXT` path give
// the same text.
fn assert_texts(cases: &[(f64, &str, &str)]) {
    let locale = get_default_locale();
    for &(value, code, expected) in cases {
        let cell = format_number(value, code, locale);
        assert_eq!(cell.text, expected, "{value} with {code}");
        assert_eq!(cell.error, None, "{value} with {code}");
        let text = format_text_number(value, code, locale, DateSystem::Date1900);
        assert_eq!(text.text, expected, "TEXT of {value} with {code}");
        assert_eq!(text.error, None, "TEXT of {value} with {code}");
    }
}

#[test]
fn fill_gives_nothing_in_a_number_section() {
    assert_texts(&[
        (5.0, "_($* #,##0.00_)", " $5.00 "),
        (5.0, "_(\"USD\"* #,##0.00_)", " USD5.00 "),
        (5.0, "_([$\u{20ac}]* #,##0.00_)", " \u{20ac}5.00 "),
        (12.0, "*-0", "12"),
        (12.0, "0*-", "12"),
        (12.0, "**0", "12"),
        (1234.5, "* #,##0.00", "1,234.50"),
    ]);
}

#[test]
fn fill_gives_nothing_in_each_section_of_an_accounting_code() {
    assert_texts(&[
        (5.0, ACCOUNTING, " $5.00 "),
        (-5.0, ACCOUNTING, " $(5.00)"),
        (0.0, ACCOUNTING, " $-   "),
    ]);
}

#[test]
fn fill_gives_nothing_in_a_general_and_a_date_section() {
    assert_texts(&[(5.0, "*-General", "5"), (1.0, "*-d", "1")]);
}

#[test]
fn fill_gives_nothing_in_a_text_section() {
    assert_eq!(format_text("ab", "*x@").as_deref(), Some("ab"));
    assert_eq!(format_text("ab", "@*x").as_deref(), Some("ab"));
    assert_eq!(format_text("ab", "0;0;0;**@").as_deref(), Some("ab"));
}

#[test]
fn space_gives_one_space() {
    assert_texts(&[
        (12.0, "0_x", "12 "),
        (12.0, "_x0", " 12"),
        (1.0, "d_x", "1 "),
    ]);
    assert_eq!(format_text("ab", "_x@").as_deref(), Some(" ab"));
}
