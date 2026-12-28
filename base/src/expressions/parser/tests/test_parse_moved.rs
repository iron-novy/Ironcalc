// IronXL: `Parser::parse_moved` gives the tree that `Parser::parse` gives, in each cell.

use std::collections::HashMap;

use crate::expressions::{
    lexer::LexerMode,
    parser::{tests::utils::new_parser, Parser},
    types::CellReferenceRC,
};
use crate::language::get_default_language;
use crate::locale::get_default_locale;

fn at(sheet: &str, row: i32, column: i32) -> CellReferenceRC {
    CellReferenceRC {
        sheet: sheet.to_string(),
        row,
        column,
    }
}

fn parser<'a>() -> Parser<'a> {
    let names = vec![("Rate".to_string(), None, "Sheet1!$B$1".to_string())];
    new_parser(
        vec!["Sheet1".to_string(), "Sheet2".to_string()],
        names,
        HashMap::new(),
    )
}

#[test]
fn a_moved_tree_is_the_tree_of_a_new_parse_in_each_cell() {
    let formulas = [
        "A1",
        "$A$1+B$2*$C3",
        "SUM(A1:B10)/2",
        "B10:A1",
        "A1:B2:C3",
        "-A1%",
        "\"x\"&A1",
        "A1>=B1",
        "2^A1",
        "#N/A",
        "IF(A1,,B1)",
        "TRUE",
        "Sheet2!A1+Sheet2!$B$1:C3",
        "E:E",
        "3:5",
        "Rate*A1",
        "SUM(A1",
        "@A1:A3",
        "A1#",
        "Sheet1:Sheet2!A1",
        "LAMBDA(x,x+A1)(2)",
        "Missing",
    ];
    let cells = [
        at("Sheet1", 1, 1),
        at("Sheet1", 5, 3),
        at("Sheet1", 1_048_576, 16_384),
        at("Sheet1", 2, 1),
        at("Sheet2", 7, 2),
        at("Sheet2", 1, 9),
    ];
    for formula in formulas {
        let mut moving = parser();
        for cell in &cells {
            let expected = parser().parse(formula, cell);
            assert_eq!(
                moving.parse_moved(formula, cell),
                expected,
                "{formula} at {}!R{}C{}",
                cell.sheet,
                cell.row,
                cell.column
            );
        }
    }
}

#[test]
fn only_a_tree_of_values_references_operators_and_functions_is_kept() {
    let mut p = parser();
    for (formula, kept) in [
        ("SUM(A1:B2)*-C3&\"x\"", true),
        ("Rate", false),
        ("SUM(A1", false),
        ("@A1:A3", false),
        ("Sheet1:Sheet2!A1", false),
        ("Missing", false),
    ] {
        p.parse_moved(formula, &at("Sheet1", 1, 1));
        assert_eq!(p.moved.is_some(), kept, "{formula}");
    }
    p.set_lexer_mode(LexerMode::R1C1);
    p.parse_moved("R[1]C[1]", &at("Sheet1", 1, 1));
    assert!(p.moved.is_none(), "R1C1 mode");
    p.set_lexer_mode(LexerMode::A1);
    p.parse_moved("SUM(Table1[@Jan])", &at("Sheet1", 1, 1));
    assert!(p.moved.is_none(), "a structured reference");
}

#[test]
fn each_setter_forgets_the_last_tree() {
    let setters: [fn(&mut Parser); 7] = [
        |p| p.set_lexer_mode(LexerMode::A1),
        |p| p.set_locale(get_default_locale()),
        |p| p.set_language(get_default_language()),
        |p| p.set_worksheets_and_names(vec!["Sheet1".to_string()], vec![]),
        |p| p.set_workbook_names_only(false),
        |p| p.set_tables(HashMap::new()),
        |p| p.set_defined_name_formula(false),
    ];
    for set in setters {
        let mut p = parser();
        p.parse_moved("A1", &at("Sheet1", 1, 1));
        assert!(p.moved.is_some());
        set(&mut p);
        assert!(p.moved.is_none());
    }
}

#[test]
fn a_change_of_the_sheets_gives_the_tree_of_a_new_parse() {
    let mut p = parser();
    p.parse_moved("A1", &at("Sheet2", 1, 1));
    let sheets = vec!["Sheet2".to_string(), "Sheet1".to_string()];
    p.set_worksheets_and_names(sheets.clone(), vec![]);
    let mut expected = parser();
    expected.set_worksheets_and_names(sheets, vec![]);
    assert_eq!(
        p.parse_moved("A1", &at("Sheet2", 2, 1)),
        expected.parse("A1", &at("Sheet2", 2, 1))
    );
}
