#![allow(clippy::unwrap_used)]

//! IronXL: an arithmetic or unary operator casts each text element of an array or a range with the
//! scalar text-to-number cast, as in Excel. So `{"1/2/2020"}+0` gives 43832, as `"1/2/2020"+0`
//! does. A text that does not read as a number gives `#VALUE!`.

use crate::model::Model;
use crate::test::util::new_empty_model;

/// A model with `Sheet1!L1:L3` = the number 1, the text `2`, and the text `1/2/2020`.
fn model<'a>() -> Model<'a> {
    let mut model = new_empty_model();
    model._set("L1", "1");
    model._set("L2", "'2");
    model._set("L3", "'1/2/2020");
    model
}

/// Checks that each formula gives its expected text, evaluated in one model. Each formula gives
/// one value, so no result spills into the next formula.
fn assert_results_in(mut model: Model, cases: &[(&str, &str)]) {
    for (index, (formula, _)) in cases.iter().enumerate() {
        model._set(&format!("Z{}", index + 1), formula);
    }
    model.evaluate();
    for (index, (formula, expected)) in cases.iter().enumerate() {
        assert_eq!(
            model._get_text(&format!("Z{}", index + 1)),
            *expected,
            "{formula}"
        );
    }
}

fn assert_results(cases: &[(&str, &str)]) {
    assert_results_in(model(), cases);
}

#[test]
fn a_binary_operator_casts_a_date_time_or_percent_text_element() {
    assert_results(&[
        ("=SUM({\"1/2/2020\"}+0)", "43832"),
        ("=SUM({\"2-Jan-2020\"}+0)", "43832"),
        ("=SUM({\"12:00\"}+0)", "0.5"),
        ("=SUM({\"50%\"}+0)", "0.5"),
        ("=SUM({\"1/2/2020 12:00\"}*1)", "43832.5"),
        ("=SUM({\"$5\"}*2)", "10"),
        ("=SUM({\" 1 \"}+0)", "1"),
        ("=SUM({\"12:00\"}^1)", "0.5"),
        ("=SUM({\"1/2/2020\"}-1)", "43831"),
        ("=SUM({\"50%\"}/2)", "0.25"),
    ]);
}

#[test]
fn the_text_element_can_be_on_either_side_or_on_both_sides() {
    assert_results(&[
        ("=SUM(0+{\"1/2/2020\"})", "43832"),
        ("=SUM(1-{\"12:00\"})", "0.5"),
        ("=SUM({\"1/2/2020\"}+{\"12:00\"})", "43832.5"),
        ("=SUM({\"1/2/2020\",\"1\"}+{\"12:00\"})", "43834"),
        ("=SUM({\"1/2/2020\";\"1\"}*{\"1\",\"50%\"})", "65749.5"),
    ]);
}

#[test]
fn an_element_gives_the_number_of_the_scalar_cast() {
    let texts = [
        "1",
        "12:00",
        " 1/2/2020 ",
        "2-Jan-2020",
        "1/2/2020 12:00",
        "50%",
        "$5",
        "Jan 2, 2020",
        "Jan 2020",
        "2-Jan",
    ];
    let cases: Vec<(String, &str)> = texts
        .iter()
        .map(|text| (format!("=INDEX({{\"{text}\"}}+0,1,1)=\"{text}\"+0"), "TRUE"))
        .collect();
    let cases: Vec<(&str, &str)> = cases.iter().map(|(f, e)| (f.as_str(), *e)).collect();
    assert_results(&cases);
}

#[test]
fn the_unary_operators_cast_each_text_element() {
    assert_results(&[
        ("=SUM(--{\"1/2/2020\",\"1\"})", "43833"),
        ("=SUMPRODUCT(--{\"1\",\"12:00\"})", "1.5"),
        ("=SUM(-{\"12:00\"})", "-0.5"),
        ("=SUM({\"12:00\"}%)", "0.005"),
    ]);
}

#[test]
fn a_two_part_date_text_reads_in_the_current_year() {
    assert_results(&[
        ("=SUM({\"Jan 2020\"}+0)", "43831"),
        ("=SUMPRODUCT(--{\"1/2/2020\",\"2-Jan-2020\"})", "87664"),
        (
            "=SUMPRODUCT(--{\"Jan 2020\",\"2-Jan\"})=43831+DATE(YEAR(TODAY()),1,2)",
            "TRUE",
        ),
        (
            "=SUMPRODUCT({\"Jan 2020\",\"2-Jan\"}+0)=43831+DATE(YEAR(TODAY()),1,2)",
            "TRUE",
        ),
    ]);
}

#[test]
fn a_range_operand_casts_each_text_cell() {
    assert_results(&[
        ("=SUM(L1:L3+0)", "43835"),
        ("=SUMPRODUCT(--L1:L3)", "43835"),
        ("=SUM(0+L1:L3)", "43835"),
        ("=SUM(L1:L3*{1})", "43835"),
    ]);
}

#[test]
fn a_1904_workbook_casts_in_its_date_system() {
    let mut model = model();
    model.set_date_1904(true);
    assert_results_in(
        model,
        &[
            ("=SUM({\"2-Jan-2020\"}+0)", "42370"),
            ("=SUM({\"1/2/2020 12:00\"}+0)", "42370.5"),
            ("=SUM(-{\"1/2/2020\"})", "-42370"),
        ],
    );
}

#[test]
fn other_elements_keep_their_results() {
    assert_results(&[
        ("=SUM({\"a\"}+0)", "#VALUE!"),
        ("=SUM({\"2/30/2020\"}+0)", "#VALUE!"),
        ("=SUM(--{\"1/2/2020 12:60\"})", "#VALUE!"),
        ("=SUM({\"a\"}+{\"1\"})", "#VALUE!"),
        ("=SUM({\"1\"}+{\"a\"})", "#VALUE!"),
        ("=SUM({\"1\",#N/A}+0)", "#N/A"),
        ("=SUM({TRUE,FALSE}+0)", "1"),
        ("=SUM({\"1\",\"2\"}+0)", "3"),
        ("=INDEX({\"a\",\"1\"}+0,1,2)", "1"),
        ("=INDEX({\"a\",\"1\"}+0,1,1)", "#VALUE!"),
        ("=SUM({\"1/2/2020\"}/0)", "#DIV/0!"),
        ("=\"1/2/2020\"+0", "43832"),
        ("=--\"a\"", "#VALUE!"),
    ]);
}
