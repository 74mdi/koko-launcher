//! Turns a project's markdown readme into readable plain text for the details
//! page. Not a full renderer: HTML, comments and images come out, links become
//! `text (url)`, headings and lists stay as they are.

/// Clean one readme body for display.
pub fn plain(md: &str) -> String {
    let mut out = String::with_capacity(md.len());
    let mut in_comment = false;
    for raw in md.lines() {
        let line = strip_comments(raw, &mut in_comment);
        let line = strip_images(&line);
        let line = links_to_text(&line);
        let line = strip_tags(&line);
        let line = line.trim_end();
        // Collapse the blank runs that removed blocks leave behind.
        if line.trim().is_empty() && (out.is_empty() || out.ends_with("\n\n")) {
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out.trim_end().to_string()
}

/// Drop HTML comments, which can span lines. `in_comment` carries the state.
fn strip_comments(line: &str, in_comment: &mut bool) -> String {
    let mut rest = line;
    let mut out = String::with_capacity(line.len());
    loop {
        if *in_comment {
            match rest.find("-->") {
                Some(end) => {
                    rest = &rest[end + 3..];
                    *in_comment = false;
                }
                None => return out,
            }
        } else {
            match rest.find("<!--") {
                Some(start) => {
                    out.push_str(&rest[..start]);
                    rest = &rest[start + 4..];
                    *in_comment = true;
                }
                None => {
                    out.push_str(rest);
                    return out;
                }
            }
        }
    }
}

/// Drop `![alt](url)` images; they cannot render in a plain-text view.
fn strip_images(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(bang) = rest.find("![") {
        out.push_str(&rest[..bang]);
        let from_open = &rest[bang + 1..];
        let Some(close) = from_open.find(']') else {
            return out;
        };
        let after = &from_open[close + 1..];
        rest = match after
            .strip_prefix('(')
            .and_then(|a| a.find(')').map(|end| &a[end + 1..]))
        {
            Some(r) => r,
            None => after,
        };
    }
    out.push_str(rest);
    out
}

/// `[text](url)` -> `text (url)`; empty-text links (leftover badges) drop out.
fn links_to_text(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let from_open = &rest[open..];
        let Some(close) = from_open.find(']') else {
            out.push_str(from_open);
            return out;
        };
        let text = &from_open[1..close];
        let after = &from_open[close + 1..];
        match after
            .strip_prefix('(')
            .and_then(|a| a.find(')').map(|end| (&a[..end], &a[end + 1..])))
        {
            Some((url, r)) if !url.is_empty() && !text.is_empty() => {
                out.push_str(text);
                out.push_str(" (");
                out.push_str(url);
                out.push(')');
                rest = r;
            }
            Some((_, r)) => rest = r,
            None => {
                out.push('[');
                out.push_str(text);
                out.push(']');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Remove HTML tags; keep their text content.
fn strip_tags(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut depth = 0usize;
    for c in line.chars() {
        match c {
            '<' => depth += 1,
            '>' if depth > 0 => depth -= 1,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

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
    fn strips_badges_and_tags() {
        let md = "[![Buy me a coffee](https://img/b.png)](https://x/donate)\n<center>\n<img src=\"a.png\">\n</center>\nreal text";
        assert_eq!(plain(md), "real text");
    }

    #[test]
    fn links_become_text_with_url() {
        assert_eq!(
            plain("[docs](https://x.dev) now"),
            "docs (https://x.dev) now"
        );
    }

    #[test]
    fn comments_spanning_lines_go() {
        assert_eq!(plain("a <!-- cut\nmore --> b"), "a\n b");
    }

    #[test]
    fn groups_thousands() {
        assert_eq!(thousands(259438694), "259,438,694");
        assert_eq!(thousands(42), "42");
    }
}
