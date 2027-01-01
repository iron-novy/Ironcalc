#![allow(clippy::unwrap_used)]

// IronXL: TEXT gives nothing for a fill `*x`, as Excel 16.0 does: TEXT(5,"_($* #,##0.00_)") gives
// " $5.00 ". A space `_x` gives one space.

use crate::test::util::new_empty_model;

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

#[test]
fn text_gives_nothing_for_a_fill() {
    assert_results(&[
        ("=TEXT(5,\"_($* #,##0.00_)\")", " $5.00 "),
        ("=TEXT(5,\"_(\"\"USD\"\"* #,##0.00_)\")", " USD5.00 "),
        ("=TEXT(5,\"_([$\u{20ac}]* #,##0.00_)\")", " \u{20ac}5.00 "),
        ("=TEXT(12,\"*-0\")", "12"),
        ("=TEXT(12,\"0*-\")", "12"),
        ("=TEXT(12,\"**0\")", "12"),
        ("=TEXT(\"ab\",\"*x@\")", "ab"),
        (
            "=TEXT(-5,\"_($* #,##0.00_);_($* (#,##0.00);_($* \"\"-\"\"??_)\")",
            " $(5.00)",
        ),
        (
            "=TEXT(0,\"_($* #,##0.00_);_($* (#,##0.00);_($* \"\"-\"\"??_)\")",
            " $-   ",
        ),
        ("=TEXT(5,\"*-General\")", "5"),
        ("=TEXT(1,\"*-d\")", "1"),
    ]);
}

#[test]
fn text_gives_one_space_for_a_space() {
    assert_results(&[
        ("=TEXT(12,\"0_x\")", "12 "),
        ("=TEXT(\"ab\",\"_x@\")", " ab"),
        ("=TEXT(5,\"_xGeneral\")", " 5"),
    ]);
}
