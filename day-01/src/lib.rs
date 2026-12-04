//! Day 1: Dear Santa
//!
//! The letters are a mess. Help Pip tidy them up!
//!
//! Each function below has a `todo!()` in it. That's a placeholder that
//! compiles fine but panics ("not yet implemented") when it runs. Replace
//! each `todo!()` with your own code, then run:
//!
//! ```text
//! cargo test -p day-01
//! ```
//!

const UNKNOWN: &str = "Unknown";

/// Write a tidy record for the new system: `"name: {name}, town: {town}"`.
pub fn make_record(name: &str, town: &str) -> String {
    format!("name: {name}, town: {town}")
}

/// Find the town in a sign-off like `"Love, Ada from Tromsø"`.
///
/// - The town is whatever comes after the *last* `" from "`, with spaces trimmed.
/// - If there's no `" from "` at all, return `"Unknown"`.
pub fn extract_town(sign_off: &str) -> String {
    match sign_off.rsplit_once(" from ") {
        None => UNKNOWN.to_string(),
        Some((_, suffix)) => suffix.trim().to_string(),
    }
}

/// Capitalise one word: first letter uppercase, the rest lowercase.
///
/// `"zOË"` becomes `"Zoë"`. An empty word stays empty.
pub fn capitalise(word: &str) -> String {
    let mut capitalized = String::with_capacity(word.len());
    let mut chars = word.chars();
    let Some(first_char) = chars.next() else {
        // Empty string
        return capitalized;
    };

    capitalized.extend(first_char.to_uppercase());
    capitalized.extend(chars.flat_map(|c| c.to_lowercase()));

    capitalized
}

/// Tidy up a child's name.
///
/// - Remove spaces from the start and end.
/// - Squash runs of spaces between words down to one space.
/// - Use `capitalise` on each word.
///
/// `"  zOË   mAY "` becomes `"Zoë May"`.
///
/// Notice the types: we *borrow* the messy text (`&str`) and hand back a
/// brand new, *owned* `String` that we built ourselves.
pub fn clean_name(raw: &str) -> String {
    let mut split = raw.split_whitespace();

    let Some(first) = split.next() else {
        return String::new();
    };

    let mut clean = capitalise(first);

    for word in split {
        clean.push(' ');
        clean.push_str(&capitalise(word));
    }

    clean
}

/// Find the child's name in a sign-off like `"Love, zoë may from Tromsø"`.
///
/// - Ignore spaces at the start and end of the sign-off.
/// - If it starts with `"Love,"`, skip that part.
/// - The name is everything before the *last* `" from "`, or all of it if
///   there's no `" from "`.
/// - Tidy the name with `clean_name`.
/// - If there's no name left, return `"Unknown"`.
///
/// `"Love, zoë may from Tromsø"` gives `"Zoë May"`.
pub fn extract_name(sign_off: &str) -> String {
    let removed_prefix = sign_off.strip_prefix("Love,").unwrap_or(sign_off);
    let remaining_name = {
        match removed_prefix.rsplit_once(" from ") {
            None => removed_prefix,
            Some((name, _)) => name,
        }
    }
    .trim();

    if remaining_name.is_empty() {
        UNKNOWN.to_string()
    } else {
        clean_name(remaining_name)
    }
}

/// Read a whole letter and pull out who it's from.
///
/// The sign-off is the last line of the letter that isn't blank.
/// Use `extract_name` and `extract_town` on it, then `make_record`.
///
/// A letter ending `"Love, zoë may from Tromsø"` gives
/// `"name: Zoë May, town: Tromsø"`.
pub fn read_letter(letter: &str) -> String {
    let Some(sign_off) = letter
        .rsplit('\n')
        .map(|line| line.trim())
        .find(|line| !line.is_empty())
    else {
        // Entirely empty letter - this shouldn't happen!
        // If it does, fall back to UNKNOWN
        return make_record(UNKNOWN, UNKNOWN);
    };

    let name = extract_name(sign_off);
    let town = extract_town(sign_off);

    make_record(&name, &town)
}
