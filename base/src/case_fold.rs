//! IronXL: the one rule that compares sheet names without case.
//!
//! Two names match when each pair of characters has the same simple case fold. The fold of a character is its upper
//! case, then the lower case of that. A mapping that gives more than one character does not apply. So "Straße" and
//! "STRASSE" are two names, as in Excel, and the final sigma "ς" matches "σ" and "Σ".
//!
//! Each comparison of sheet names in this crate calls `same_folded`. IronXL calls `fold` and `same_folded` for each of
//! its own comparisons, so the engine and IronXL use one function.

/// True when two texts are equal without case: each pair of characters has the same simple case fold.
pub fn same_folded(left: &str, right: &str) -> bool {
    left.chars().map(fold).eq(right.chars().map(fold))
}

/// The simple case fold of one character: its upper case, then the lower case of that. A mapping that gives more
/// than one character does not apply, so "ß" does not match "SS", as in .NET `OrdinalIgnoreCase`.
pub fn fold(character: char) -> char {
    let upper = single(character.to_uppercase()).unwrap_or(character);
    single(upper.to_lowercase()).unwrap_or(upper)
}

/// The one character of a case mapping, or none when the mapping gives more than one.
fn single(mut mapping: impl Iterator<Item = char>) -> Option<char> {
    match (mapping.next(), mapping.next()) {
        (Some(character), None) => Some(character),
        _ => None,
    }
}
