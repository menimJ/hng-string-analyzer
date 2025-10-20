use regex::Regex;
use crate::models::FiltersApplied;

pub fn parse_nl(query: &str) -> Result<FiltersApplied, String> {
    let q = query.to_lowercase();
    let mut f = FiltersApplied::default();

    if q.contains("single word") {
        f.word_count = Some(1);
    }
    if q.contains("palindromic") || q.contains("palindrome") {
        f.is_palindrome = Some(true);
    }

    // "longer than 10 characters" -> min_length = 11
    let longer = Regex::new(r"longer than\s+(\d+)\s*characters?").unwrap();
    if let Some(caps) = longer.captures(&q) {
        f.min_length = Some(caps[1].parse::<i64>().unwrap_or(0) + 1);
    }

    // "strings containing the letter z"
    let contains_letter = Regex::new(r"containing the letter\s+([A-Za-z])").unwrap();
    if let Some(caps) = contains_letter.captures(&q) {
        f.contains_character = Some(caps[1].to_string());
    }

    // generic: "contains X" (single non-space char)
    let contains_generic = Regex::new(r"(containing|contains)\s+([^\s])").unwrap();
    if f.contains_character.is_none() {
        if let Some(caps) = contains_generic.captures(&q) {
            f.contains_character = Some(caps[2].to_string());
        }
    }

    // heuristic
    if q.contains("first vowel") && f.contains_character.is_none() {
        f.contains_character = Some("a".into());
    }

    if f.is_palindrome.is_none()
        && f.min_length.is_none()
        && f.max_length.is_none()
        && f.word_count.is_none()
        && f.contains_character.is_none()
    {
        return Err("Unable to parse natural language query".into());
    }
    if let (Some(min), Some(max)) = (f.min_length, f.max_length) {
        if min > max {
            return Err("Conflicting filters".into());
        }
    }

    Ok(f)
}
