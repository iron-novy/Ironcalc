#![allow(clippy::unwrap_used)]

// IronXL: TEXT gives #VALUE! for a code that Excel 16.0 refuses for the place of `@` or for the
// count of sections, for each value: a number, a text, a logical value, and an empty cell. An
// error as the value keeps its error. A code that Excel reads keeps its results.

use crate::test::util::new_empty_model;

fn assert_results(cases: &[(String, &str)]) {
    let mut model = new_empty_model();
    model._set("Z1", "abc");
    model._set("Z2", "TRUE");
    model._set("Z3", "1.5");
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

// A code as a text of a formula: each `"` doubles.
fn quoted(code: &str) -> String {
    code.replace('"', "\"\"")
}

const REFUSED: &[&str] = &[
    "0 @",
    "@ 0",
    "0@",
    "#,##0 @",
    "0.00@",
    "0%@",
    "0E+00@",
    "[Red]0 @",
    "\"a\"0\"b\"@",
    "# ?/? @",
    "General @",
    "@ General",
    "yyyy@",
    "@yyyy",
    "hh:mm @",
    "[h] @",
    "@;@",
    "0;0;0;0 @",
    "0;0;@;@",
    "0;@;0",
    "0 @;0",
    "0;0 @",
    "@;0",
    "0;0;0;@;",
    "@;",
    "0;yyyy@",
    "0.00;@;@",
    "0;0;0;0;",
];

#[test]
fn text_gives_value_error_for_each_value_with_a_refused_code() {
    let mut cases = vec![];
    for code in REFUSED {
        let code = quoted(code);
        for value in [
            "1.5", "-1.5", "0", "\"abc\"", "TRUE", "FALSE", "Z1", "Z2", "Z3", "Y1",
        ] {
            cases.push((format!("=TEXT({value},\"{code}\")"), "#VALUE!"));
        }
    }
    assert_results(&cases);
}

#[test]
fn text_gives_value_error_for_each_item_of_an_array_with_a_refused_code() {
    let mut cases = vec![];
    for code in ["0 @", "@;0", "0;0;0;@;"] {
        for item in 1..=4 {
            cases.push((
                format!("=INDEX(TEXT({{1.5,\"abc\",TRUE,\"2\"}},\"{code}\"),1,{item})"),
                "#VALUE!",
            ));
        }
        cases.push((format!("=INDEX(TEXT(Z1:Z3,\"{code}\"),2,1)"), "#VALUE!"));
    }
    assert_results(&cases);
}

#[test]
fn text_keeps_the_error_of_the_value_with_a_refused_code() {
    assert_results(&[
        ("=TEXT(NA(),\"0 @\")".to_string(), "#N/A"),
        ("=TEXT(1/0,\"@;0\")".to_string(), "#DIV/0!"),
        ("=INDEX(TEXT({1,#N/A},\"0 @\"),1,2)".to_string(), "#N/A"),
        // An error as the code gives the error, also for a logical value.
        ("=TEXT(\"abc\",NA())".to_string(), "#N/A"),
        ("=TEXT(TRUE,NA())".to_string(), "TRUE"),
    ]);
}

#[test]
fn text_keeps_its_results_for_a_code_that_excel_reads() {
    let mut cases = vec![];
    for (code, results) in [
        ("@", ["1.5", "-1.5", "0", "abc", "TRUE"]),
        ("\"x\"@", ["1.5", "-1.5", "0", "xabc", "TRUE"]),
        ("@ @", ["1.5", "-1.5", "0", "abc abc", "TRUE"]),
        ("0;@", ["2", "-2", "0", "abc", "TRUE"]),
        ("0;0;@", ["2", "2", "0", "abc", "TRUE"]),
        ("0;0;0;@", ["2", "2", "0", "abc", "TRUE"]),
        ("0;;;@", ["2", "", "", "abc", "TRUE"]),
        ("0.0;@ \"kg\"", ["1.5", "-1.5", "0.0", "abc", "TRUE"]),
        ("\\@0", ["@2", "-@2", "@0", "abc", "TRUE"]),
        ("0\\@", ["2@", "-2@", "0@", "abc", "TRUE"]),
        ("0\"@\"", ["2@", "-2@", "0@", "abc", "TRUE"]),
        ("[Red]@", ["1.5", "-1.5", "0", "abc", "TRUE"]),
        ("0;0;0;0", ["2", "2", "0", "abc", "TRUE"]),
    ] {
        let code = quoted(code);
        for (value, expected) in ["1.5", "-1.5", "0", "\"abc\"", "TRUE"].iter().zip(results) {
            cases.push((format!("=TEXT({value},\"{code}\")"), expected));
        }
    }
    assert_results(&cases);
}
