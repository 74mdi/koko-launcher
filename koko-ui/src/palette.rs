//! Fuzzy ranking for the Ctrl+K command palette. Pure, so it is unit tested.

/// Score `label` against `query`: None when the query's letters do not appear in order.
/// Higher is better: a prefix beats a word start, a word start beats a scattered match.
pub fn score(query: &str, label: &str) -> Option<i32> {
    let q: Vec<char> = query
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    if q.is_empty() {
        return Some(0);
    }
    let l: Vec<char> = label.to_lowercase().chars().collect();
    let mut qi = 0;
    let mut total = 0;
    let mut prev_hit = false;
    for (i, c) in l.iter().enumerate() {
        if qi < q.len() && *c == q[qi] {
            let word_start = i == 0 || !l[i - 1].is_alphanumeric();
            total += 1 + if word_start { 8 } else { 0 } + if prev_hit { 4 } else { 0 };
            if i == qi {
                total += 6; // still matching from the very start
            }
            qi += 1;
            prev_hit = true;
        } else {
            prev_hit = false;
        }
    }
    if qi < q.len() {
        return None;
    }
    // An unbroken run of the query beats letters scattered across the label.
    let joined: String = q.iter().collect();
    let flat: String = l.iter().collect();
    if let Some(at) = flat.find(&joined) {
        total += 30;
        let start = flat[..at].chars().count();
        if start == 0 || !l[start - 1].is_alphanumeric() {
            total += 15;
        }
    }
    Some(total - (l.len() as i32 / 8))
}

/// Indexes of `labels` that match, best first. Ties keep the original order.
pub fn rank(query: &str, labels: &[String]) -> Vec<usize> {
    let mut hits: Vec<(i32, usize)> = labels
        .iter()
        .enumerate()
        .filter_map(|(i, l)| score(query, l).map(|s| (s, i)))
        .collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    hits.into_iter().map(|(_, i)| i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels() -> Vec<String> {
        [
            "Open Settings",
            "Open Account",
            "Launch Survival",
            "Toggle theme",
            "New instance",
            "Show Servers tab",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    }

    #[test]
    fn empty_query_keeps_everything_in_order() {
        assert_eq!(rank("", &labels()), vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn letters_must_appear_in_order() {
        assert_eq!(rank("zz", &labels()), Vec::<usize>::new());
        assert!(rank("thm", &labels()).contains(&3));
    }

    #[test]
    fn word_starts_beat_scattered_letters() {
        // "ns" is the start of "New instance"'s words... and scattered in others.
        assert_eq!(rank("ni", &labels())[0], 4);
        assert_eq!(rank("la", &labels())[0], 2);
        assert_eq!(rank("set", &labels())[0], 0); // "Settings", not "Servers tab"
    }

    #[test]
    fn case_and_spaces_do_not_matter() {
        assert_eq!(rank("OPEN acc", &labels())[0], 1);
    }
}
