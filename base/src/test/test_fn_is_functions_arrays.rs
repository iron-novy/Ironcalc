#![allow(clippy::unwrap_used)]

//! IronXL: `ISTEXT`, `ISNONTEXT`, `ISLOGICAL`, `ISBLANK`, `ISERROR`, `ISERR`, and `ISNA` of an
//! array or a range give one Boolean for each element, in the shape of the argument, as in Excel.
//! A scalar keeps its result.

use crate::model::Model;
use crate::test::util::new_empty_model;

/// A model with `Sheet1!G1:G4` = a, 1, TRUE, empty and `H1:H3` = `=1/0`, `=NA()`, `=""`.
fn model<'a>() -> Model<'a> {
    let mut model = new_empty_model();
    model._set("G1", "a");
    model._set("G2", "1");
    model._set("G3", "TRUE");
    model._set("H1", "=1/0");
    model._set("H2", "=NA()");
    model._set("H3", "=\"\"");
    model
}

/// Checks that each formula gives its expected text, evaluated in one model. Each formula gives
/// one value, so no result spills into the next formula.
fn assert_results(cases: &[(&str, &str)]) {
    let mut model = model();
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

#[test]
fn is_functions_of_an_array_or_a_range_count_the_matches() {
    assert_results(&[
        ("=SUMPRODUCT(--ISTEXT({1,\"a\",3}))", "1"),
        ("=SUMPRODUCT(--ISTEXT(G1:G4))", "1"),
        ("=SUMPRODUCT(--ISNONTEXT(G1:G4))", "3"),
        ("=SUMPRODUCT(--ISLOGICAL(G1:G4))", "1"),
        ("=SUMPRODUCT(--ISBLANK(G1:G4))", "1"),
        ("=SUMPRODUCT(--ISERROR({1,#N/A,#DIV/0!}))", "2"),
        ("=SUMPRODUCT(--ISERR({1,#N/A,#DIV/0!}))", "1"),
        ("=SUMPRODUCT(--ISNA({1,#N/A,#DIV/0!}))", "1"),
    ]);
}

#[test]
fn each_element_follows_the_excel_rule() {
    // The array holds a number, a text, an empty text, a Boolean, #N/A and #DIV/0!.
    let array = "{1,\"a\",\"\",TRUE,#N/A,#DIV/0!}";
    let expected: [(&str, [&str; 6]); 7] = [
        (
            "ISTEXT",
            ["FALSE", "TRUE", "TRUE", "FALSE", "FALSE", "FALSE"],
        ),
        (
            "ISNONTEXT",
            ["TRUE", "FALSE", "FALSE", "TRUE", "TRUE", "TRUE"],
        ),
        (
            "ISLOGICAL",
            ["FALSE", "FALSE", "FALSE", "TRUE", "FALSE", "FALSE"],
        ),
        (
            "ISBLANK",
            ["FALSE", "FALSE", "FALSE", "FALSE", "FALSE", "FALSE"],
        ),
        (
            "ISERROR",
            ["FALSE", "FALSE", "FALSE", "FALSE", "TRUE", "TRUE"],
        ),
        (
            "ISERR",
            ["FALSE", "FALSE", "FALSE", "FALSE", "FALSE", "TRUE"],
        ),
        (
            "ISNA",
            ["FALSE", "FALSE", "FALSE", "FALSE", "TRUE", "FALSE"],
        ),
    ];
    let mut cases = Vec::new();
    for (function, results) in expected.iter() {
        for (index, result) in results.iter().enumerate() {
            cases.push((
                format!("=INDEX({function}({array}),1,{})", index + 1),
                *result,
            ));
        }
    }
    let cases: Vec<(&str, &str)> = cases.iter().map(|(f, r)| (f.as_str(), *r)).collect();
    assert_results(&cases);
}

#[test]
fn an_empty_cell_of_a_range_is_blank_and_not_text() {
    assert_results(&[
        ("=INDEX(ISBLANK(G1:G4),4,1)", "TRUE"),
        ("=INDEX(ISBLANK(G1:G4),1,1)", "FALSE"),
        ("=INDEX(ISNONTEXT(G1:G4),4,1)", "TRUE"),
        ("=INDEX(ISTEXT(G1:G4),4,1)", "FALSE"),
        ("=INDEX(ISLOGICAL(G1:G4),4,1)", "FALSE"),
        ("=INDEX(ISERROR(G1:G4),4,1)", "FALSE"),
    ]);
}

#[test]
fn formula_cells_of_a_range_follow_the_excel_rule() {
    assert_results(&[
        ("=SUMPRODUCT(--ISERR(H1:H3))", "1"),
        ("=SUMPRODUCT(--ISNA(H1:H3))", "1"),
        ("=SUMPRODUCT(--ISERROR(H1:H3))", "2"),
        ("=SUMPRODUCT(--ISBLANK(H1:H3))", "0"),
        ("=SUMPRODUCT(--ISTEXT(H1:H3))", "1"),
        ("=SUMPRODUCT(--ISNONTEXT(H1:H3))", "2"),
    ]);
}

#[test]
fn is_functions_keep_the_shape_of_their_argument() {
    assert_results(&[
        ("=ROWS(ISBLANK(G1:G4))", "4"),
        ("=COLUMNS(ISBLANK(G1:G4))", "1"),
        ("=ROWS(ISTEXT({1,\"a\",3}))", "1"),
        ("=COLUMNS(ISTEXT({1,\"a\",3}))", "3"),
        ("=INDEX(ISTEXT({1,\"a\",3}),1,2)", "TRUE"),
        ("=ROWS(ISERROR({1,2;3,4;5,6}))", "3"),
        ("=COLUMNS(ISNA({1,2;3,4;5,6}))", "2"),
        ("=ROWS(ISLOGICAL(G1:H4))", "4"),
        ("=COLUMNS(ISNONTEXT(G1:H4))", "2"),
        ("=ROWS(ISERR({1;2}))", "2"),
    ]);
}

#[test]
fn an_array_in_one_cell_gives_the_top_left_value_and_spills() {
    let mut model = model();
    model._set("Z1", "=ISTEXT({\"a\",1})");
    model._set("Z3", "=ISBLANK(G3:G4)");
    model.evaluate();
    assert_eq!(model._get_text("Z1"), "TRUE");
    assert_eq!(model._get_text("AA1"), "FALSE");
    assert_eq!(model._get_text("Z3"), "FALSE");
    assert_eq!(model._get_text("Z4"), "TRUE");
}

#[test]
fn the_scalar_results_do_not_change() {
    assert_results(&[
        ("=ISTEXT(\"a\")", "TRUE"),
        ("=ISTEXT(1)", "FALSE"),
        ("=ISTEXT(G1)", "TRUE"),
        ("=ISNONTEXT(1)", "TRUE"),
        ("=ISNONTEXT(\"a\")", "FALSE"),
        ("=ISNONTEXT(Z99)", "TRUE"),
        ("=ISLOGICAL(TRUE)", "TRUE"),
        ("=ISLOGICAL(1)", "FALSE"),
        ("=ISBLANK(Z99)", "TRUE"),
        ("=ISBLANK(G1)", "FALSE"),
        ("=ISBLANK(H3)", "FALSE"),
        ("=ISERROR(1/0)", "TRUE"),
        ("=ISERROR(1)", "FALSE"),
        ("=ISERR(NA())", "FALSE"),
        ("=ISERR(1/0)", "TRUE"),
        ("=ISERR(1)", "FALSE"),
        ("=ISNA(NA())", "TRUE"),
        ("=ISNA(1/0)", "FALSE"),
        ("=ISNA(1)", "FALSE"),
        ("=ISTEXT(1/0)", "FALSE"),
        ("=ISNONTEXT(1/0)", "TRUE"),
    ]);
}

#[test]
fn the_argument_count_error_does_not_change() {
    let mut cases = Vec::new();
    for function in [
        "ISTEXT",
        "ISNONTEXT",
        "ISLOGICAL",
        "ISBLANK",
        "ISERROR",
        "ISERR",
        "ISNA",
    ] {
        cases.push(format!("={function}()"));
        cases.push(format!("={function}(1,2)"));
    }
    let cases: Vec<(&str, &str)> = cases.iter().map(|f| (f.as_str(), "#ERROR!")).collect();
    assert_results(&cases);
}

#[test]
fn is_functions_of_a_range_follow_a_change_of_the_range() {
    let mut model = model();
    model._set("Z1", "=SUMPRODUCT(--ISBLANK(G1:G4))");
    model._set("Z2", "=SUMPRODUCT(--ISTEXT(G1:G4))");
    model.evaluate();
    assert_eq!(model._get_text("Z1"), "1");
    assert_eq!(model._get_text("Z2"), "1");
    model._set("G4", "x");
    model.evaluate();
    assert_eq!(model._get_text("Z1"), "0");
    assert_eq!(model._get_text("Z2"), "2");
}
