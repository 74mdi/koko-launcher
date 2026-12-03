//! Helpers for the mod/modpack details view. The readme body itself renders
//! as real markdown through iced's markdown widget (parsed once, cached on
//! the detail state, so scrolling never re-parses).

/// `259438694` -> `259,438,694`.
pub fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_thousands() {
        assert_eq!(thousands(259438694), "259,438,694");
        assert_eq!(thousands(42), "42");
    }
}
