#![allow(clippy::unwrap_used)]

// IronXL: TEXT shows the whole symbol of a currency tag in its place, as Excel does.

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
fn text_shows_a_symbol_of_more_than_one_character() {
    assert_results(&[
        ("=TEXT(5,\"[$USD] 0\")", "USD 5"),
        ("=TEXT(-5,\"[$USD] 0\")", "-USD 5"),
        ("=TEXT(5,\"[$USD-409]General\")", "USD5"),
        ("=TEXT(1234.5,\"[$USD-409] #,##0.00\")", "USD 1,234.50"),
        ("=TEXT(5,\"[$US$-409]0\")", "US$5"),
        ("=TEXT(\"abc\",\"[$USD]@\")", "USDabc"),
    ]);
}

#[test]
fn text_shows_a_symbol_after_the_number_after_the_number() {
    assert_results(&[
        (
            "=TEXT(1234.5,\"#,##0.00 [$\u{20ac}-1]\")",
            "1,234.50 \u{20ac}",
        ),
        ("=TEXT(5,\"0 [$USD]\")", "5 USD"),
    ]);
}

#[test]
fn text_keeps_the_text_of_a_symbol_of_one_character() {
    assert_results(&[
        ("=TEXT(5,\"[$\u{20ac}] 0\")", "\u{20ac} 5"),
        ("=TEXT(-5,\"[$\u{20ac}] 0\")", "-\u{20ac} 5"),
        (
            "=TEXT(1234.5678,\"[$\u{20ac}-409]0.00\")",
            "\u{20ac}1234.57",
        ),
        ("=TEXT(1234.25,\"[$$-409]0.00\")", "$1234.25"),
        ("=TEXT(5,\"[$\u{20ac}]\"\"x\"\"General\")", "\u{20ac}x5"),
        ("=TEXT(\"abc\",\"[$\u{20ac}]@\")", "\u{20ac}abc"),
    ]);
}

#[test]
fn text_refuses_a_currency_tag_without_the_bracket() {
    assert_results(&[
        ("=TEXT(5,\"[$USD\")", "#VALUE!"),
        ("=TEXT(5,\"[$USD-409 0\")", "#VALUE!"),
    ]);
}
