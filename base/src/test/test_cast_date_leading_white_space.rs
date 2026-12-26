#![allow(clippy::unwrap_used)]

//! IronXL: the text-to-number cast of an operator or a number argument refuses a date or time text
//! with white space before it, as Microsoft Excel 16.0 does. It reads a text with white space only
//! after it, and a number text with white space before or after it. `VALUE`, `DATEVALUE` and the
//! criteria read all of them. `TEXT` follows the cast. Each expected result is the Excel result.

use crate::test::util::new_empty_model;

/// Evaluates each formula in its own cell of one model, and compares the text of its result.
fn assert_results(cases: &[(&str, &str)]) {
    let mut model = new_empty_model();
    // Text cells, as an xlsx file keeps them.
    model._set("Z1", "' 2024-01-10 ");
    model._set("Z2", "'2024-01-10 ");
    model._set("Z3", "' 12:00");
    // A date cell for the criteria.
    model._set("Y1", "45301");
    for (row, (formula, _)) in cases.iter().enumerate() {
        model._set(&format!("A{}", row + 1), formula);
    }
    model.evaluate();
    assert_eq!(model._get_text("Z1"), " 2024-01-10 ");
    assert_eq!(model._get_text("Z2"), "2024-01-10 ");
    assert_eq!(model._get_text("Z3"), " 12:00");
    for (row, (formula, expected)) in cases.iter().enumerate() {
        assert_eq!(
            model._get_text(&format!("A{}", row + 1)),
            *expected,
            "{formula}"
        );
    }
}

#[test]
fn date_or_time_text_with_leading_white_space_gives_value_error() {
    assert_results(&[
        ("=INT(\" 2024-01-10 \")", "#VALUE!"),
        ("=INT(\" 2024-01-10\")", "#VALUE!"),
        ("=INT(\" 1/10/2024 \")", "#VALUE!"),
        ("=INT(\" 1/10/2024\")", "#VALUE!"),
        ("=INT(\" Jan 10, 2024\")", "#VALUE!"),
        ("=INT(\" 12:00\")", "#VALUE!"),
        ("=\" 2024-01-10\"+0", "#VALUE!"),
        ("=\" 1/10/2024\"+0", "#VALUE!"),
        ("=\" 2020-01-02 12:00 \"+0", "#VALUE!"),
        ("=TRUNC(\" 2024-01-10 \")", "#VALUE!"),
        ("=MROUND(\" 2024-01-10 \",5)", "#VALUE!"),
        ("=SIGN(\" 2024-01-10 \")", "#VALUE!"),
        ("=GCD(\" 2024-01-10 \",3)", "#VALUE!"),
        ("=FLOOR(\" 2024-01-10 \",1)", "#VALUE!"),
        ("=SIN(\" 2024-01-10 \")", "#VALUE!"),
        ("=INT(Z1)", "#VALUE!"),
        ("=INT(Z3)", "#VALUE!"),
        ("=INDEX({\" 1/10/2024\"}+0,1,1)", "#VALUE!"),
        ("=CEILING(\" 2024-01-10 \",HELLO)", "#VALUE!"),
    ]);
}

#[test]
fn trailing_white_space_and_number_texts_keep_their_cast() {
    assert_results(&[
        ("=INT(\"2024-01-10 \")", "45301"),
        ("=INT(\"1/10/2024 \")", "45301"),
        ("=\"2024-01-10 \"+0", "45301"),
        ("=INT(Z2)", "45301"),
        ("=INDEX({\"1/10/2024 \"}+0,1,1)", "45301"),
        ("=INT(\"2024-01-10\")", "45301"),
        ("=INT(\" 12 \")", "12"),
        ("=INT(\" 10 \")", "10"),
    ]);
}

#[test]
fn value_datevalue_and_criteria_read_a_date_text_with_leading_white_space() {
    assert_results(&[
        ("=VALUE(\" 2024-01-10 \")", "45301"),
        ("=VALUE(\" 2020-01-02 \")", "43832"),
        ("=VALUE(\" 1/2/2020 \")", "43832"),
        ("=VALUE(\" 1/2/2020 12:00 \")", "43832.5"),
        ("=VALUE(\" 12:00\")", "0.5"),
        ("=VALUE(Z1)", "45301"),
        ("=DATEVALUE(\" 2024-01-10 \")", "45301"),
        ("=DATEVALUE(\" 1/10/2024\")", "45301"),
        ("=COUNTIF(Y1,\" 2024-01-10\")", "1"),
    ]);
}

#[test]
fn text_follows_the_cast() {
    assert_results(&[
        ("=TEXT(\" 2024-01-10 \",\"0\")", " 2024-01-10 "),
        ("=TEXT(\" 2024-01-10\",\"0\")", " 2024-01-10"),
        ("=TEXT(\"2024-01-10 \",\"0\")", "45301"),
        ("=TEXT(\"2024-01-10 \",\"yyyy-mm-dd\")", "2024-01-10"),
        ("=TEXT(\" 1/2/2020 \",\"0\")", " 1/2/2020 "),
        ("=TEXT(\" 1/10/2024 \",\"0\")", " 1/10/2024 "),
        ("=TEXT(\"1/10/2024 \",\"0\")", "45301"),
        ("=TEXT(\" 12:00\",\"0.00\")", " 12:00"),
        ("=TEXT(\" 12 \",\"0.0\")", "12.0"),
        ("=TEXT(VALUE(\" 2024-01-10 \"),\"0\")", "45301"),
        ("=INDEX(TEXT({\" 2024-01-10 \"},\"0\"),1,1)", " 2024-01-10 "),
        ("=TEXT(Z1,\"0\")", " 2024-01-10 "),
        ("=TEXT(\"2024-01-10\",\"0\")", "45301"),
    ]);
}

/// The rows of the second Excel 16.0 table of the review of iron-software/Ironcalc#83. A date
/// without a year is in the year of the model clock, as `TODAY` reads it.
#[test]
fn a_day_and_month_name_with_leading_white_space_keeps_its_cast() {
    assert_results(&[
        ("=INT(\" 1-Jan\")=DATE(YEAR(TODAY()),1,1)", "TRUE"),
        ("=\" 1-Jan\"+0=DATE(YEAR(TODAY()),1,1)", "TRUE"),
        ("=INT(\"1-Jan \")=DATE(YEAR(TODAY()),1,1)", "TRUE"),
        ("=\"1-Jan \"+0=DATE(YEAR(TODAY()),1,1)", "TRUE"),
        (
            "=TEXT(\" 1-Jan\",\"0\")=TEXT(DATE(YEAR(TODAY()),1,1),\"0\")",
            "TRUE",
        ),
    ]);
}

#[test]
fn a_month_and_day_number_text_reads_in_the_current_year() {
    assert_results(&[
        ("=INT(\"1/2 \")=DATE(YEAR(TODAY()),1,2)", "TRUE"),
        ("=\"1/2 \"+0=DATE(YEAR(TODAY()),1,2)", "TRUE"),
        ("=INT(\"1/2\")=DATE(YEAR(TODAY()),1,2)", "TRUE"),
        ("=INT(\"12/31\")=DATE(YEAR(TODAY()),12,31)", "TRUE"),
        ("=INT(\"13/1\")", "#VALUE!"),
        ("=INT(\"1/32\")", "#VALUE!"),
        ("=INT(\"1-2\")", "#VALUE!"),
        ("=INT(\" 1/2\")", "#VALUE!"),
        ("=\" 1/2\"+0", "#VALUE!"),
        ("=VALUE(\" 1/2\")=DATE(YEAR(TODAY()),1,2)", "TRUE"),
    ]);
}

#[test]
fn each_other_date_or_time_form_with_leading_white_space_gives_value_error() {
    let texts = [
        " 1/2",
        " 1/2/24",
        " 2024/01/10",
        " 10-Jan-2024",
        " 10-Jan-24",
        " Jan-2024",
        " Jan-24",
        " 10 Jan 2024",
        " 10 January 2024",
        " January 10",
        " Jan 10",
        " January 10, 2024",
        " 10:30",
        " 10:30:15",
        " 10:30 PM",
        " 10:30 AM",
        " 2024-01-10 12:00",
        " 2024-01-10T10:30",
    ];
    let formulas: Vec<(String, &str)> = texts
        .iter()
        .flat_map(|text| {
            [
                (format!("=INT(\"{text}\")"), "#VALUE!"),
                (format!("=\"{text}\"+0"), "#VALUE!"),
            ]
        })
        .chain([
            ("=INT(CHAR(9)&\"2024-01-10\")".to_string(), "#VALUE!"),
            ("=INT(CHAR(160)&\"2024-01-10\")".to_string(), "#VALUE!"),
        ])
        .collect();
    let cases: Vec<(&str, &str)> = formulas.iter().map(|(f, e)| (f.as_str(), *e)).collect();
    assert_results(&cases);
}

#[test]
fn a_time_with_trailing_white_space_and_number_forms_keep_their_cast() {
    assert_results(&[
        ("=INT(\"10:30 AM \")", "0"),
        ("=\"10:30 AM \"+0", "0.4375"),
        ("=INT(\" 1,234\")", "1234"),
        ("=INT(\" $5\")", "5"),
        ("=INT(\" 50%\")", "0"),
        ("=\" 50%\"+0", "0.5"),
        ("=INT(\" 1E3\")", "1000"),
    ]);
}
