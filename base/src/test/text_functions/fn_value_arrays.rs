#![allow(clippy::unwrap_used)]
use crate::test::util::new_empty_model;

// IronXL: VALUE gives one number for each element of an array or a range, as in Excel.

// ── VALUE gives one number for each element of an array ───────────────────────

#[test]
fn value_of_an_array_gives_one_number_for_each_element() {
    let mut model = new_empty_model();
    model._set("A1", "=SUM(VALUE({\"1\",\"2\"}))");
    model._set("A2", "=SUMPRODUCT(VALUE({\"1\",\"2\"}))");
    model._set("A3", "=INDEX(VALUE({\"1\",\"2\"}),1,2)");
    model._set("A4", "=INDEX(VALUE({\"1\";\"3\"}),2,1)");
    model._set("A5", "=ROWS(VALUE({\"1\";\"2\";\"3\"}))");
    model._set("A6", "=COLUMNS(VALUE({\"1\",\"2\"}))");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "3");
    assert_eq!(model._get_text("A2"), "3");
    assert_eq!(model._get_text("A3"), "2");
    assert_eq!(model._get_text("A4"), "3");
    assert_eq!(model._get_text("A5"), "3");
    assert_eq!(model._get_text("A6"), "2");
}

#[test]
fn value_of_an_array_spills_the_numbers() {
    let mut model = new_empty_model();
    model._set("A1", "=VALUE({\"1\",\"2\"})");
    model.evaluate();
    // The formula cell gives the top-left value.
    assert_eq!(model._get_text("A1"), "1");
    assert_eq!(model._get_text("B1"), "2");
}

// ── Each text element uses the scalar VALUE parse ─────────────────────────────

#[test]
fn value_text_elements_use_the_scalar_parse() {
    let mut model = new_empty_model();
    model._set("A1", "=SUM(VALUE({\" 1/2/2020 \",\"2-Jan-2020\"}))");
    model._set("A2", "=INDEX(VALUE({\"12:00\",\"1/2/2020 12:00\"}),1,2)");
    model._set("A3", "=INDEX(VALUE({\"12:00\",\"50%\"}),1,1)");
    model._set("A4", "=INDEX(VALUE({\"1\",\"50%\"}),1,2)");
    model._set("A5", "=INDEX(VALUE({\"$1,000\",\"Jan 2, 2020\"}),1,1)");
    model._set("A6", "=INDEX(VALUE({\"$1,000\",\"Jan 2, 2020\"}),1,2)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "87664");
    assert_eq!(model._get_text("A2"), "43832.5");
    assert_eq!(model._get_text("A3"), "0.5");
    assert_eq!(model._get_text("A4"), "0.5");
    assert_eq!(model._get_text("A5"), "1000");
    assert_eq!(model._get_text("A6"), "43832");
}

#[test]
fn value_each_element_equals_the_scalar_value_of_the_same_text() {
    let texts = [
        "1",
        "12:00",
        " 1/2/2020 ",
        "2-Jan-2020",
        "1/2/2020 12:00",
        "50%",
        "$1,000",
        "1E3",
        "abc",
        "",
    ];
    let mut model = new_empty_model();
    for (i, text) in texts.iter().enumerate() {
        let row = i + 1;
        model._set(&format!("A{row}"), &format!("=VALUE(\"{text}\")"));
        model._set(
            &format!("B{row}"),
            &format!("=INDEX(VALUE({{\"x\",\"{text}\"}}),1,2)"),
        );
    }
    model.evaluate();
    for (i, text) in texts.iter().enumerate() {
        let row = i + 1;
        assert_eq!(
            model._get_text(&format!("B{row}")),
            model._get_text(&format!("A{row}")),
            "text {text:?}"
        );
    }
    assert_eq!(model._get_text("A1"), "1");
    assert_eq!(model._get_text("A9"), "#VALUE!");
}

#[test]
fn value_text_elements_use_the_date_system_of_the_workbook() {
    let mut model = new_empty_model();
    model.set_date_1904(true);
    model._set("A1", "=SUM(VALUE({\"2-Jan-2020\"}))");
    model._set("A2", "=INDEX(VALUE({\"1\",\" 1/2/2020 \"}),1,2)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "42370");
    assert_eq!(model._get_text("A2"), "42370");
}

// ── Each non-text element follows the scalar VALUE rule ───────────────────────

#[test]
fn value_non_text_elements_follow_the_scalar_rule() {
    let mut model = new_empty_model();
    for k in 1..=5 {
        model._set(
            &format!("A{k}"),
            &format!("=INDEX(VALUE({{\"1\",TRUE,\"a\",#N/A,5}}),1,{k})"),
        );
    }
    model._set("B1", "=SUM(VALUE({\"1\",#N/A}))");
    model._set("B2", "=SUM(VALUE({\"1\",\"a\"}))");
    model._set("B3", "=INDEX(VALUE({FALSE,\"2\"}),1,1)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "1");
    assert_eq!(model._get_text("A2"), "#VALUE!");
    assert_eq!(model._get_text("A3"), "#VALUE!");
    assert_eq!(model._get_text("A4"), "#N/A");
    assert_eq!(model._get_text("A5"), "5");
    assert_eq!(model._get_text("B1"), "#N/A");
    assert_eq!(model._get_text("B2"), "#VALUE!");
    assert_eq!(model._get_text("B3"), "#VALUE!");
}

// ── VALUE gives one number for each cell of a range ───────────────────────────

#[test]
fn value_of_a_range_gives_one_number_for_each_cell() {
    let mut model = new_empty_model();
    model._set("Z1", "1");
    model.update_cell_with_text(0, 2, 26, "2").unwrap();
    model.update_cell_with_text(0, 3, 26, "1/2/2020").unwrap();
    model._set("Z5", "TRUE");
    model._set("Z6", "=1/0");
    model._set("A1", "=SUM(VALUE(Z1:Z3))");
    model._set("A2", "=ROWS(VALUE(Z1:Z4))");
    model._set("A3", "=INDEX(VALUE(Z1:Z4),4)");
    model._set("A4", "=INDEX(VALUE(Z1:Z6),5)");
    model._set("A5", "=INDEX(VALUE(Z1:Z6),6)");
    model._set("C1", "=VALUE(Z1:Z3)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "43835");
    // Z4 is empty: its number is 0.
    assert_eq!(model._get_text("A2"), "4");
    assert_eq!(model._get_text("A3"), "0");
    assert_eq!(model._get_text("A4"), "#VALUE!");
    assert_eq!(model._get_text("A5"), "#DIV/0!");
    // The formula cell gives the top-left value and spills the others.
    assert_eq!(model._get_text("C1"), "1");
    assert_eq!(model._get_text("C2"), "2");
    assert_eq!(model._get_text("C3"), "43832");
}

#[test]
fn value_of_a_range_follows_a_change_of_the_range() {
    let mut model = new_empty_model();
    model._set("Z1", "1");
    model.update_cell_with_text(0, 2, 26, "2").unwrap();
    model.update_cell_with_text(0, 3, 26, "1/2/2020").unwrap();
    model._set("A1", "=SUM(VALUE(Z1:Z3))");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "43835");
    model._set("Z1", "10");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "43844");
}

// ── Scalar VALUE keeps its results ────────────────────────────────────────────

#[test]
fn value_of_a_scalar_keeps_its_result() {
    let mut model = new_empty_model();
    model._set("Z1", "7");
    model._set("A1", "=VALUE(\"1\")");
    model._set("A2", "=VALUE(\"12:00\")");
    model._set("A3", "=VALUE(\" 1/2/2020 \")");
    model._set("A4", "=VALUE(TRUE)");
    model._set("A5", "=VALUE(\"abc\")");
    model._set("A6", "=VALUE(Z1)");
    model._set("A7", "=VALUE(Z4)");
    model._set("A8", "=VALUE(NA())");
    model._set("A9", "=VALUE(5)");
    model._set("A10", "=VALUE()");
    model._set("A11", "=VALUE(\"1\",\"2\")");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "1");
    assert_eq!(model._get_text("A2"), "0.5");
    assert_eq!(model._get_text("A3"), "43832");
    assert_eq!(model._get_text("A4"), "#VALUE!");
    assert_eq!(model._get_text("A5"), "#VALUE!");
    assert_eq!(model._get_text("A6"), "7");
    assert_eq!(model._get_text("A7"), "0");
    assert_eq!(model._get_text("A8"), "#N/A");
    assert_eq!(model._get_text("A9"), "5");
    assert_eq!(model._get_text("A10"), "#ERROR!");
    assert_eq!(model._get_text("A11"), "#ERROR!");
}

#[test]
fn value_of_a_lambda_keeps_its_error() {
    let mut model = new_empty_model();
    model._set("A1", "=VALUE(LAMBDA(x,x))");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#N/IMPL!");
}
