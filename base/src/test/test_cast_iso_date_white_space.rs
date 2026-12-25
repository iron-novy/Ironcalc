#![allow(clippy::unwrap_used)]

//! IronXL: the text-to-number cast of an operator or a number argument refuses an ISO date text
//! `yyyy-mm-dd` with white space before or after it, as Excel does. `VALUE` still reads it.

use crate::test::util::new_empty_model;

/// Evaluates each formula in its own cell of one model, and compares the text of its result.
fn assert_results(cases: &[(&str, &str)]) {
    let mut model = new_empty_model();
    // A text cell, as an xlsx file keeps it.
    model._set("Z1", "' 2024-01-10 ");
    for (row, (formula, _)) in cases.iter().enumerate() {
        model._set(&format!("A{}", row + 1), formula);
    }
    model.evaluate();
    assert_eq!(model._get_text("Z1"), " 2024-01-10 ");
    for (row, (formula, expected)) in cases.iter().enumerate() {
        assert_eq!(
            model._get_text(&format!("A{}", row + 1)),
            *expected,
            "{formula}"
        );
    }
}

#[test]
fn iso_date_text_with_outer_white_space_gives_value_error() {
    assert_results(&[
        ("=INT(\" 2024-01-10 \")", "#VALUE!"),
        ("=TRUNC(\" 2024-01-10 \")", "#VALUE!"),
        ("=MROUND(\" 2024-01-10 \",5)", "#VALUE!"),
        ("=SIGN(\" 2024-01-10 \")", "#VALUE!"),
        ("=GCD(\" 2024-01-10 \",3)", "#VALUE!"),
        ("=FLOOR(\" 2024-01-10 \",1)", "#VALUE!"),
        ("=SIN(\" 2024-01-10 \")", "#VALUE!"),
        ("=\" 2024-01-10 \"+0", "#VALUE!"),
        ("=INT(\" 2024-01-10\")", "#VALUE!"),
        ("=INT(\"2024-01-10 \")", "#VALUE!"),
        ("=INT(Z1)", "#VALUE!"),
        ("=CEILING(\" 2024-01-10 \",HELLO)", "#VALUE!"),
    ]);
}

#[test]
fn other_texts_keep_their_cast() {
    assert_results(&[
        ("=INT(\"2024-01-10\")", "45301"),
        ("=INT(\" 10 \")", "10"),
        ("=\" 1/2/2020 \"+0", "43832"),
        ("=VALUE(\" 2020-01-02 \")", "43832"),
        ("=VALUE(\" 1/2/2020 \")", "43832"),
        ("=VALUE(\" 1/2/2020 12:00 \")", "43832.5"),
        ("=VALUE(Z1)", "45301"),
        ("=\" 2020-01-02 12:00 \"+0", "43832.5"),
    ]);
}

#[test]
fn text_of_an_iso_date_text_with_outer_white_space_keeps_the_text() {
    // TEXT formats only a text that the cast reads as a number; other text stays unchanged.
    assert_results(&[
        ("=TEXT(\" 2024-01-10 \",\"0\")", " 2024-01-10 "),
        ("=TEXT(\" 2024-01-10\",\"0\")", " 2024-01-10"),
        ("=TEXT(\"2024-01-10 \",\"yyyy-mm-dd\")", "2024-01-10 "),
        ("=TEXT(Z1,\"0\")", " 2024-01-10 "),
        ("=INDEX(TEXT({\" 2024-01-10 \"},\"0\"),1,1)", " 2024-01-10 "),
        ("=TEXT(\"2024-01-10\",\"0\")", "45301"),
        ("=TEXT(\" 1/2/2020 \",\"0\")", "43832"),
        ("=TEXT(VALUE(\" 2024-01-10 \"),\"0\")", "45301"),
    ]);
}
