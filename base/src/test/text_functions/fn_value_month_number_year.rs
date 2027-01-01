#![allow(clippy::unwrap_used)]
// A test helper fails the test with a clear message when a cell is not a number.
#![allow(clippy::panic)]

// IronXL: VALUE and the text-to-number cast read a month number and a year with `/`, as Microsoft
// Excel 16.0 (en-US) does: `1/2020` is 1 January 2020. A month number and a number of 1 or 2
// digits that is not a day of that month in the year of the clock is a 2-digit year: `2/30` is
// 1 February 1930. Each expected number is the Excel 16.0 result.

use crate::cell::CellValue;
use crate::mock_time;
use crate::model::Model;
use crate::test::util::new_empty_model;

// 2022-11-08T11:13:28.578Z, the clock of the tests. 2022 is not a leap year.
const TIMESTAMP_2022: i64 = 1_667_906_008_578;
// 2024-01-02T03:04:05.678Z. 2024 is a leap year.
const TIMESTAMP_2024: i64 = 1_704_164_645_678;

fn number(model: &Model, cell: &str) -> f64 {
    match model
        .get_cell_value_by_ref(&format!("Sheet1!{cell}"))
        .unwrap()
    {
        CellValue::Number(f) => f,
        other => panic!("{cell} is not a number: {other:?}"),
    }
}

fn model_at(timestamp: i64) -> Model<'static> {
    mock_time::set_mock_time(timestamp);
    new_empty_model()
}

/// Evaluates each formula in its own cell of a model at `timestamp`, and compares the text of each
/// result.
fn assert_texts(timestamp: i64, cases: &[(&str, &str)]) {
    let mut model = model_at(timestamp);
    for (row, (formula, _)) in cases.iter().enumerate() {
        model._set(&format!("A{}", row + 1), formula);
    }
    model.evaluate();
    for (row, (formula, expected)) in cases.iter().enumerate() {
        assert_eq!(
            model._get_text(&format!("A{}", row + 1)),
            *expected,
            "{formula}"
        );
    }
}

#[test]
fn int_and_value_of_a_month_number_and_a_year_is_the_first_day_of_the_month() {
    assert_texts(
        TIMESTAMP_2022,
        &[
            ("=INT(\"1/2020\")", "43831"),
            ("=VALUE(\"1/2020\")", "43831"),
            ("=INT(\"01/2020\")", "43831"),
            ("=INT(\"1/2020 \")", "43831"),
            ("=INT(\"1/1900\")", "1"),
            ("=INT(\"1/1899\")", "#VALUE!"),
            ("=VALUE(\"1/1899\")", "#VALUE!"),
        ],
    );
}

#[test]
fn a_month_number_and_a_year_in_a_1904_workbook() {
    let mut model = model_at(TIMESTAMP_2022);
    model.set_date_1904(true);
    model._set("A1", "=INT(\"1/2020\")");
    model._set("A2", "=VALUE(\"1/2020\")");
    model._set("A3", "=INT(\"12/1903\")");
    model.evaluate();
    assert_eq!(number(&model, "A1"), 42369.0);
    assert_eq!(number(&model, "A2"), 42369.0);
    assert_eq!(model._get_text("A3"), "#VALUE!");
}

#[test]
fn a_month_number_and_a_number_that_is_not_a_day_is_a_two_digit_year() {
    let cases = [
        ("2/30", "10990"),
        ("1/32", "11689"),
        ("3/45", "16497"),
        ("2/29", "47150"),
        ("1/0", "36526"),
    ];
    let mut model = model_at(TIMESTAMP_2022);
    for (row, (text, _)) in cases.iter().enumerate() {
        model._set(&format!("A{}", row + 1), &format!("=INT(\"{text}\")"));
        model._set(&format!("B{}", row + 1), &format!("=VALUE(\"{text}\")"));
    }
    model._set("C1", "=VALUE(\"Jan-0\")");
    model.evaluate();
    for (row, (text, expected)) in cases.iter().enumerate() {
        assert_eq!(
            model._get_text(&format!("A{}", row + 1)),
            *expected,
            "{text}"
        );
        assert_eq!(
            model._get_text(&format!("B{}", row + 1)),
            *expected,
            "{text}"
        );
    }
    assert_eq!(number(&model, "C1"), 36526.0);
}

#[test]
fn the_twenty_ninth_of_february_is_a_day_in_a_leap_year() {
    assert_texts(
        TIMESTAMP_2024,
        &[
            ("=INT(\"2/29\")", "45351"),
            ("=VALUE(\"2/29\")", "45351"),
            ("=INT(\"2/30\")", "10990"),
        ],
    );
}

#[test]
fn an_invalid_month_or_part_length_is_a_value_error_and_a_day_keeps_the_current_year() {
    assert_texts(
        TIMESTAMP_2022,
        &[
            ("=INT(\"13/2\")", "#VALUE!"),
            ("=INT(\"0/5\")", "#VALUE!"),
            ("=INT(\"1/123\")", "#VALUE!"),
            ("=INT(\"123/1\")", "#VALUE!"),
            ("=INT(\"1/12345\")", "#VALUE!"),
            ("=VALUE(\"13/2\")", "#VALUE!"),
            ("=INT(\" 1/2020\")", "#VALUE!"),
            ("=\" 1/2020\"+0", "#VALUE!"),
            ("=INT(\" 2/30\")", "#VALUE!"),
            ("=VALUE(\" 1/2020 \")", "43831"),
            ("=INT(\"1/2\")=DATE(YEAR(TODAY()),1,2)", "TRUE"),
            ("=INT(\"12/31\")=DATE(YEAR(TODAY()),12,31)", "TRUE"),
            ("=INT(\"1/2\")", "44563"),
            ("=INT(\"1-2020\")", "#VALUE!"),
            ("=\"1.5\"+0", "1.5"),
        ],
    );
}

#[test]
fn every_reader_of_the_cast_reads_a_month_number_and_a_year() {
    let mut model = model_at(TIMESTAMP_2022);
    model._set("A1", "43831");
    model._set("A2", "10990");
    model._set("B1", "=\"1/2020\"+0");
    model._set("B2", "=SUM(VALUE({\"1/2020\"}))");
    model._set("B3", "=SUM({\"1/2020\"}+0)");
    model._set("B4", "=TEXT(\"1/2020\",\"yyyy-mm-dd\")");
    model._set("B5", "=VALUE(\"1/2020 12:00\")");
    model._set("B6", "=COUNTIF(A1,\"1/2020\")");
    model._set("B7", "=COUNTIF(A1:A2,\"2/30\")");
    model._set("B8", "=SUM(\"1/2020\",1)");
    model._set("B9", "=TEXT(\"2/30\",\"yyyy-mm-dd\")");
    model._set("B10", "=\"1/2020 12:00\"+0");
    model.evaluate();
    assert_eq!(number(&model, "B1"), 43831.0);
    assert_eq!(number(&model, "B2"), 43831.0);
    assert_eq!(number(&model, "B3"), 43831.0);
    assert_eq!(model._get_text("B4"), "2020-01-01");
    assert_eq!(number(&model, "B5"), 43831.5);
    assert_eq!(number(&model, "B6"), 1.0);
    assert_eq!(number(&model, "B7"), 1.0);
    assert_eq!(number(&model, "B8"), 43832.0);
    assert_eq!(model._get_text("B9"), "1930-02-01");
    assert_eq!(number(&model, "B10"), 43831.5);
}

// DATEVALUE of two number parts keeps its rule: this change is for VALUE and the cast.
#[test]
fn datevalue_of_two_number_parts_does_not_change() {
    assert_texts(
        TIMESTAMP_2022,
        &[
            ("=DATEVALUE(\"1/2\")", "#VALUE!"),
            ("=DATEVALUE(\"1/2020\")", "#VALUE!"),
            ("=DATEVALUE(\"2/30\")", "#VALUE!"),
            ("=DATEVALUE(\"1/2/2020\")", "43832"),
        ],
    );
}
