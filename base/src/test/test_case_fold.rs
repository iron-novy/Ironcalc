#![allow(clippy::unwrap_used)]

//! IronXL: sheet names match by the simple case fold of `case_fold`, as in Excel. So `Straße` and `STRASSE` are two
//! sheets, `STRAßE` is the name of `Straße`, and `πωλήσεισ` is the name of `ΠΩΛΉΣΕΙΣ`.

use crate::case_fold::{fold, same_folded};
use crate::model::Model;
use crate::test::util::new_empty_model;
use crate::types::{Table, TableColumn, TableStyleInfo};

/// A model with the sheets `first` and `second`, and A1 = 7 on `first` and A1 = 9 on `second`.
fn two_sheets<'a>(first: &str, second: &str) -> Model<'a> {
    let mut model = new_empty_model();
    model.rename_sheet_by_index(0, first).unwrap();
    model.add_sheet(second).unwrap();
    model.set_user_input(0, 1, 1, "7".to_string()).unwrap();
    model.set_user_input(1, 1, 1, "9".to_string()).unwrap();
    model
}

/// The text of `formula` in Z1 of the first sheet of `model`.
fn text(model: &mut Model, formula: &str) -> String {
    model.set_user_input(0, 1, 26, formula.to_string()).unwrap();
    model.evaluate();
    model._get_text_at(0, 1, 26)
}

#[test]
fn the_fold_maps_one_character_to_one_character() {
    assert_eq!(fold('A'), 'a');
    assert_eq!(fold('a'), 'a');
    assert_eq!(fold('1'), '1');
    // The upper case of ß is SS, two characters, so the fold keeps ß.
    assert_eq!(fold('ß'), 'ß');
    assert_eq!(fold('ẞ'), 'ß');
    assert_eq!(fold('ς'), 'σ');
    assert_eq!(fold('Σ'), 'σ');
    assert_eq!(fold('σ'), 'σ');
    // The lower case of İ is i and a combining dot, two characters, so the fold keeps İ.
    assert_eq!(fold('İ'), 'İ');
    assert_eq!(fold('ı'), 'i');
    assert_eq!(fold('\u{212A}'), 'k');
    assert_eq!(fold('ǅ'), 'ǆ');
}

#[test]
fn two_names_match_when_each_pair_of_characters_has_the_same_fold() {
    assert!(same_folded("Data", "DATA"));
    assert!(same_folded("Straße", "STRAßE"));
    assert!(same_folded("Straße", "STRAẞE"));
    assert!(same_folded("ΠΩΛΉΣΕΙΣ", "πωλήσεισ"));
    assert!(same_folded("ΠΩΛΉΣΕΙΣ", "πωλήσεις"));
    assert!(same_folded("", ""));
    assert!(!same_folded("Straße", "STRASSE"));
    assert!(!same_folded("Straße", "Strasse"));
    assert!(!same_folded("İ", "i"));
    assert!(!same_folded("Data", "Data1"));
    assert!(!same_folded("Data1", "Data"));
}

#[test]
fn an_insert_accepts_straße_and_strasse_and_refuses_a_name_that_matches() {
    let mut model = two_sheets("Straße", "STRASSE");
    assert_eq!(model.workbook.get_worksheet_names(), ["Straße", "STRASSE"]);
    for name in ["STRAßE", "straße", "STRAẞE", "strasse", "Strasse"] {
        assert_eq!(
            model.add_sheet(name),
            Err("A worksheet already exists with that name".to_string()),
            "{name}"
        );
    }
    let mut model = two_sheets("STRASSE", "Straße");
    assert_eq!(model.workbook.get_worksheet_names(), ["STRASSE", "Straße"]);
    let mut other = new_empty_model();
    other.rename_sheet_by_index(0, "Data").unwrap();
    assert_eq!(
        other.add_sheet("DATA"),
        Err("A worksheet already exists with that name".to_string())
    );
    assert!(model.add_sheet("Other").is_ok());
}

#[test]
fn a_rename_refuses_a_name_that_matches_another_sheet() {
    let mut model = two_sheets("Straße", "Other");
    assert_eq!(
        model.rename_sheet_by_index(1, "straße"),
        Err("Sheet already exists: 'straße'.".to_string())
    );
    assert_eq!(model.rename_sheet_by_index(1, "STRASSE"), Ok(()));
    // A change of case on the same sheet is allowed.
    assert_eq!(model.rename_sheet_by_index(1, "Strasse"), Ok(()));
    assert_eq!(model.rename_sheet_by_index(0, "STRAẞE"), Ok(()));
    assert_eq!(model.workbook.get_worksheet_names(), ["STRAẞE", "Strasse"]);
}

#[test]
fn the_lookup_of_the_model_finds_the_sheet_that_the_fold_matches() {
    let model = two_sheets("Straße", "STRASSE");
    assert_eq!(model.get_sheet_index_by_name("STRASSE"), Some(1));
    assert_eq!(model.get_sheet_index_by_name("strasse"), Some(1));
    assert_eq!(model.get_sheet_index_by_name("Straße"), Some(0));
    assert_eq!(model.get_sheet_index_by_name("STRAßE"), Some(0));
    assert_eq!(model.get_sheet_index_by_name("Strase"), None);
    let model = two_sheets("Other", "ΠΩΛΉΣΕΙΣ");
    assert_eq!(model.get_sheet_index_by_name("πωλήσεισ"), Some(1));
    assert_eq!(model.get_sheet_index_by_name("πωλήσεις"), Some(1));
}

#[test]
fn a_formula_finds_the_sheet_that_its_name_matches() {
    let mut model = two_sheets("Straße", "STRASSE");
    assert_eq!(text(&mut model, "=STRASSE!A1"), "9");
    assert_eq!(text(&mut model, "=strasse!A1"), "9");
    assert_eq!(text(&mut model, "=Straße!A1"), "7");
    assert_eq!(text(&mut model, "=STRAßE!A1"), "7");
    assert_eq!(text(&mut model, "=SUM(STRASSE!A1:A2)"), "9");
    assert_eq!(text(&mut model, "=INDIRECT(\"STRASSE!A1\")"), "9");
    assert_eq!(text(&mut model, "=INDIRECT(\"strasse!A1\")"), "9");
    assert_eq!(text(&mut model, "=INDIRECT(\"Straße!A1\")"), "7");
    assert_eq!(text(&mut model, "=SHEET(\"STRASSE\")"), "2");
    assert_eq!(text(&mut model, "=SHEET(\"straße\")"), "1");
}

#[test]
fn a_defined_name_finds_the_sheet_that_its_name_matches() {
    let mut model = two_sheets("Straße", "STRASSE");
    for result in model.add_defined_names(&[
        ("Global", None, "STRASSE!$A$1"),
        ("Local", Some(1), "STRASSE!$A$1"),
        ("Local", Some(0), "Straße!$A$1"),
    ]) {
        result.unwrap();
    }
    assert_eq!(text(&mut model, "=Global"), "9");
    assert_eq!(text(&mut model, "=STRASSE!Local"), "9");
    assert_eq!(text(&mut model, "=strasse!Local"), "9");
    assert_eq!(text(&mut model, "=STRAßE!Local"), "7");
}

#[test]
fn a_prefix_with_a_final_sigma_finds_the_sheet() {
    let mut model = two_sheets("Other", "ΠΩΛΉΣΕΙΣ");
    assert_eq!(text(&mut model, "=πωλήσεισ!A1"), "9");
    assert_eq!(text(&mut model, "=πωλήσεις!A1"), "9");
    assert_eq!(text(&mut model, "=ΠΩΛΉΣΕΙΣ!A1"), "9");
    assert_eq!(text(&mut model, "=INDIRECT(\"πωλήσεισ!A1\")"), "9");
    assert_eq!(text(&mut model, "=SHEET(\"πωλήσεισ\")"), "2");
}

#[test]
fn a_rename_changes_only_the_prefixes_of_the_renamed_sheet() {
    let mut model = two_sheets("Straße", "STRASSE");
    model
        .set_user_input(0, 1, 26, "=STRASSE!A1".to_string())
        .unwrap();
    model
        .set_user_input(0, 2, 26, "=Straße!A1".to_string())
        .unwrap();
    model.rename_sheet_by_index(1, "Data").unwrap();
    model.evaluate();
    assert_eq!(
        model.get_cell_formula(0, 1, 26).unwrap().unwrap(),
        "=Data!A1"
    );
    assert_eq!(
        model.get_cell_formula(0, 2, 26).unwrap().unwrap(),
        "=Straße!A1"
    );
    assert_eq!(model._get_text_at(0, 1, 26), "9");
    assert_eq!(model._get_text_at(0, 2, 26), "7");
}

#[test]
fn a_copy_gets_a_name_that_matches_no_sheet() {
    let mut model = two_sheets("ẞ", "ß (1)");
    // `ẞ (1)` matches `ß (1)` by the fold, so the copy takes the next number. The copy goes after its source.
    assert_eq!(model.duplicate_sheet(0), Ok(("ẞ (2)".to_string(), 1)));
    let mut model = two_sheets("Straße", "STRASSE (1)");
    assert_eq!(model.duplicate_sheet(0), Ok(("Straße (1)".to_string(), 1)));
}

#[test]
fn a_new_sheet_gets_a_name_that_matches_no_sheet() {
    let mut model = two_sheets("sheet1", "SHEET2");
    assert_eq!(model.new_sheet(), ("Sheet3".to_string(), 2));
}

/// A table `Data` in A1:B3 of `sheet`, with the columns `Q` and `R`.
fn table(sheet: &str) -> Table {
    Table {
        name: "Data".to_string(),
        display_name: "Data".to_string(),
        sheet_name: sheet.to_string(),
        reference: "A1:B3".to_string(),
        totals_row_count: 0,
        header_row_count: 1,
        header_row_dxf_id: None,
        data_dxf_id: None,
        totals_row_dxf_id: None,
        columns: ["Q", "R"]
            .iter()
            .enumerate()
            .map(|(id, name)| TableColumn {
                id: id as u32 + 1,
                name: name.to_string(),
                ..Default::default()
            })
            .collect(),
        style_info: TableStyleInfo::default(),
        has_filters: false,
    }
}

#[test]
fn a_reference_without_a_table_name_finds_the_table_of_the_sheet_by_the_fold() {
    let mut model = new_empty_model();
    model.rename_sheet_by_index(0, "ΠΩΛΉΣΕΙΣ").unwrap();
    model.add_tables(vec![table("πωλήσεισ")]);
    for (row, column, input) in [
        (1, 1, "Q"),
        (1, 2, "R"),
        (2, 1, "5"),
        (2, 2, "=[@Q]*2"),
        (3, 1, "6"),
        (3, 2, "=[@Q]*2"),
    ] {
        model
            .set_user_input(0, row, column, input.to_string())
            .unwrap();
    }
    model.evaluate();
    assert_eq!(model._get_text_at(0, 2, 2), "10");
    assert_eq!(model._get_text_at(0, 3, 2), "12");
}
