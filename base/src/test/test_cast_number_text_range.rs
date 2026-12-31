#![allow(clippy::unwrap_used)]

//! IronXL: the text-to-number cast reads a number text only inside the Excel number range, as
//! Excel 16.0 does. A magnitude of 1E+308 or more, or less than 1E-309 and not 0, gives
//! `#VALUE!`. A magnitude less than the smallest normal double gives 0. A trailing `%` applies
//! first, and a zero with an exponent out of range gives `#VALUE!`. Each cast reader gets the
//! rule: an operator, `--`, `VALUE`, a number argument, an array element, and a text in a cell.

use crate::cast::number_text_in_excel_range;
use crate::test::util::new_empty_model;

const VALUE: &str = "#VALUE!";

/// The rule with the separators of the default locale.
fn in_range(text: &str, value: f64) -> Option<f64> {
    number_text_in_excel_range(text, value, '.', ',')
}

/// The rule for a text that Rust reads, with the value of that parse.
fn in_range_of(text: &str) -> Option<f64> {
    let value = text
        .trim()
        .trim_end_matches('%')
        .trim()
        .parse::<f64>()
        .unwrap();
    in_range(text, value)
}

#[test]
fn the_upper_boundary_is_1e308() {
    assert_eq!(
        in_range_of("9.99999999999999e307"),
        Some(9.99999999999999e307)
    );
    assert_eq!(
        in_range_of("-9.99999999999999e307"),
        Some(-9.99999999999999e307)
    );
    assert_eq!(in_range_of("1e308"), None);
    assert_eq!(in_range_of("-1e308"), None);
    assert_eq!(in_range_of("1e400"), None);
    assert_eq!(in_range_of("-1e400"), None);
    assert_eq!(in_range_of("0.1e309"), None);
    assert_eq!(in_range_of("1.7976931348623157e308"), None);
}

#[test]
fn the_lower_boundary_is_1e_309() {
    assert_eq!(in_range_of("1e-309"), Some(0.0));
    assert_eq!(in_range_of("-1e-309"), Some(0.0));
    assert_eq!(in_range_of("10e-310"), Some(0.0));
    assert_eq!(in_range_of("1e-310"), None);
    assert_eq!(in_range_of("-1e-310"), None);
    assert_eq!(in_range_of("0.99e-309"), None);
    assert_eq!(in_range_of("1E-400"), None);
    assert_eq!(in_range_of("-1E-400"), None);
}

#[test]
fn the_lower_boundary_reads_the_digits_before_the_rounding() {
    // Excel 16.0 rows of the second review of iron-software/Ironcalc#111. The two texts give one
    // double, but Excel refuses the text below 1E-309.
    assert_eq!(
        "9.999999999999995e-310".parse::<f64>().unwrap(),
        "1e-309".parse::<f64>().unwrap()
    );
    assert_eq!(in_range_of("9.999999999999995e-310"), None);
    assert_eq!(in_range_of("-9.999999999999995e-310"), None);
    assert_eq!(in_range_of("9.9999e-310"), None);
    assert_eq!(in_range_of("1.000000000000001e-309"), Some(0.0));
    // The place of the first digit that is not 0 counts, with groups, zeros, and a percent.
    assert_eq!(in_range_of("0.0001e-305"), Some(0.0));
    assert_eq!(in_range_of("0.00001e-305"), None);
    assert_eq!(in_range_of("0001e-309"), Some(0.0));
    assert_eq!(in_range("1,000e-312", 1e-309), Some(0.0));
    assert_eq!(in_range("1,000e-313", 1e-310), None);
    assert_eq!(in_range("9.999999999999995e-308%", 1e-309), None);
}

#[test]
fn a_value_below_the_smallest_normal_double_gives_0() {
    assert_eq!(
        in_range_of("2.22507385850721e-308"),
        Some(2.22507385850721e-308)
    );
    assert_eq!(in_range_of("2.2250738585072e-308"), Some(0.0));
    assert_eq!(in_range_of("-2.2250738585072e-308"), Some(0.0));
    assert_eq!(in_range_of("2.2e-308"), Some(0.0));
    assert_eq!(in_range_of("2.3e-308"), Some(2.3e-308));
    assert_eq!(in_range_of("-2.3e-308"), Some(-2.3e-308));
}

#[test]
fn the_smallest_normal_check_rounds_to_15_significant_digits() {
    // Excel 16.0 rows of the review of iron-software/Ironcalc#111.
    assert_eq!(in_range_of("2.2250738585072014e-308"), Some(0.0));
    assert_eq!(in_range_of("2.2250738585072015e-308"), Some(0.0));
    assert_eq!(in_range_of("2.225073858507203e-308"), Some(0.0));
    assert_eq!(in_range_of("-2.2250738585072014e-308"), Some(0.0));
    assert_eq!(
        in_range_of("2.2250738585073e-308"),
        Some(2.2250738585073e-308)
    );
    assert_eq!(
        in_range_of("2.22507385850721e-308"),
        Some(2.22507385850721e-308)
    );
    assert_eq!(
        in_range_of("-2.22507385850721e-308"),
        Some(-2.22507385850721e-308)
    );
}

#[test]
fn a_percent_moves_the_exponent_before_the_range_check() {
    assert_eq!(in_range("1e309%", f64::INFINITY), Some(1e307));
    assert_eq!(in_range("1e308%", 1e306), Some(1e306));
    assert_eq!(in_range("1000e305%", 1e306), Some(1e306));
    assert_eq!(in_range("1e-307%", 1e-309), Some(0.0));
    assert_eq!(in_range("1e-309%", 1e-311), None);
    assert_eq!(in_range(" -1e309 % ", f64::NEG_INFINITY), Some(-1e307));
    assert_eq!(in_range("1e310%", f64::INFINITY), None);
}

#[test]
fn a_zero_with_an_exponent_checks_the_exponent() {
    for text in [
        "0e308",
        "0e307",
        "0e-308",
        "0.0e309",
        "0.000e-305",
        "-0e308",
        "0e310%",
    ] {
        assert_eq!(in_range(text, 0.0), Some(0.0), "{text}");
    }
    for text in [
        "0e400",
        "0e309",
        "0e-309",
        "00e-309",
        "0.0e-308",
        "0e311%",
        "0e99999999999999999999999",
    ] {
        assert_eq!(in_range(text, 0.0), None, "{text}");
    }
}

#[test]
fn a_text_that_is_not_scientific_checks_its_value() {
    assert_eq!(in_range("0", 0.0), Some(0.0));
    assert!(in_range("-0", -0.0).unwrap().is_sign_negative());
    assert_eq!(in_range("12", 12.0), Some(12.0));
    assert_eq!(in_range("$1e308", 1e308), None);
    assert_eq!(in_range("$5", 5.0), Some(5.0));
    assert_eq!(in_range("1/2/2020", 43832.0), Some(43832.0));
    assert_eq!(in_range("June 1", 45444.0), Some(45444.0));
    assert_eq!(in_range("50%", 0.5), Some(0.5));
    assert_eq!(in_range("x", f64::NAN), None);
    assert_eq!(in_range("x", f64::INFINITY), None);
}

#[test]
fn the_scientific_grammar_reads_signs_points_and_groups() {
    assert_eq!(in_range("+1e+3", 0.0), Some(1000.0));
    assert_eq!(in_range("-1.5E-3", 0.0), Some(-0.0015));
    assert_eq!(in_range(".5e1", 0.0), Some(5.0));
    assert_eq!(in_range("5.e1", 0.0), Some(50.0));
    assert_eq!(in_range("1,000e305%", 0.0), Some(1e306));
    assert_eq!(
        number_text_in_excel_range("1,5e3", 0.0, ',', '.'),
        Some(1500.0)
    );
    assert_eq!(
        number_text_in_excel_range("1.000,5e305", 0.0, ',', '.'),
        None
    );
}

#[test]
fn a_text_outside_the_scientific_grammar_keeps_the_value() {
    // The value is the parse of the caller; the rule then checks only its size.
    for text in [
        "e5", "1e", "1e+", "1e5x", "1ex", "$1e5", "1.xe5", "1.5.5e5", "+e5", "1e308e",
    ] {
        assert_eq!(in_range(text, 7.0), Some(7.0), "{text}");
    }
}

/// Checks that each formula gives its expected text, each in its own model.
fn assert_results(cases: &[(String, String)]) {
    for (formula, expected) in cases {
        let mut model = new_empty_model();
        model._set("A1", formula);
        model.evaluate();
        assert_eq!(model._get_text("A1"), *expected, "{formula}");
    }
}

/// The cast of `text` through `+0`, `--`, `VALUE`, `ABS`, an array element, and a referenced
/// cell. `expected` is the result of the cast and `absolute` the result of `ABS`.
fn assert_each_reader(text: &str, expected: &str, absolute: &str) {
    let mut cases = vec![
        (format!("=\"{text}\"+0"), expected.to_string()),
        (format!("=--\"{text}\""), expected.to_string()),
        (format!("=VALUE(\"{text}\")"), expected.to_string()),
        (format!("=ABS(\"{text}\")"), absolute.to_string()),
        (format!("=SUM({{\"{text}\"}}+0)"), expected.to_string()),
        (format!("=VALUE({{\"{text}\"}})"), expected.to_string()),
    ];
    if text.trim() != text {
        cases.push((format!("=TRIM(\"{text}\")+0"), expected.to_string()));
    }
    assert_results(&cases);
    let mut model = new_empty_model();
    model._set("A2", &format!("'{text}"));
    model._set("A1", "=A2+0");
    model._set("A3", "=SUM(A2:A2+0)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), expected, "=A2+0 with {text}");
    assert_eq!(model._get_text("A3"), expected, "=SUM(A2:A2+0) with {text}");
}

#[test]
fn each_reader_refuses_a_number_text_outside_the_range() {
    for text in [
        "1e308",
        "1e+308",
        "  1e308  ",
        "-1e308",
        "10e307",
        "0.1e309",
        "1.7976931348623157e308",
        "1.8e308",
        "1e400",
        "-1e400",
        "1E-400",
        "-1E-400",
        "1e-310",
        "9.9e-310",
        "0.99e-309",
        "9.999999999999995e-310",
        "-9.999999999999995e-310",
        "1e-309%",
        "0e400",
        "0e309",
        "0e-309",
        "00e-309",
        "1e308e",
        "$1e308",
    ] {
        assert_each_reader(text, VALUE, VALUE);
    }
}

#[test]
fn each_reader_gives_0_below_the_smallest_normal_double() {
    for text in [
        "1e-309",
        "1.0e-309",
        "10e-310",
        "-1e-309",
        "1e-308",
        "2.2e-308",
        "2.2250738585072e-308",
        "2.2250738585072014e-308",
        "2.2250738585072015e-308",
        "2.225073858507203e-308",
        "-2.2250738585072014e-308",
        "1e-307%",
        "0e308",
        "0e307",
        "0e-308",
        "0.0e309",
        "0.000e-305",
    ] {
        assert_each_reader(text, "0", "0");
    }
}

#[test]
fn each_reader_keeps_a_number_text_inside_the_range() {
    for (text, expected, absolute) in [
        ("1e309%", "1E+307", "1E+307"),
        ("9.99999999999999e307", "1E+308", "1E+308"),
        ("99999999999999.9e294", "1E+308", "1E+308"),
        ("-9.99999999999999e307", "-1E+308", "1E+308"),
        ("0.5e308", "5E+307", "5E+307"),
        ("0.01e309", "1E+307", "1E+307"),
        ("1e307", "1E+307", "1E+307"),
        ("1e308%", "1E+306", "1E+306"),
        ("1000e305%", "1E+306", "1E+306"),
        ("2.22507385850721e-308", "2.22507E-308", "2.22507E-308"),
        ("2.2250738585073e-308", "2.22507E-308", "2.22507E-308"),
        ("2.3e-308", "2.3E-308", "2.3E-308"),
        ("-2.3e-308", "-2.3E-308", "2.3E-308"),
        ("1e-307", "1E-307", "1E-307"),
    ] {
        assert_each_reader(text, expected, absolute);
    }
}

#[test]
fn the_largest_text_keeps_its_exact_value() {
    let cases: Vec<(String, String)> = [
        (
            "=(\"9.99999999999999e307\"+0)=9.99999999999999E+307",
            "TRUE",
        ),
        (
            "=(\"99999999999999.9e294\"+0)=9.99999999999999E+307",
            "TRUE",
        ),
        (
            "=(\"-9.99999999999999e307\"+0)=-9.99999999999999E+307",
            "TRUE",
        ),
        (
            "=VALUE(\"9.99999999999999e307\")=9.99999999999999E+307",
            "TRUE",
        ),
        (
            "=TEXT(\"9.99999999999999e307\"+0,\"0.00000000000000E+00\")",
            "9.99999999999999E+307",
        ),
    ]
    .iter()
    .map(|(formula, expected)| (formula.to_string(), expected.to_string()))
    .collect();
    assert_results(&cases);
}

#[test]
fn an_error_test_catches_the_refused_text() {
    let cases: Vec<(String, String)> = [
        ("=ISERROR(\"1e308\"+0)", "TRUE"),
        ("=ISNUMBER(\"1e308\"+0)", "FALSE"),
        ("=IFERROR(\"1e400\"+0,\"x\")", "x"),
        ("=IFERROR(VALUE(\"1e-310\"),\"x\")", "x"),
        ("=SUMPRODUCT(--{\"1e308\",\"1\"})", VALUE),
        ("=INDEX({\"1e308\",\"2\"}+0,1,2)", "2"),
        ("=\"12\"+0", "12"),
        ("=\"50%\"+0", "0.5"),
        ("=\"1E3\"+0", "1000"),
    ]
    .iter()
    .map(|(formula, expected)| (formula.to_string(), expected.to_string()))
    .collect();
    assert_results(&cases);
}
