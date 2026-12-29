#![allow(clippy::unwrap_used)]

//! IronXL: the text-to-number cast refuses `inf`, `NaN`, and `infinity`, with a sign and in any
//! letter case, as Excel does. Rust reads these texts as floats, so the cast first gave a value
//! that is not finite and the cell showed `#NUM!`. Now an operator, a number argument, and each
//! text element of an array or a range give `#VALUE!`, as `VALUE` does.

use crate::model::Model;
use crate::test::util::new_empty_model;

/// The texts that Rust reads as a value that is not finite, in lower, upper, and mixed case.
const NON_FINITE_TEXTS: [&str; 19] = [
    "inf",
    "INF",
    "Inf",
    "nan",
    "NAN",
    "NaN",
    "infinity",
    "INFINITY",
    "Infinity",
    "-inf",
    "-INF",
    "-Inf",
    "+inf",
    "+INF",
    "+Inf",
    "-nan",
    "+NaN",
    "-Infinity",
    " inf ",
];

/// Checks that each formula gives its expected text, evaluated in one model. Each formula gives
/// one value, so no result spills into the next formula.
fn assert_results_in(mut model: Model, cases: &[(String, &str)]) {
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

fn assert_results(cases: &[(String, &str)]) {
    assert_results_in(new_empty_model(), cases);
}

/// Each formula of `templates` for each text of [`NON_FINITE_TEXTS`]. `{}` in a template is the
/// text.
fn each_text(templates: &[&str], expected: &'static str) -> Vec<(String, &'static str)> {
    NON_FINITE_TEXTS
        .iter()
        .flat_map(|text| {
            templates
                .iter()
                .map(move |template| (template.replace("{}", text), expected))
        })
        .collect()
}

#[test]
fn an_operator_refuses_a_non_finite_text() {
    assert_results(&each_text(
        &[
            "=\"{}\"+0",
            "=0+\"{}\"",
            "=\"{}\"-0",
            "=\"{}\"*1",
            "=\"{}\"/1",
            "=\"{}\"^1",
            "=-\"{}\"",
            "=--\"{}\"",
            "=\"{}\"%",
        ],
        "#VALUE!",
    ));
}

#[test]
fn the_issue_cases_of_an_operator_give_value() {
    let cases: Vec<(String, &str)> = [
        ("=\"inf\"+0", "#VALUE!"),
        ("=\"NaN\"+0", "#VALUE!"),
        ("=\"infinity\"+0", "#VALUE!"),
        ("=\"-inf\"+0", "#VALUE!"),
        ("=\"+inf\"+0", "#VALUE!"),
        ("=--\"NaN\"", "#VALUE!"),
        ("=\"INF\"*1", "#VALUE!"),
        ("=\"Inf\"%", "#VALUE!"),
        ("=ISNUMBER(\"inf\"+0)", "FALSE"),
        ("=ISERROR(\"inf\"+0)", "TRUE"),
        ("=IFERROR(\"inf\"+0,\"x\")", "x"),
    ]
    .iter()
    .map(|(formula, expected)| (formula.to_string(), *expected))
    .collect();
    assert_results(&cases);
}

#[test]
fn a_number_argument_refuses_a_non_finite_text() {
    assert_results(&each_text(
        &["=INT(\"{}\")", "=ABS(\"{}\")", "=ROUND(\"{}\",0)"],
        "#VALUE!",
    ));
}

#[test]
fn an_array_element_refuses_a_non_finite_text() {
    assert_results(&each_text(
        &[
            "=SUM({\"{}\"}+0)",
            "=SUM(-{\"{}\"})",
            "=SUM({\"{}\"}%)",
            "=SUM({\"{}\",\"1\"}*1)",
        ],
        "#VALUE!",
    ));
}

#[test]
fn a_range_element_refuses_a_non_finite_text() {
    for text in NON_FINITE_TEXTS {
        let mut model = new_empty_model();
        model._set("Z1", &format!("'{text}"));
        model._set("Z2", "1");
        model._set("A1", "=SUM(Z1:Z2+0)");
        model._set("A2", "=SUM(-(Z1:Z2))");
        model._set("A3", "=SUM(Z1:Z2%)");
        model.evaluate();
        for cell in ["A1", "A2", "A3"] {
            assert_eq!(model._get_text(cell), "#VALUE!", "{text} in {cell}");
        }
    }
}

#[test]
fn an_array_keeps_its_finite_element_next_to_a_non_finite_text() {
    assert_results(&each_text(&["=INDEX({\"{}\",\"2\"}+0,1,2)"], "2"));
    assert_results(&each_text(&["=INDEX({\"{}\",\"2\"}+0,1,1)"], "#VALUE!"));
}

#[test]
fn value_refuses_a_non_finite_text() {
    assert_results(&each_text(&["=VALUE(\"{}\")"], "#VALUE!"));
}

#[test]
fn a_finite_number_date_time_percent_or_currency_text_keeps_its_cast() {
    let cases: Vec<(String, &str)> = [
        ("=\" 12 \"+0", "12"),
        ("=\"1E3\"+0", "1000"),
        ("=\"-5\"+0", "-5"),
        ("=\"+5\"+0", "5"),
        ("=\"1.5\"*2", "3"),
        ("=\"50%\"+0", "0.5"),
        ("=\"$5\"+0", "5"),
        ("=\"12:00\"+0", "0.5"),
        ("=\"1/2/2020\"+0", "43832"),
        ("=SUM({\"1/2/2020\"}+0)", "43832"),
        ("=INT(\" 1/10/2024\")", "#VALUE!"),
        ("=INT(\"2024-01-10 \")", "45301"),
        ("=\"info\"+0", "#VALUE!"),
        ("=\"nano\"+0", "#VALUE!"),
    ]
    .iter()
    .map(|(formula, expected)| (formula.to_string(), *expected))
    .collect();
    assert_results(&cases);
}
