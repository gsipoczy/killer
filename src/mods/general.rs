
/// Extracts the lowercase first character if it is `'a'..='z'`.
pub fn extract_initial(word: &str) -> Option<char> {
    word.trim()
        .chars()
        .next()
        .map(|c| c.to_ascii_lowercase())
        .filter(|c| matches!(c, 'a'..='z'))
}