#![allow(clippy::unwrap_used)]

// IronXL: a date text of two parts with a month name, as Excel (en-US) reads it: a month name and a
// 4-digit year, a day and a month name, or a month name and a day. The current year is an input.

use crate::{
    formatter::{
        dates::DateSystem,
        format::{parse_date, parse_date_time, parse_formatted_number_with_date_system},
    },
    locale::{get_default_locale, get_locale},
};

fn parse_in(text: &str, year: Option<i32>) -> Result<(f64, Option<String>), String> {
    parse_formatted_number_with_date_system(
        text,
        &["$"],
        get_default_locale(),
        DateSystem::Date1900,
        year,
    )
}

fn value_in(text: &str, year: Option<i32>) -> Option<f64> {
    parse_in(text, year).ok().map(|(value, _)| value)
}

fn ok(value: f64, format: &str) -> Result<(f64, Option<String>), String> {
    Ok((value, Some(format.to_string())))
}

// A month name and a 4-digit year is the first day of that month.
#[test]
fn a_month_name_and_a_year_is_the_first_day_of_the_month() {
    for text in [
        "Jan 2020",
        "Jan-2020",
        "Jan/2020",
        "January 2020",
        "jan 2020",
        "JANUARY-2020",
        " Jan 2020 ",
        "Jan  2020",
        "Jan\t2020",
    ] {
        assert_eq!(parse_in(text, Some(2022)), ok(43831.0, "mmm-yy"), "{text}");
    }
    // The year does not need the clock.
    assert_eq!(parse_in("Jan 2020", None), ok(43831.0, "mmm-yy"));
    assert_eq!(value_in("Dec 1999", Some(2022)), Some(36495.0));
    assert_eq!(value_in("Jan 1900", Some(2022)), Some(1.0));
}

// The serial is of the date system of the workbook.
#[test]
fn a_month_name_and_a_year_in_the_1904_date_system() {
    let locale = get_default_locale();
    assert_eq!(
        parse_formatted_number_with_date_system(
            "Jan 2020",
            &[],
            locale,
            DateSystem::Date1904,
            Some(2022)
        ),
        ok(42369.0, "mmm-yy")
    );
    // A date before the first date of the date system is not a date.
    assert!(parse_date("Dec 1903", locale, DateSystem::Date1904, Some(2022)).is_err());
    assert!(parse_date("Jan 1899", locale, DateSystem::Date1900, Some(2022)).is_err());
    assert!(parse_date("Jan 0000", locale, DateSystem::Date1900, Some(2022)).is_err());
}

// A day and a month name, or a month name and a day, is that day in the current year.
#[test]
fn a_day_and_a_month_name_is_that_day_in_the_current_year() {
    for text in [
        "2-Jan",
        "2 Jan",
        "2/Jan",
        "02-Jan",
        "2-January",
        "2-jan",
        " 2-Jan ",
        "Jan 2",
        "Jan-2",
        "Jan/2",
        "Jan 02",
        "january 2",
    ] {
        assert_eq!(parse_in(text, Some(2022)), ok(44563.0, "d-mmm"), "{text}");
        assert_eq!(value_in(text, Some(2024)), Some(45293.0), "{text}");
    }
    assert_eq!(value_in("Jan 15", Some(2022)), Some(44576.0));
    assert_eq!(value_in("31-Dec", Some(2022)), Some(44926.0));
    assert_eq!(value_in("May 2", Some(2022)), Some(44683.0));
    // 29 February is a day in a leap year only.
    assert_eq!(value_in("29-Feb", Some(2024)), Some(45351.0));
    assert_eq!(value_in("29-Feb", Some(2022)), None);
}

// A month name and a number that is not a day of that month in the current year is a 2-digit
// year: 0 to 29 is 2000 to 2029, and 30 to 99 is 1930 to 1999.
#[test]
fn a_month_name_and_a_number_that_is_not_a_day_is_a_two_digit_year() {
    for year in [Some(2022), Some(2024)] {
        assert_eq!(parse_in("Jan-32", year), ok(11689.0, "mmm-yy"));
        assert_eq!(parse_in("Feb 30", year), ok(10990.0, "mmm-yy"));
        assert_eq!(value_in("Jan 0", year), Some(36526.0));
        assert_eq!(value_in("Jan 00", year), Some(36526.0));
        assert_eq!(value_in("Jan 99", year), Some(36161.0));
    }
    // 29 February of a year that is not a leap year is 1 February 2029.
    assert_eq!(parse_in("Feb 29", Some(2022)), ok(47150.0, "mmm-yy"));
    assert_eq!(parse_in("Feb 29", Some(2024)), ok(45351.0, "d-mmm"));
}

// Without the current year, a text that needs it is not a date.
#[test]
fn a_text_that_needs_the_current_year_needs_the_clock() {
    for text in ["2-Jan", "Jan 2", "Jan-32"] {
        assert!(parse_in(text, None).is_err(), "{text}");
    }
}

// A date text of two parts with a part that is not valid is not a number.
#[test]
fn a_two_part_date_text_with_an_invalid_part_is_not_a_number() {
    for text in [
        "Foo 2020",
        "2-Foo",
        "Jan 20200",
        "Jan 2020x",
        "Jan 202",
        "0-Jan",
        "32-Jan",
        "Jan",
        "Jan-2020-",
        "Jan-",
        "-Jan",
        "Jan Feb",
        "x2-Jan",
        "+2-Jan",
        "2020-Jan",
        "Jan.2020",
        "2.Jan",
        "Jan - 2020",
        "1-2",
    ] {
        assert!(parse_in(text, Some(2022)).is_err(), "{text}");
    }
}

// A number text keeps its number.
#[test]
fn a_number_text_is_not_a_two_part_date() {
    assert_eq!(parse_in("1.5", Some(2022)), Ok((1.5, None)));
    assert_eq!(parse_in("-5", Some(2022)), Ok((-5.0, None)));
    assert_eq!(parse_in("1e-5", Some(2022)), ok(0.00001, "0.00E+00"));
}

// A date text of two parts then a time text is the date plus the fraction of the day.
#[test]
fn a_two_part_date_text_and_a_time() {
    let locale = get_default_locale();
    assert_eq!(
        parse_in("Jan 2020 12:00", Some(2022)),
        ok(43831.5, "mmm-yy h:mm")
    );
    assert_eq!(
        parse_in("2-Jan 12:00", Some(2022)),
        ok(44563.5, "d-mmm h:mm")
    );
    assert_eq!(
        parse_in("Jan 2 6:00 PM", Some(2024)),
        ok(45293.75, "d-mmm h:mm AM/PM")
    );
    assert_eq!(
        parse_date_time("2-Jan 12:00", locale, DateSystem::Date1900, None),
        Err("Not a valid date and time".to_string())
    );
}

// The current year is the year of the clock at the local UTC offset, as TODAY reads it.
#[test]
fn the_current_year_is_the_year_of_the_local_clock() {
    use crate::{formatter::dates::year_of_serial, wasm_host::current_year};
    // 2023-12-31T23:30:00Z.
    let ms = 1_704_065_400_000;
    assert_eq!(current_year(ms, 0), Some(2023));
    assert_eq!(current_year(ms, 60), Some(2024));
    assert_eq!(current_year(ms, -60), Some(2023));
    assert_eq!(current_year(i64::MAX, 0), None);
    assert_eq!(year_of_serial(f64::MAX), None);
}

// IronXL: a month number, `/` and a day number is that day in the current year, as Excel (en-US)
// reads `1/2`.
#[test]
fn a_month_and_day_number_is_that_day_in_the_current_year() {
    assert_eq!(parse_in("1/2", Some(2022)), ok(44563.0, "d-mmm"));
    assert_eq!(parse_in("1/2 ", Some(2022)), ok(44563.0, "d-mmm"));
    assert_eq!(parse_in("01/02", Some(2022)), ok(44563.0, "d-mmm"));
    assert_eq!(parse_in("12/31", Some(2022)), ok(44926.0, "d-mmm"));
    assert_eq!(parse_in("2/29", Some(2024)), ok(45351.0, "d-mmm"));
    for text in [
        "2/29", "13/1", "0/1", "1/0", "1/32", "123/1", "1/123", "1-2", "1 2",
    ] {
        assert!(parse_in(text, Some(2022)).is_err(), "{text}");
    }
    assert!(parse_in("1/2", None).is_err());
    // A locale with the day first reads the day first.
    assert_eq!(
        parse_date(
            "2/1",
            get_locale("en-GB").unwrap(),
            DateSystem::Date1900,
            Some(2022)
        ),
        Ok((44563, "d-mmm".to_string()))
    );
    // A date before the first date of the date system is not a date.
    assert!(parse_formatted_number_with_date_system(
        "1/2",
        &["$"],
        get_default_locale(),
        DateSystem::Date1904,
        Some(1900),
    )
    .is_err());
}
