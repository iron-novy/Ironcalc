#![allow(clippy::unwrap_used)]

use crate::{
    formatter::format::format_number,
    locale::{get_locale, Locale},
};

fn get_default_locale() -> &'static Locale {
    get_locale("en").unwrap()
}

// IronXL: each case is a value, a code, and the text that Excel shows.
fn assert_texts(cases: &[(f64, &str, &str)]) {
    let locale = get_default_locale();
    for &(value, code, expected) in cases {
        let formatted = format_number(value, code, locale);
        assert_eq!(formatted.text, expected, "{value} with {code}");
        assert_eq!(formatted.error, None, "{value} with {code}");
    }
}

#[test]
fn point_before_the_first_digit_is_the_decimal_point() {
    assert_texts(&[
        (0.5, ".0", ".5"),
        (1.5, ".0", "1.5"),
        (-0.5, ".0", "-.5"),
        (0.05, ".0", ".1"),
        (0.96, ".0", "1.0"),
        (12.34, ".00", "12.34"),
        (1234.5, ".0", "1234.5"),
        (0.0, ".0", ".0"),
        (0.5, ".#", ".5"),
        (0.5, ".?", ".5"),
        (-0.5, ".0;.0", ".5"),
        (0.5, "\"x\".0", "x.5"),
        (-0.5, "\"x\".0", "-x.5"),
        (0.5, ".0%", "50.0%"),
        (0.5, "$.00", "$.50"),
    ]);
}

#[test]
fn point_without_digits_after_it_stays() {
    assert_texts(&[
        (5.0, "0.", "5."),
        (5.0, "#.", "5."),
        (-5.0, "0.", "-5."),
        (0.0, "#.", "."),
        (0.0, "0.", "0."),
        (5.5, "0.", "6."),
        (1234.0, "#,##0.", "1,234."),
        (5.0, "0.\"x\"", "5.x"),
        (0.5, "0.%", "50.%"),
        (-5.0, "0.;(0.)", "(5.)"),
    ]);
}

#[test]
fn point_before_question_marks_without_digits_stays() {
    assert_texts(&[
        (5.0, "0.?", "5. "),
        (5.0, "0.??", "5.  "),
        (0.0, "#.?", ". "),
        (-5.0, "0.?", "-5. "),
        (0.05, "0.?%", "5. %"),
        (5.0, "0.?E+0", "5. E+0"),
        (5.0, "0.?#", "5. "),
        (-5.0, "0.?;(0.?)", "(5. )"),
    ]);
}

#[test]
fn point_before_question_marks_with_digits_does_not_change() {
    assert_texts(&[
        (5.3, "0.?", "5.3"),
        (5.5, "0.??", "5.5 "),
        (5.0, "0.#?", "5. "),
        (5.0, "0.0?", "5.0 "),
        (0.5, ".?", ".5"),
    ]);
}

#[test]
fn point_before_question_marks_uses_the_decimal_separator_of_the_locale() {
    let locale = get_locale("de").unwrap();
    let formatted = format_number(5.0, "0.?", locale);
    assert_eq!(formatted.text, "5, ");
    assert_eq!(formatted.error, None);
}

#[test]
fn point_without_digits_is_text() {
    assert_texts(&[(5.0, "\"a\".", "a.")]);
}

#[test]
fn scientific_exponent_is_a_multiple_of_the_whole_digits() {
    assert_texts(&[
        (1234.0, ".0E+0", ".1E+4"),
        (1234.0, ".00E+00", ".12E+04"),
        (0.5, ".0E+0", ".5E+0"),
        (0.96, ".0E+0", ".1E+1"),
        (-0.5, ".0E+0", "-.5E+0"),
        (0.0, ".0E+0", ".0E+0"),
        (5.0, "0.E+0", "5.E+0"),
        (1.5, "0.00E+00", "1.50E+00"),
        (12345.0, "##0.0E+0", "12.3E+3"),
        (999_999.0, "##0.0E+0", "1.0E+6"),
        (0.012345, "##0.0E+0", "12.3E-3"),
        (0.05, "##0.0E+0", "50.0E-3"),
        (9.999, "0.00E+00", "1.00E+01"),
        (99_600.0, "0.0E+0", "1.0E+5"),
        (0.05, "0.0E+0", "5.0E-2"),
        (0.0, "0.00E+00", "0.00E+00"),
        (-1234.0, "0.0E+0", "-1.2E+3"),
        (1.5, "0.0E-0", "1.5E0"),
        (0.15, "0.0E-0", "1.5E-1"),
    ]);
}

// IronXL: a negative value keeps its sign when its mantissa rounds to one unit of the last digit,
// as Excel shows -1E+3 for -1234 with 0E+0.
#[test]
fn scientific_mantissa_keeps_the_sign_of_the_value() {
    assert_texts(&[
        (-1234.0, "0E+0", "-1E+3"),
        (-12.0, "0E+0", "-1E+1"),
        (-1.2, "0E+0", "-1E+0"),
        (-0.0012, "0E+0", "-1E-3"),
        (-1100.0, "0.E+0", "-1.E+3"),
        (-1234.0, ".0E+0", "-.1E+4"),
        (-0.1, ".0E+0", "-.1E+0"),
        (-1234.0, ".00E+00", "-.12E+04"),
        (-1001.0, "0.00E+00", "-1.00E+03"),
        (-0.0, "0E+0", "0E+0"),
    ]);
}

#[test]
fn codes_with_digits_on_each_side_of_the_point_do_not_change() {
    assert_texts(&[
        (5.0, "0.0", "5.0"),
        (5.0, "#.#", "5."),
        (5.0, "0", "5"),
        (1234.5, "#,##0.00", "1,234.50"),
        (0.5, "0%", "50%"),
        (0.96, "0.0", "1.0"),
    ]);
}

#[test]
fn rounding_reads_fifteen_significant_digits() {
    assert_texts(&[
        (1.005, "0.00", "1.01"),
        (-1.005, "0.00", "-1.01"),
        (0.045, "0.0", "0.0"),
        (0.25, "0.0", "0.3"),
        (2.5, "0", "3"),
        (1.0 / 3.0, "0.0000000000000000000", "0.3333333333333330000"),
        (123_456_789_012_345_680.0, "0", "123456789012346000"),
    ]);
}

// IronXL: a number section with no exponent and no scale shows a value with more than 15
// significant digits as its 15 significant digits, rounded half away from zero, then zeros, as
// Excel does. The largest double shows its digits, not inf.
#[test]
fn more_than_fifteen_digits_show_fifteen_digits_then_zeros() {
    let largest = format!("179769313486232{}", "0".repeat(294));
    let negative_largest = format!("-{largest}");
    assert_texts(&[
        (12_345_678_901_234_567.0, "0", "12345678901234600"),
        (12_345_678_901_234_567.0, "#,##0", "12,345,678,901,234,600"),
        (-12_345_678_901_234_567.0, "0", "-12345678901234600"),
        (123_456_789_012_345_678.0, "0.00", "123456789012346000.00"),
        (1_234_567_890_123_456.7, "0.0", "1234567890123460.0"),
        (99_999_999_999_999_950.0, "0", "100000000000000000"),
        (f64::MAX, "0", &largest),
        (-f64::MAX, "0", &negative_largest),
    ]);
}

// IronXL: the 15-digit path keeps the texts of short values, of a scale and of an exponent.
#[test]
fn fifteen_digit_path_keeps_short_scaled_and_scientific_texts() {
    assert_texts(&[
        (1.005, "0.00", "1.01"),
        (0.1, "0.000000000000000000", "0.100000000000000000"),
        (-0.4, "0", "0"),
        (-0.5, "0", "-1"),
        (123_456_789_012_345.0, "0", "123456789012345"),
        (0.0, "0.00", "0.00"),
        (1234.5, "#,##0.0", "1,234.5"),
        (12_345_678_901_234_567.0, "0%", "1234567890123460000%"),
        (12_345_678_901_234_567.0, "0.0E+0", "1.2E+16"),
    ]);
}

// IronXL: a comma after the digit placeholders after the point divides the value by 1000, as a
// comma after the digit placeholders before the point does.
#[test]
fn comma_after_the_decimal_digits_scales_the_value() {
    assert_texts(&[
        (123_456_789.0, ".0,", "123456.8"),
        (123_456_789.0, ".00,", "123456.79"),
        (123_456_789.0, ".0,,", "123.5"),
        (123_456_789.0, "0.0,", "123456.8"),
        (1234.0, ",.0", ",1234.0"),
    ]);
}

// IronXL: a value below 1E-308 or near 1.8E+308 gives a finite mantissa.
#[test]
fn scientific_mantissa_of_a_very_small_or_large_value_is_finite() {
    assert_texts(&[
        (1e-310, "0.0E+0", "1.0E-310"),
        (1e-310, "0E+0", "1E-310"),
        (1e-310, ".0E+0", ".1E-309"),
        (-1e-310, "0.0E+0", "-1.0E-310"),
        (5e-324, "0.0E+0", "4.9E-324"),
        (1.797_693_134_862_315_7e308, "0.0E+0", "1.8E+308"),
        (1.797_693_134_862_315_7e308, ".0E+0", ".2E+309"),
        (9.999_999_999_999_99e307, "0.0E+0", "1.0E+308"),
    ]);
}

// IronXL: the scientific mantissa and exponent of a value below 1E-308 come from its 15
// significant digits, not from the shortest text of the value.
#[test]
fn scientific_text_of_a_very_small_value_reads_its_15_significant_digits() {
    assert_texts(&[
        (1e-323, "0.00E+00", "9.88E-324"),
        (1e-322, "00.00E+00", "98.81E-324"),
        (-1e-321, "0.000E+000", "-9.980E-322"),
        (-9.25e-310, "0.0E+0", "-9.2E-310"),
        (-7.0625e-310, "##0.0E+0", "-706.2E-312"),
        (-1.25e-312, "0.0E+0", "-1.2E-312"),
        (5e-324, "0.00E+00", "4.94E-324"),
    ]);
}

// IronXL: `@` in a section with no digit placeholder shows the General text of the number.
#[test]
fn text_section_shows_the_general_text_of_a_number() {
    assert_texts(&[
        (0.5, "@", "0.5"),
        (0.25, "@", "0.25"),
        (-0.5, "@", "-0.5"),
        (1234.5678, "@", "1234.5678"),
        (0.0, "@", "0"),
        (0.5, "\"a\"@", "a0.5"),
        (-0.5, "@;@", "-0.5"),
        (0.5, "0;@", "1"),
    ]);
}

// IronXL: an exact tie at the 16th significant digit rounds toward zero on the 15 digits, as
// Excel 16 does, after an odd and after an even 15th digit. A value above the half rounds up.
// Rust `{:.14e}` alone rounds a tie half to even. The Excel 16.0 rows of the watch review on
// fork pull request #106 (exact doubles, cell format `0`, the cell text and TEXT agree).
#[test]
fn an_exact_tie_at_the_sixteenth_digit_rounds_toward_zero() {
    assert_texts(&[
        (1_234_567_890_123_445.0, "0", "1234567890123440"),
        (1_234_567_890_123_435.0, "0", "1234567890123430"),
        (-1_234_567_890_123_435.0, "0", "-1234567890123430"),
        (-1_234_567_890_123_445.0, "0", "-1234567890123440"),
        (1_234_567_890_123_455.0, "0", "1234567890123450"),
        (1_234_567_890_123_465.0, "0", "1234567890123460"),
        (123_456_789_012_344.5, "0", "123456789012344"),
        (123_456_789_012_345.5, "0", "123456789012345"),
        (999_999_999_999_999.5, "0", "999999999999999"),
        (1_234_567_890_123_446.0, "0", "1234567890123450"),
        (9_999_999_999_999_996.0, "0", "10000000000000000"),
        (12_345_678_901_234_568.0, "0", "12345678901234600"),
        (12_345_678_901_234_450.0, "0", "12345678901234400"),
        (12_345_678_901_234_350.0, "0", "12345678901234300"),
        (123_456_789_012_345.5, "0.0", "123456789012345.0"),
        (1_234_567_890_123_435.0, "#,##0", "1,234,567,890,123,430"),
        (1_234_567_890_123_435.0, "0%", "123456789012343000%"),
        (1_234_567_890_123_444.0 + 0.75, "0", "1234567890123440"),
        (1_234_567_890_123_435.0 + 0.25, "0", "1234567890123440"),
        (999_999_999_999_998.5, "0.0", "999999999999998.0"),
    ]);
}
