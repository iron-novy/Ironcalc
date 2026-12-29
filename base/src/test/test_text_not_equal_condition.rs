#![allow(clippy::unwrap_used)]

// IronXL: TEXT reads the condition `<>` (not equal), as Excel 16.0 does. A section that `<>`
// picks shows the value with its sign, so `=TEXT(-3,"[=5]""five"";[<>5]0")` gives `-3`.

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
fn text_reads_a_not_equal_condition_as_excel_does() {
    assert_results(&[
        ("=TEXT(6,\"[=5]\"\"five\"\";[<>5]0\")", "6"),
        ("=TEXT(5,\"[=5]\"\"five\"\";[<>5]0\")", "five"),
        ("=TEXT(-3,\"[=5]\"\"five\"\";[<>5]0\")", "-3"),
        ("=TEXT(5,\"[<>5]0;\"\"other\"\"\")", "other"),
        ("=TEXT(7,\"[<>5]0;\"\"other\"\"\")", "7"),
    ]);
}

#[test]
fn text_keeps_the_absolute_value_in_a_section_that_another_condition_picks() {
    assert_results(&[
        ("=TEXT(-5,\"[<0]0;0\")", "5"),
        ("=TEXT(-5,\"[>=0]0;[<0]\"\"n\"\"0\")", "n5"),
    ]);
}

#[test]
fn text_gives_value_for_a_broken_not_equal_condition() {
    assert_results(&[
        ("=TEXT(5,\"[<>abc]0\")", "#VALUE!"),
        ("=TEXT(5,\"[><5]0\")", "#VALUE!"),
    ]);
}
