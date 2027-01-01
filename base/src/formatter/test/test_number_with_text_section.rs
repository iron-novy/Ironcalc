#![allow(clippy::unwrap_used)]

// IronXL: a number does not use a section with `@`, nor the fourth section, as Excel does. The
// number sections that are left pick the section by the usual rules.

use crate::{
    formatter::{
        dates::DateSystem,
        format::{format_number, format_text_number},
    },
    locale::{get_locale, Locale},
};

fn get_default_locale() -> &'static Locale {
    get_locale("en").unwrap()
}

// Each case is a value, a code, and the text that Excel shows. The cell path and the `TEXT` path
// give the same text.
fn assert_texts(cases: &[(f64, &str, &str)]) {
    let locale = get_default_locale();
    for &(value, code, expected) in cases {
        let cell = format_number(value, code, locale);
        assert_eq!(cell.text, expected, "{value} with {code}");
        assert_eq!(cell.error, None, "{value} with {code}");
        let text = format_text_number(value, code, locale, DateSystem::Date1900);
        assert_eq!(text.text, expected, "TEXT of {value} with {code}");
        assert_eq!(text.error, None, "TEXT of {value} with {code}");
    }
}

#[test]
fn the_only_number_section_before_a_text_section_keeps_the_sign() {
    assert_texts(&[
        (-1.5, "0.00;@", "-1.50"),
        (-1234.5, "#,##0.00;@", "-1,234.50"),
        (-0.5, "0;@", "-1"),
        (-0.4, "0;@", "0"),
        (1.5, "0.00;@", "1.50"),
        (0.0, "0.00;@", "0.00"),
        (-1.5, "\"x\"0.00;@", "-x1.50"),
    ]);
}

#[test]
fn two_number_sections_before_a_text_section_pick_by_the_sign() {
    assert_texts(&[
        (0.0, "0.00;0.0;@", "0.00"),
        (1.5, "0.00;0.0;@", "1.50"),
        (-1.5, "0.00;0.0;@", "1.5"),
    ]);
}

#[test]
fn codes_without_a_number_section_before_the_text_section_keep_their_texts() {
    assert_texts(&[
        (0.5, "@", "0.5"),
        (-0.5, "@", "-0.5"),
        (-1.5, "0.00;(0.00);0;@", "(1.50)"),
        (0.0, "0;-0;;@", ""),
        (2.0, "0;-0;;@", "2"),
        (-2.0, "0;-0;;@", "-2"),
        (-1.5, "0.00;0.0", "1.5"),
        (0.0, "0;0;\"zero\"", "zero"),
    ]);
}

// IronXL: Excel refuses a code with `@` in a section that is not the last, such as `@;@`. `TEXT`
// gives `#VALUE!` for each number with such a code. The cell path gives the General text of the
// number with its sign, as the IronXL display text does for a code that Excel refuses. A code with
// one `@` section is accepted.
#[test]
fn a_code_with_only_text_sections_gives_value_error_in_text() {
    let locale = get_default_locale();
    for &(value, code, cell_text) in &[
        (-1.5, "@;@", "-1.5"),
        (-0.4, "@;@", "-0.4"),
        (-1234.5, "@;@", "-1234.5"),
        (-0.5, "@;@", "-0.5"),
        (0.0, "@;@", "0"),
        (1.5, "@;@", "1.5"),
        (-1.5, "@;@;@", "-1.5"),
        (0.0, "@;@;@", "0"),
        (1.5, "@;@;@", "1.5"),
        (-1.5, "@;@;@;@", "-1.5"),
    ] {
        let cell = format_number(value, code, locale);
        assert_eq!(cell.text, cell_text, "{value} with {code}");
        assert_eq!(cell.error, None, "{value} with {code}");
        let text = format_text_number(value, code, locale, DateSystem::Date1900);
        assert_eq!(text.text, "#VALUE!", "TEXT of {value} with {code}");
        assert_eq!(
            text.error.as_deref(),
            Some("Text placeholder in a wrong place"),
            "TEXT of {value} with {code}"
        );
    }
    for &(value, code) in &[(-1e15, "@;@"), (1.5, "\"x\"@;@"), (-1.5, "@;\"x\"@")] {
        let text = format_text_number(value, code, locale, DateSystem::Date1900);
        assert_eq!(text.text, "#VALUE!", "TEXT of {value} with {code}");
        assert_eq!(
            text.error.as_deref(),
            Some("Text placeholder in a wrong place"),
            "TEXT of {value} with {code}"
        );
    }
    assert_texts(&[(-1.5, "@", "-1.5"), (0.0, "@", "0"), (1.5, "@", "1.5")]);
}

// IronXL: a code with only text sections has no number section. A number shows its General text
// with its sign, and the literal text of the section is not shown, as Excel 16.0 shows 0.5 with
// `"a"@` as `0.5` in the cell and in `TEXT`.
#[test]
fn a_number_with_literal_text_in_the_only_text_section_shows_the_general_text() {
    assert_texts(&[
        (0.5, "\"a\"@", "0.5"),
        (0.0, "\"a\"@", "0"),
        (-0.5, "\"a\"@", "-0.5"),
        (1.5, "\"a\"@", "1.5"),
        (12345.0, "\"a\"@", "12345"),
        (1.5, "@\" b\"", "1.5"),
        (1.5, "[Red]\"a\"@", "1.5"),
    ]);
    let cell = format_number(1.5, "[Red]\"a\"@", get_default_locale());
    assert_eq!(cell.color, None);
    let comma = get_locale("de").unwrap();
    assert_eq!(format_number(0.5, "\"a\"@", comma).text, "0,5");
    let text = format_text_number(-0.5, "\"a\"@", comma, DateSystem::Date1900);
    assert_eq!(text.text, "-0,5");
}

// IronXL: the cell path gives the General text of a number for a code of two or more sections that
// all hold `@` and literal text, as the IronXL display text does for a code that Excel refuses.
#[test]
fn the_cell_path_of_literal_text_in_only_text_sections_gives_the_general_text() {
    let locale = get_default_locale();
    assert_eq!(format_number(1.5, "\"x\"@;@", locale).text, "1.5");
    assert_eq!(format_number(-1.5, "\"x\"@;@", locale).text, "-1.5");
    assert_eq!(format_number(-1.5, "@;\"x\"@", locale).text, "-1.5");
}

// IronXL: Excel refuses a code with a section that holds a date code and `@`, so `TEXT` gives
// `#VALUE!` for a number with it. The cell path shows the General text of the number, as the
// IronXL display text does for a code that Excel refuses.
#[test]
fn a_date_code_and_a_text_section_in_one_section_give_value_error_in_text() {
    let locale = get_default_locale();
    for (value, code, general) in [
        (1.5, "yyyy@", "1.5"),
        (-1.5, "\"d:\"m/d/yyyy @", "-1.5"),
        (0.0, "yyyy@", "0"),
        (0.25, "h:mm @", "0.25"),
        (-1.5, "yyyy@;@", "-1.5"),
    ] {
        let cell = format_number(value, code, locale);
        assert_eq!(cell.text, general, "{value} with {code}");
        assert_eq!(cell.error, None, "{value} with {code}");
        let text = format_text_number(value, code, locale, DateSystem::Date1900);
        assert_eq!(text.text, "#VALUE!", "TEXT of {value} with {code}");
    }
    let mixed = format_text_number(1.5, "0;yyyy@", locale, DateSystem::Date1900);
    assert_eq!(mixed.text, "#VALUE!");
    assert_eq!(
        mixed.error.as_deref(),
        Some("Text placeholder in a wrong place")
    );
}

// IronXL: Excel refuses a code with `@` in a section that is not the last, also after a number
// section, such as `0.00;@;@`. `TEXT` gives `#VALUE!` for each number. The cell path does not use
// a section with `@` for a number, so it keeps the text of the number section.
#[test]
fn a_text_section_before_the_last_section_gives_value_error_in_text() {
    let locale = get_default_locale();
    for (value, code, cell_text) in [
        (-5.0, "0.00;@;@;@", "-5.00"),
        (-1.5, "0.00;(0.00);@;@", "(1.50)"),
        (-1.5, "0.00;@;@", "-1.50"),
        (1.5, "0;@;0", "2"),
    ] {
        let cell = format_number(value, code, locale);
        assert_eq!(cell.text, cell_text, "{value} with {code}");
        assert_eq!(cell.error, None, "{value} with {code}");
        let text = format_text_number(value, code, locale, DateSystem::Date1900);
        assert_eq!(text.text, "#VALUE!", "TEXT of {value} with {code}");
        assert_eq!(
            text.error.as_deref(),
            Some("Text placeholder in a wrong place"),
            "TEXT of {value} with {code}"
        );
    }
}

#[test]
fn a_date_section_before_a_text_section_serves_every_number() {
    let locale = get_default_locale();
    assert_eq!(format_number(1.0, "m/d/yyyy;@", locale).text, "1/1/1900");
    let negative = format_text_number(-1.0, "m/d/yyyy;@", locale, DateSystem::Date1900);
    assert_eq!(negative.text, "#VALUE!");
}

#[test]
fn more_than_four_sections_give_an_error() {
    let locale = get_default_locale();
    let formatted = format_text_number(12.0, "0;0;0;@;0", locale, DateSystem::Date1900);
    assert_eq!(formatted.text, "#VALUE!");
    assert_eq!(formatted.error.as_deref(), Some("Too many parts"));
}
