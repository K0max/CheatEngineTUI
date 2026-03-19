//! Lightweight fuzzy matching for process picker filtering.

/// Returns a score and matched character positions if pattern matches text.
/// Higher score means better rank (prefix/contiguous matches are rewarded).
pub(super) fn fuzzy_match(text: &str, pattern: &str) -> Option<(i64, Vec<usize>)> {
    if pattern.is_empty() {
        return Some((0, vec![]));
    }

    let text_chars: Vec<char> = text.chars().collect();
    let pat_chars: Vec<char> = pattern.chars().collect();
    let mut positions = Vec::with_capacity(pat_chars.len());
    let mut ti = 0;

    for &pc in &pat_chars {
        loop {
            if ti >= text_chars.len() {
                return None;
            }
            if text_chars[ti] == pc {
                positions.push(ti);
                ti += 1;
                break;
            }
            ti += 1;
        }
    }

    let mut score: i64 = 0;
    if positions[0] == 0 {
        score += 20;
    }
    for w in positions.windows(2) {
        if w[1] == w[0] + 1 {
            score += 10;
        } else {
            score -= (w[1] - w[0]) as i64;
        }
    }
    score -= text_chars.len() as i64 / 4;

    Some((score, positions))
}
