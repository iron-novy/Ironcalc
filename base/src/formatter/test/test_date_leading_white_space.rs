#![allow(clippy::unwrap_used)]

//! IronXL: `is_date_or_time_with_leading_white_space` finds a date or time text with white space
//! before it.

use crate::{
    formatter::{dates::DateSystem, format::is_date_or_time_with_leading_white_space},
    locale::get_locale,
};

#[test]
fn finds_a_date_or_time_text_with_leading_white_space() {
    let locale = get_locale("en").unwrap();
    let check = |text: &str| {
        is_date_or_time_with_leading_white_space(text, locale, DateSystem::Date1900, Some(2024))
    };
    // A date or time text of each form, with white space before it
    assert!(check(" 2024-01-10 "));
    assert!(check(" 2024-01-10"));
    assert!(check("\t2024-01-10\n"));
    assert!(check(" 1/10/2024 "));
    assert!(check(" 1/10/2024"));
    assert!(check(" Jan 10, 2024"));
    assert!(check(" 10 January 2024"));
    assert!(check(" 1/2"));
    assert!(check(" Jan 2"));
    assert!(check(" Jan-24"));
    assert!(check(" 10-Jan-2024"));
    assert!(check(" 12:00"));
    assert!(check(" 6:30 PM"));
    assert!(check(" 1/2/2020 12:00 "));
    assert!(is_date_or_time_with_leading_white_space(
        " 2024-01-10",
        locale,
        DateSystem::Date1904,
        None
    ));
    // A day and a month name with no year (d-mmm), as Excel reads it
    assert!(!check(" 1-Jan"));
    assert!(!check(" 2/Jan"));
    assert!(!check(" 2 January"));
    // White space only after the text, or no white space
    assert!(!check("2024-01-10 "));
    assert!(!check("1/10/2024 "));
    assert!(!check("12:00 "));
    assert!(!check("1/2 "));
    assert!(!check("1-Jan "));
    assert!(!check("2024-01-10"));
    // Not a date or time text
    assert!(!check(" 12 "));
    assert!(!check(" 1.5"));
    assert!(!check(" 50%"));
    assert!(!check(" $5"));
    assert!(!check(" 2024-13-10"));
    assert!(!check(" 25:00"));
    assert!(!check(" abc"));
    assert!(!check(" "));
    assert!(!check(""));
}
