#![allow(clippy::unwrap_used)]

//! IronXL: `COUNT` counts each number element of an array argument: a literal array, and an array
//! that a function or an operator gives. Excel does the same. A text, a Boolean, an empty, or an
//! error element is not counted. A range, a reference, and a scalar argument keep their results.

use crate::model::Model;
use crate::test::util::new_empty_model;

/// A model with `Sheet1!G1:G4` = a, 1, TRUE, empty.
fn model<'a>() -> Model<'a> {
    let mut model = new_empty_model();
    model._set("G1", "a");
    model._set("G2", "1");
    model._set("G3", "TRUE");
    model
}

/// Checks that each formula gives its expected text, evaluated in one model.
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
fn count_counts_each_number_element_of_a_literal_array() {
    assert_results(&[
        ("=COUNT({1,2})", "2"),
        ("=COUNT({1;2;3})", "3"),
        ("=COUNT({1,2;3,4})", "4"),
        ("=COUNT({1},{2;3},4)", "4"),
    ]);
}

#[test]
fn count_counts_each_number_element_of_a_function_or_operator_array() {
    assert_results(&[
        ("=COUNT(VALUE({\"1\",\"2\"}))", "2"),
        ("=COUNT(LEN({\"a\",\"bb\"}))", "2"),
        ("=COUNT(LEN(G1:G4))", "4"),
        ("=COUNT(SEARCH(\"a\",{\"a\",\"b\",\"ca\"}))", "2"),
        ("=COUNT(FIND(\"a\",G1:G4))", "1"),
        ("=COUNT({1,2}+0)", "2"),
        ("=COUNT(ABS({1,2}))", "2"),
    ]);
}

#[test]
fn count_skips_text_boolean_and_error_elements_of_an_array() {
    assert_results(&[
        ("=COUNT({1,\"2\",TRUE,#N/A})", "1"),
        ("=COUNT({\"a\",\"b\"})", "0"),
        ("=COUNT({\"1\",FALSE})", "0"),
        ("=COUNT({#DIV/0!,#VALUE!})", "0"),
    ]);
}

#[test]
fn count_of_a_range_a_reference_and_scalars_keeps_its_result() {
    assert_results(&[
        ("=COUNT(G1:G4)", "1"),
        ("=COUNT(G2)", "1"),
        ("=COUNT(G1,G3,G4)", "0"),
        ("=COUNT(1,\"2\",TRUE)", "3"),
        ("=COUNT(#N/A)", "0"),
        ("=COUNTA(FIND(\"a\",G1:G4))", "4"),
    ]);
}
