#![allow(clippy::unwrap_used)]

use crate::{
    formatter::format::format_number,
    locale::{get_locale, Locale},
};

fn get_default_locale() -> &'static Locale {
    get_locale("en").unwrap()
}

// IronXL: each case is a value, a code, and the text that Excel 16.0 shows.
fn assert_texts(cases: &[(f64, &str, &str)]) {
    let locale = get_default_locale();
    for (value, code, expected) in cases {
        let formatted = format_number(*value, code, locale);
        assert_eq!(&formatted.text, expected, "{value} with {code}");
        assert_eq!(formatted.error, None, "{value} with {code}");
    }
}

// IronXL: a `%` in a scientific section is text at its place and does not scale the value.

#[test]
fn percent_after_the_exponent_does_not_scale_the_value() {
    assert_texts(&[
        (1234.0, "0.00E+00%", "1.23E+03%"),
        (0.5, "0.00E+00%", "5.00E-01%"),
        (0.0123, "0.00E+00%", "1.23E-02%"),
        (-1234.0, "0.00E+00%", "-1.23E+03%"),
        (0.0, "0.00E+00%", "0.00E+00%"),
    ]);
}

#[test]
fn percent_of_the_largest_double_in_a_scientific_section_shows_no_inf() {
    assert_texts(&[
        (f64::MAX, "0.00E+00%", "1.80E+308%"),
        (-f64::MAX, "0.00E+00%", "-1.80E+308%"),
        (f64::MAX, "0.00E+00%%", "1.80E+308%%"),
    ]);
}

#[test]
fn percent_before_the_exponent_does_not_scale_the_value() {
    assert_texts(&[
        (0.5, "0%E+0", "5%E-1"),
        (0.0123, "0%E+0", "1%E-2"),
        (-1234.0, "0%E+0", "-1%E+3"),
    ]);
}

#[test]
fn percent_in_an_engineering_section_does_not_scale_the_value() {
    assert_texts(&[
        (0.5, "##0.0E+0%", "500.0E-3%"),
        (0.0123, "##0.0E+0%", "12.3E-3%"),
        (1.0, "##0.0E+0%", "1.0E+0%"),
        (-1234.0, "##0.0E+0%", "-1.2E+3%"),
    ]);
}

#[test]
fn zero_in_an_engineering_section_shows_each_whole_placeholder() {
    assert_texts(&[
        (0.0, "##0.0E+0%", "000.0E+0%"),
        (0.0, "##0.0E+0", "000.0E+0"),
        (0.0, "#0.0E+0", "00.0E+0"),
        (0.0, "0.0E+0", "0.0E+0"),
        (12345.0, "##0.0E+0", "12.3E+3"),
    ]);
}

#[test]
fn zero_in_a_scientific_section_shows_zero_for_each_hash_and_question_mark() {
    assert_texts(&[
        (0.0, "#.0E+0", "0.0E+0"),
        (0.0, "#E+0", "0E+0"),
        (0.0, "??0.0E+0", "000.0E+0"),
        (0.0, "#,##0.0E+0", "0,000.0E+0"),
        (0.0, "##0E+0", "000E+0"),
        (0.0, "###.##E+00", "000.E+00"),
        (0.0, "##E+0", "00E+0"),
        (-0.0, "##0.0E+0", "000.0E+0"),
        (0.0, "\"x\"##0.0E+0", "x000.0E+0"),
        (0.0, "0.00E+00", "0.00E+00"),
        (1.0, "##0.0E+0", "1.0E+0"),
        (1234.0, "##0.0E+0", "1.2E+3"),
        (0.0000001, "##0.0E+0", "100.0E-9"),
    ]);
}

#[test]
fn zero_padding_with_no_whole_digit_keeps_the_thousands_separator() {
    assert_texts(&[
        (0.0, "0,000.0", "0,000.0"),
        (0.0, "#,##0", "0"),
        (0.0, "#,#00", "00"),
        (1234.0, "#,##0", "1,234"),
        (123.0, "#,##0.0", "123.0"),
    ]);
}

#[test]
fn percent_in_a_section_with_no_exponent_still_scales_the_value() {
    assert_texts(&[
        (0.5, "0.0%", "50.0%"),
        (0.125, "0%", "13%"),
        (0.125, "0.00%", "12.50%"),
    ]);
}
