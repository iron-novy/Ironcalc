#![allow(clippy::unwrap_used)]

// IronXL: Excel 16.0 reads `@` only in the last section of a code, with literal parts only. A
// section with `@` and a number or a date code, a section with `@` that a `;` ends, and a code
// with more than 4 sections are refused, for each value.

use crate::{
    formatter::{
        dates::DateSystem,
        format::{format_number, format_text_number, is_refused_text_function_code, section_count},
        parser::Parser,
    },
    locale::get_locale,
};

fn parts(code: &str) -> Parser {
    let mut parser = Parser::new(code);
    parser.parse();
    parser
}

fn has_misplaced_text_placeholder(code: &str) -> bool {
    parts(code)
        .parts
        .iter()
        .any(|part| part.is_misplaced_text_placeholder())
}

// The rule (a): a section with `@` and a number or a date code.
const WITH_A_CODE: &[&str] = &[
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
    "0;yyyy@",
    "0;0 @",
    "0;0;0;0 @",
    "0 @;0",
    "0,@",
    ".0@",
    "?/8 @",
    "ss.0 @",
];

// The rule (b): `@` in a section that is not the last.
const BEFORE_THE_LAST: &[&str] = &["@;0", "0;@;0", "@;@", "0;0;@;@", "@;", "0.00;@;@"];

// The rule (c): more than 4 sections. The final `;` counts.
const TOO_MANY_SECTIONS: &[&str] = &["0;0;0;@;", "0;0;0;0;", "0;0;0;0;0"];

// The rule (d): `@` only in the last section, with literal parts only. A quoted `"@"` and an
// escaped `\@` are literal text in a number section.
const VALID: &[&str] = &[
    "@",
    "0;@",
    "0;0;@",
    "0;0;0;@",
    "0;;;@",
    "0;\"x\"@",
    "\"x\"@",
    "0.0;@ \"kg\"",
    "[Red]@",
    "@ @",
    "*x@",
    "_)@",
    "[$€]@",
    "0\"@\"",
    "\\@0",
    "0\\@",
    "0;0;0;0",
    "0;0;0;",
];

#[test]
fn a_section_with_a_text_placeholder_and_a_code_is_an_error() {
    for code in WITH_A_CODE {
        let parser = parts(code);
        assert!(
            parser.parts.iter().any(|part| part.is_error()),
            "{code} has an error section"
        );
        assert!(has_misplaced_text_placeholder(code), "{code}");
        assert!(is_refused_text_function_code(code), "{code}");
    }
}

#[test]
fn a_text_placeholder_before_the_last_section_is_an_error() {
    for code in BEFORE_THE_LAST {
        assert!(has_misplaced_text_placeholder(code), "{code}");
        assert!(is_refused_text_function_code(code), "{code}");
    }
    // The first section of `@;0` is the error; the second section is a number section.
    let parser = parts("@;0");
    assert!(parser.parts[0].is_misplaced_text_placeholder());
    assert!(!parser.parts[1].is_error());
}

#[test]
fn a_code_with_more_than_four_sections_is_refused() {
    assert_eq!(section_count("0;0;0;@;"), 5);
    assert_eq!(section_count("0;0;0;0;"), 5);
    assert_eq!(section_count("0;0;0;\";\"@"), 4);
    assert_eq!(section_count(r"0;0;0;\;@"), 4);
    for code in TOO_MANY_SECTIONS {
        assert!(is_refused_text_function_code(code), "{code}");
    }
    // The parser keeps no part after the final `;`.
    assert_eq!(parts("0;0;0;0;").parts.len(), 4);
    assert!(!has_misplaced_text_placeholder("0;0;0;0;"));
}

#[test]
fn a_text_placeholder_in_the_last_section_with_literals_is_valid() {
    for code in VALID {
        let parser = parts(code);
        assert!(
            parser.parts.iter().all(|part| !part.is_error()),
            "{code} has no error section"
        );
        assert!(!is_refused_text_function_code(code), "{code}");
    }
}

#[test]
fn another_error_is_not_a_misplaced_text_placeholder() {
    // A second `General` and a digit with `General` are errors of their own. They stay lazy.
    for code in ["General General", "0 General", "[=5]\"five\";[<>abc]0"] {
        let parser = parts(code);
        assert!(parser.parts.iter().any(|part| part.is_error()), "{code}");
        assert!(!has_misplaced_text_placeholder(code), "{code}");
        assert!(!is_refused_text_function_code(code), "{code}");
    }
}

#[test]
fn text_of_a_number_with_a_refused_code_gives_value_error() {
    let locale = get_locale("en").unwrap();
    for code in WITH_A_CODE
        .iter()
        .chain(BEFORE_THE_LAST)
        .chain(TOO_MANY_SECTIONS)
    {
        for value in [1.5, -1.5, 0.0] {
            let text = format_text_number(value, code, locale, DateSystem::Date1900);
            assert_eq!(text.text, "#VALUE!", "TEXT of {value} with {code}");
            assert!(text.error.is_some(), "TEXT of {value} with {code}");
        }
    }
}

// The cell path does not use a section with `@` for a number. A code with no other section
// shows the General text, as before.
#[test]
fn the_cell_path_keeps_its_text_for_a_refused_code() {
    let locale = get_locale("en").unwrap();
    for (value, code, expected) in [
        (1.5, "0 @", "1.5"),
        (-1.5, "0.00@", "-1.5"),
        (1.5, "General @", "1.5"),
        (1.5, "# ?/? @", "1.5"),
        (1.5, "yyyy@", "1.5"),
        (1.5, "@;0", "2"),
        (-1.5, "@;0", "-2"),
        (1.5, "0;@;0", "2"),
        (-1.5, "0 @;0", "-2"),
        (1.5, "0;0;0;@;", "2"),
    ] {
        let cell = format_number(value, code, locale);
        assert_eq!(cell.text, expected, "{value} with {code}");
        assert_eq!(cell.error, None, "{value} with {code}");
    }
}
