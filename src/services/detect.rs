pub fn contains_any(text: &str, keywords: &[&str]) -> Option<String> {
    let t = text.to_lowercase();
    for kw in keywords {
        if t.contains(&kw.to_lowercase()) {
            return Some(kw.to_string());
        }
    }
    None
}
