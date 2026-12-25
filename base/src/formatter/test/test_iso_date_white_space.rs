#![allow(clippy::unwrap_used)]

//! IronXL: `is_iso_date_with_outer_white_space` finds an ISO date text `yyyy-mm-dd` with white
//! space before or after it.

use crate::{
    formatter::{dates::DateSystem, format::is_iso_date_with_outer_white_space},
    locale::get_locale,
};

#[test]
fn finds_an_iso_date_text_with_outer_white_space() {
    let locale = get_locale("en").unwrap();
    let check = |text: &str| is_iso_date_with_outer_white_space(text, locale, DateSystem::Date1900);
    assert!(check(" 2024-01-10 "));
    assert!(check(" 2024-01-10"));
    assert!(check("2024-01-10 "));
    assert!(check("\t2024-01-10\n"));
    assert!(is_iso_date_with_outer_white_space(
        " 2024-01-10 ",
        locale,
        DateSystem::Date1904
    ));
    // No outer white space
    assert!(!check("2024-01-10"));
    // Not an ISO date text yyyy-mm-dd
    assert!(!check(" 1/2/2020 "));
    assert!(!check(" 2024/01/10 "));
    assert!(!check(" 2024-1-10 "));
    assert!(!check(" 2-Jan-2020 "));
    assert!(!check(" 10 "));
    assert!(!check(" 2024-01-10 12:00 "));
    assert!(!check(" 2024-13-10 "));
    assert!(!check(" "));
    assert!(!check(""));
}
