#![allow(clippy::unwrap_used)]

//! IronXL: SUBTOTAL from 101 to 111 skips a hidden row, as Excel does. SUBTOTAL from 1 to 11 counts a hidden row.
//! Every function number skips a row that a table filter hides.

use crate::model::Model;
use crate::test::util::new_empty_model;
use crate::types::{Table, TableColumn, TableStyleInfo};

/// The function numbers that this file reads, in the cells B1 to B6.
const FORMULAS: [(&str, &str); 6] = [
    ("B1", "=SUBTOTAL(10,A1:A3)"),
    ("B2", "=SUBTOTAL(11,A1:A3)"),
    ("B3", "=SUBTOTAL(110,A1:A3)"),
    ("B4", "=SUBTOTAL(111,A1:A3)"),
    ("B5", "=SUBTOTAL(9,A1:A3)"),
    ("B6", "=SUBTOTAL(109,A1:A3)"),
];

/// A1:A3 = 1, 2, 3 and the SUBTOTAL formulas of `FORMULAS`.
fn model_with_values<'a>() -> Model<'a> {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("A3", "3");
    for (reference, formula) in FORMULAS {
        model._set(reference, formula);
    }
    model
}

/// A table `T` on Sheet1!A1:A3, with no header row and no totals row.
fn table(has_filters: bool) -> Table {
    Table {
        name: "T".to_string(),
        display_name: "T".to_string(),
        sheet_name: "Sheet1".to_string(),
        reference: "A1:A3".to_string(),
        totals_row_count: 0,
        header_row_count: 0,
        header_row_dxf_id: None,
        data_dxf_id: None,
        totals_row_dxf_id: None,
        columns: vec![TableColumn {
            id: 1,
            name: "V".to_string(),
            ..Default::default()
        }],
        style_info: TableStyleInfo::default(),
        has_filters,
    }
}

/// The texts of B1 to B6 after an evaluation.
fn results(model: &mut Model) -> Vec<String> {
    model.evaluate();
    FORMULAS
        .iter()
        .map(|(reference, _)| model._get_text(reference))
        .collect()
}

#[test]
fn no_hidden_row_counts_every_row() {
    let mut model = model_with_values();
    assert_eq!(
        results(&mut model),
        ["1", "0.666666667", "1", "0.666666667", "6", "6"]
    );
}

#[test]
fn a_hidden_row_outside_a_table_is_skipped_by_110_and_111() {
    let mut model = model_with_values();
    model.set_row_hidden(0, 2, true).unwrap();
    // VAR.S(1,3) = 2 and VAR.P(1,3) = 1. The function numbers 10, 11 and 9 count the hidden row.
    assert_eq!(
        results(&mut model),
        ["1", "0.666666667", "2", "1", "6", "4"]
    );
}

#[test]
fn a_shown_row_is_counted_again() {
    let mut model = model_with_values();
    model.set_row_hidden(0, 2, true).unwrap();
    model.evaluate();
    model.set_row_hidden(0, 2, false).unwrap();
    assert_eq!(
        results(&mut model),
        ["1", "0.666666667", "1", "0.666666667", "6", "6"]
    );
}

#[test]
fn a_hidden_row_in_a_table_without_filters_is_skipped_by_110_and_111() {
    let mut model = model_with_values();
    model.add_tables(vec![table(false)]);
    model.set_row_hidden(0, 2, true).unwrap();
    assert_eq!(
        results(&mut model),
        ["1", "0.666666667", "2", "1", "6", "4"]
    );
}

#[test]
fn a_row_that_a_table_filter_hides_is_skipped_by_every_function_number() {
    let mut model = model_with_values();
    model.add_tables(vec![table(true)]);
    model.set_row_hidden(0, 2, true).unwrap();
    assert_eq!(results(&mut model), ["2", "1", "2", "1", "4", "4"]);
}
