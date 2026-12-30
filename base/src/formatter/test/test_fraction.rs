#![allow(clippy::unwrap_used)]

use crate::{
    formatter::{
        dates::DateSystem,
        format::{format_number, format_text_number},
    },
    locale::{get_locale, Locale},
};

fn get_default_locale() -> &'static Locale {
    get_locale("en").unwrap()
}

// IronXL: each case is a value, a code, and the text that Excel shows. `TEXT` and the cell format
// give the same text.
fn assert_texts(cases: &[(f64, &str, &str)]) {
    let locale = get_default_locale();
    for &(value, code, expected) in cases {
        let text = format_text_number(value, code, locale, DateSystem::default());
        assert_eq!(text.text, expected, "TEXT of {value} with {code}");
        assert_eq!(text.error, None, "TEXT of {value} with {code}");
        let cell = format_number(value, code, locale);
        assert_eq!(cell.text, expected, "{value} with {code}");
        assert_eq!(cell.error, None, "{value} with {code}");
    }
}

#[test]
fn a_fraction_shows_the_closest_fraction() {
    assert_texts(&[
        (1.5, "# ?/?", "1 1/2"),
        (0.5, "?/?", "1/2"),
        (0.75, "# ?/?", " 3/4"),
        (1.75, "# ?/?", "1 3/4"),
        (1.3333333, "# ??/??", "1  1/3 "),
        (0.123, "# ??/??", "  8/65"),
        (3.125, "# ???/???", "3   1/8  "),
        (0.123, "????/????", " 123/1000"),
        (2.0, "?/?", "2/1"),
        (1.5, "#/#", "3/2"),
    ]);
}

#[test]
fn a_fixed_denominator_keeps_its_value() {
    assert_texts(&[
        (0.5, "?/8", "4/8"),
        (1.5, "?/8", "12/8"),
        (1.5, "# ?/8", "1 4/8"),
        (1.99, "# ?/8", "2    "),
        (0.35, "?/10", "4/10"),
        (0.3, "# ?/8", " 2/8"),
        (0.5, "# ??/16", "  8/16"),
    ]);
}

#[test]
fn the_whole_part_shows_as_excel_does() {
    assert_texts(&[
        (2.0, "# ?/?", "2    "),
        (0.0, "# ?/?", "0    "),
        (1.97, "# ?/?", "2    "),
        (0.75, "0 ?/?", "0 3/4"),
        (1.5, "00 ?/?", "01 1/2"),
        (1.5, "# 0/00", "1 1/02"),
    ]);
}

#[test]
fn a_negative_fraction_shows_its_sign() {
    assert_texts(&[
        (-1.5, "# ?/?", "-1 1/2"),
        (-0.75, "# ?/?", "- 3/4"),
        (-0.01, "# ?/?", "-0    "),
        (-0.5, "?/?", "-1/2"),
        (-1.5, "# ?/?;(# ?/?)", "(1 1/2)"),
    ]);
}

#[test]
fn a_fraction_keeps_its_literal_parts_in_place() {
    assert_texts(&[
        (1.5, r#"# ?/?" kg""#, "1 1/2 kg"),
        (1.5, "[Red]# ?/?_)*-", "1 1/2 "),
        (1.5, "*-# ?/?", "1 1/2"),
        (1.5, r##""x"# "y"?/?"##, "x1 y1/2"),
        (0.5, r##""x"# "y"?/?"##, "x1/2"),
        (0.75, r#"#" "?/?"#, " 3/4"),
    ]);
}

#[test]
fn a_currency_tag_keeps_its_symbol_in_its_place() {
    assert_texts(&[
        (1.5, "[$USD] # ?/?", "USD 1 1/2"),
        (1.5, "# ?/? [$USD]", "1 1/2 USD"),
        (0.75, "[$USD] ?/?", "USD 3/4"),
        (1.5, "[$€-1] # ?/?", "€ 1 1/2"),
    ]);
}

#[test]
fn a_condition_picks_a_fraction_section() {
    assert_texts(&[
        (-0.75, "[<0]# ?/?;0", " 3/4"),
        (0.75, "[<0]# ?/?;0", "1"),
        (-1.5, "[<0]# ?/?", "1 1/2"),
        (-1.5, "[>=0]0;[<0]# ?/?", "1 1/2"),
    ]);
}

#[test]
fn a_fraction_with_another_number_part_is_refused() {
    let locale = get_default_locale();
    for code in [
        "0.0 ?/?",
        "# ?/? %",
        "# ?/?,",
        "# ?/?E+0",
        "# ?/? General",
        "# # ?/?",
        "# ?/? 0",
        "# ?/8 ?/5",
        "1",
        "0 5",
        "?/1?",
        "?/?1",
        "# ?/?/",
        "# ?/8/",
    ] {
        let text = format_text_number(1.5, code, locale, DateSystem::default());
        assert_eq!(text.text, "#VALUE!", "TEXT of 1.5 with {code}");
        assert!(text.error.is_some(), "TEXT of 1.5 with {code}");
    }
}

#[test]
fn a_slash_that_is_not_a_fraction_stays_a_literal() {
    assert_texts(&[
        (5.0, "0/", "5/"),
        (5.0, "/0", "/5"),
        (5.0, r#"0"/"0"#, "0/5"),
        (5.0, "0 /0", "0 /5"),
    ]);
}
