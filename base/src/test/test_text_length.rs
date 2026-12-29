#![allow(clippy::unwrap_used)]

// IronXL: TEXT gives #VALUE! when its text has more than 255 UTF-16 code units, as Excel 16.0
// does, for a number and for a text. A text of 255 or fewer code units does not change. The
// display text of a cell (`format_number`) keeps the whole text.

use crate::{formatter::format::format_number, locale::get_locale, test::util::new_empty_model};

fn assert_results(cases: &[(&str, &str)]) {
    let mut model = new_empty_model();
    for (index, (formula, _)) in cases.iter().enumerate() {
        model._set(&format!("A{}", index + 1), formula);
    }
    model.evaluate();
    for (index, (formula, expected)) in cases.iter().enumerate() {
        assert_eq!(
            model._get_text(&format!("A{}", index + 1)),
            *expected,
            "{formula}"
        );
    }
}

fn one_then_zeros(zeros: usize) -> String {
    format!("1{}", "0".repeat(zeros))
}

#[test]
fn text_of_255_code_units_or_fewer_gives_the_text() {
    let digits_251 = one_then_zeros(250);
    let digits_255 = one_then_zeros(254);
    let percent_254 = format!("{}%", one_then_zeros(252));
    let percent_255 = format!("{}%", one_then_zeros(253));
    assert_eq!(digits_255.len(), 255);
    assert_eq!(percent_254.len(), 254);
    assert_eq!(percent_255.len(), 255);
    assert_results(&[
        ("=TEXT(1E+250,\"0\")", &digits_251),
        ("=TEXT(1E+254,\"0\")", &digits_255),
        ("=TEXT(1E+250,\"0%\")", &percent_254),
        ("=TEXT(1E+251,\"0%\")", &percent_255),
        ("=TEXT(0.125,\"0%\")", "13%"),
    ]);
}

#[test]
fn text_of_more_than_255_code_units_gives_value_error() {
    assert_results(&[
        ("=TEXT(1E+255,\"0\")", "#VALUE!"),
        ("=TEXT(1E+252,\"0%\")", "#VALUE!"),
        ("=TEXT(1E+300,\"0\")", "#VALUE!"),
        ("=TEXT(1E+300,\"0,\")", "#VALUE!"),
        ("=TEXT(1.7976931348623157E+308,\"0\")", "#VALUE!"),
        ("=TEXT(1.7976931348623157E+308,\"0%\")", "#VALUE!"),
        ("=TEXT(1E+307,\"#,##0%\")", "#VALUE!"),
    ]);
}

#[test]
fn the_sign_counts_in_the_length() {
    let negative_255 = format!("-{}", one_then_zeros(253));
    assert_eq!(negative_255.len(), 255);
    assert_results(&[
        ("=TEXT(-1E+253,\"0\")", &negative_255),
        ("=TEXT(-1E+254,\"0\")", "#VALUE!"),
    ]);
}

#[test]
fn a_text_that_reads_as_a_number_uses_the_same_rule() {
    assert_results(&[
        ("=TEXT(\"1E+300\",\"0\")", "#VALUE!"),
        ("=TEXT(\"1E+254\",\"0\")", &one_then_zeros(254)),
    ]);
}

#[test]
fn each_item_of_an_array_uses_the_same_rule() {
    assert_results(&[
        (
            "=INDEX(TEXT({1E+254,1E+255},\"0\"),1,1)",
            &one_then_zeros(254),
        ),
        ("=INDEX(TEXT({1E+254,1E+255},\"0\"),1,2)", "#VALUE!"),
        ("=INDEX(TEXT({\"1E+300\",0.125},\"0%\"),1,1)", "#VALUE!"),
        ("=INDEX(TEXT({\"1E+300\",0.125},\"0%\"),1,2)", "13%"),
    ]);
}

#[test]
fn the_display_text_keeps_the_whole_text() {
    let locale = get_locale("en").unwrap();
    assert_eq!(format_number(1E+300, "0", locale).text, one_then_zeros(300));
    assert_eq!(
        format_number(1.7976931348623157E+308, "0%", locale)
            .text
            .len(),
        312
    );
}

#[test]
fn a_text_value_uses_the_same_rule() {
    let a_255 = "a".repeat(255);
    let a_245_x_10 = format!("{}{}", "a".repeat(245), "x".repeat(10));
    assert_results(&[
        ("=TEXT(REPT(\"a\",255),\"@\")", &a_255),
        ("=TEXT(REPT(\"a\",256),\"@\")", "#VALUE!"),
        (
            "=TEXT(REPT(\"a\",245),\"@\"\"xxxxxxxxxx\"\"\")",
            &a_245_x_10,
        ),
        ("=TEXT(REPT(\"a\",250),\"@\"\"xxxxxxxxxx\"\"\")", "#VALUE!"),
        ("=TEXT(REPT(\"a\",256),\"0\")", "#VALUE!"),
        ("=TEXT(\"abc\",\"@\"\"x\"\"\")", "abcx"),
    ]);
}

#[test]
fn each_text_item_of_an_array_uses_the_same_rule() {
    assert_results(&[
        (
            "=INDEX(TEXT(CHOOSE({1,2},REPT(\"a\",255),REPT(\"a\",256)),\"@\"),1,1)",
            &"a".repeat(255),
        ),
        (
            "=INDEX(TEXT(CHOOSE({1,2},REPT(\"a\",255),REPT(\"a\",256)),\"@\"),1,2)",
            "#VALUE!",
        ),
    ]);
}
