//! Fuzzy scoring for Spotlight. Prefers, in order: exact match, prefix,
//! word-start (initials such as "vsc" for "Visual Studio Code"), substring,
//! then an in-order subsequence with a penalty for gaps.

pub fn score(query: &str, candidate: &str) -> Option<i32> {
    let q: Vec<char> = query.trim().to_lowercase().chars().collect();
    if q.is_empty() {
        return Some(0);
    }
    let c_lower = candidate.to_lowercase();
    let c: Vec<char> = c_lower.chars().collect();
    let qs: String = q.iter().collect();

    if c_lower == qs {
        return Some(1000);
    }
    if c_lower.starts_with(&qs) {
        return Some(900 - c.len().min(100) as i32);
    }
    // Word-start match: every query char starts a word, or continues one.
    let words: Vec<&str> = c_lower
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    if words.iter().any(|w| w.starts_with(&qs)) {
        return Some(800 - c.len().min(100) as i32);
    }
    let initials: String = words.iter().filter_map(|w| w.chars().next()).collect();
    if initials.starts_with(&qs) {
        return Some(750 - c.len().min(100) as i32);
    }
    if let Some(pos) = c_lower.find(&qs) {
        return Some(600 - pos.min(100) as i32 - c.len().min(100) as i32 / 4);
    }
    // Subsequence.
    let mut qi = 0;
    let mut gaps = 0;
    let mut last: Option<usize> = None;
    for (i, ch) in c.iter().enumerate() {
        if qi < q.len() && *ch == q[qi] {
            if let Some(l) = last {
                gaps += (i - l - 1) as i32;
            }
            last = Some(i);
            qi += 1;
        }
    }
    if qi == q.len() && q.len() >= 2 {
        let s = 400 - gaps * 8 - c.len().min(100) as i32 / 2;
        return (s > 50).then_some(s);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranking_order() {
        let exact = score("notepad", "Notepad").unwrap();
        let prefix = score("note", "Notepad").unwrap();
        let word = score("code", "Visual Studio Code").unwrap();
        let initials = score("vsc", "Visual Studio Code").unwrap();
        let sub = score("pad", "Notepad").unwrap();
        let seq = score("ntpd", "Notepad").unwrap();
        assert!(exact > prefix && prefix > word && word > initials);
        assert!(initials > sub && sub > seq);
        assert_eq!(score("xyz", "Notepad"), None);
        assert_eq!(score("z", "Notepad"), None);
    }
}
