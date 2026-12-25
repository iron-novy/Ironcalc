#![allow(clippy::unwrap_used)]

use crate::{
    formatter::format::format_number,
    locale::{get_locale, Locale},
};

fn get_default_locale() -> &'static Locale {
    get_locale("en").unwrap()
}

// IronXL: each case is a value, a code, and the text that Excel shows.
fn assert_texts(cases: &[(f64, &str, String)]) {
    let locale = get_default_locale();
    for (value, code, expected) in cases {
        let formatted = format_number(*value, code, locale);
        assert_eq!(&formatted.text, expected, "{value} with {code}");
        assert_eq!(formatted.error, None, "{value} with {code}");
    }
}

fn zeros(count: usize) -> String {
    "0".repeat(count)
}

#[test]
fn percent_of_the_largest_double_shows_its_digits() {
    let digits = format!("179769313486232{}", zeros(296));
    assert_texts(&[
        (f64::MAX, "0%", format!("{digits}%")),
        (f64::MAX, "0.00%", format!("{digits}.00%")),
        (-f64::MAX, "0%", format!("-{digits}%")),
        (1e307, "#,##0%", format!("1{}%", ",000".repeat(103))),
        (1.7976931348623157e306, "0%%", format!("{digits}%%")),
    ]);
}

#[test]
fn percent_and_comma_scale_read_fifteen_significant_digits() {
    assert_texts(&[
        (1e300, "0%%", format!("1{}%%", zeros(304))),
        (
            12345678901234567.0,
            "0%",
            "1234567890123460000%".to_string(),
        ),
        (f64::MAX, "0,", format!("179769313486232{}", zeros(291))),
        (1e300, "0%", format!("1{}%", zeros(302))),
    ]);
}

#[test]
fn percent_and_comma_texts_of_usual_values_do_not_change() {
    assert_texts(&[
        (0.125, "0%", "13%".to_string()),
        (0.125, "0.00%", "12.50%".to_string()),
        (0.5, "0.%", "50.%".to_string()),
        (0.5, ".0%", "50.0%".to_string()),
        (0.5, "0%", "50%".to_string()),
        (1234567.0, "#,##0,", "1,235".to_string()),
        (123456789.0, ".0,", "123456.8".to_string()),
        (0.0, "0%", "0%".to_string()),
        (0.0, "0.00%", "0.00%".to_string()),
        (0.0, "#%", "%".to_string()),
        (0.004, "0%", "0%".to_string()),
        (0.005, "0%", "1%".to_string()),
        (0.995, "0%", "100%".to_string()),
        (0.99999, "0.0%", "100.0%".to_string()),
        (0.000123, "0.00%", "0.01%".to_string()),
        (0.0001234, "0.000%", "0.012%".to_string()),
        (1e-20, "0.00%", "0.00%".to_string()),
        (1.5, "0%", "150%".to_string()),
        (1499.0, "0,", "1".to_string()),
        (1500.0, "0,", "2".to_string()),
        (999999.0, "0,", "1000".to_string()),
        (12.0, "0.000,", "0.012".to_string()),
        (1.005, "0.0%", "100.5%".to_string()),
        (0.123456789, "0.0000000%", "12.3456789%".to_string()),
        (0.5, "0.##%", "50.%".to_string()),
    ]);
}

#[test]
fn a_negative_value_shows_its_sign_only_when_it_does_not_round_to_zero() {
    assert_texts(&[
        (-0.5, "0%", "-50%".to_string()),
        (-0.125, "0.0%", "-12.5%".to_string()),
        (-0.004, "0%", "0%".to_string()),
        (-0.005, "0%", "-1%".to_string()),
        (-1234567.0, "#,##0,", "-1,235".to_string()),
        (-1e-20, "0.00%", "0.00%".to_string()),
    ]);
}
