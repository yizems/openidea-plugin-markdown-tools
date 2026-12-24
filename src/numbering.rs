//! Outline numbering for ATX Markdown headings, plus removal of numbers this
//! formatter wrote. Code fences and front matter are skipped; running the
//! command twice is idempotent.

use openidea_plugin::text::position_utf16;
use openidea_plugin::{Range, TextEdit};

struct Heading<'a> {
    hashes: &'a str,
    space: &'a str,
    content: &'a str,
    level: usize,
}

struct Fence {
    ch: u8,
    size: usize,
}

/// `^( {0,3}#{1,6})([ \t]+)(.*)$`
fn parse_heading(line: &str) -> Option<Heading<'_>> {
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() && i < 3 && b[i] == b' ' {
        i += 1;
    }
    let start = i;
    while i < b.len() && b[i] == b'#' {
        i += 1;
    }
    let hashes_end = i;
    let level = hashes_end - start;
    if !(1..=6).contains(&level) {
        return None;
    }
    let ws_start = i;
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    if i == ws_start {
        return None;
    }
    Some(Heading {
        hashes: &line[start..hashes_end],
        space: &line[ws_start..i],
        content: &line[i..],
        level,
    })
}

/// `^ {0,3}(`{3,}|~{3,})`, returning the fence and the byte length of its marker.
fn parse_fence(line: &str) -> Option<(Fence, usize)> {
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() && i < 3 && b[i] == b' ' {
        i += 1;
    }
    let ch = *b.get(i)?;
    if ch != b'`' && ch != b'~' {
        return None;
    }
    let start = i;
    while i < b.len() && b[i] == ch {
        i += 1;
    }
    let size = i - start;
    (size >= 3).then_some((Fence { ch, size }, i))
}

fn closes_fence(line: &str, open: &Fence) -> bool {
    parse_fence(line).is_some_and(|(f, end)| {
        f.ch == open.ch && f.size >= open.size && line[end..].trim().is_empty()
    })
}

fn toggle_fence(line: &str, fence: &mut Option<Fence>) {
    if let Some(open) = fence.as_ref() {
        if closes_fence(line, open) {
            *fence = None;
        }
    } else if let Some((found, _)) = parse_fence(line) {
        *fence = Some(found);
    }
}

fn content_start(lines: &[&str]) -> usize {
    if lines.first().is_some_and(|l| l.trim_end() == "---") {
        if let Some(end) = lines
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, l)| {
                let t = l.trim();
                t == "---" || t == "..."
            })
            .map(|(i, _)| i)
        {
            return end + 1;
        }
    }
    0
}

/// `^(?:\d+\.|\d+(?:\.\d+)+\.?)[ \t]+` — only prefixes written by this formatter.
fn own_number_prefix(s: &str) -> Option<&str> {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 {
        return None;
    }
    if i >= b.len() || b[i] != b'.' {
        return None;
    }
    if i + 1 < b.len() && b[i + 1].is_ascii_digit() {
        while i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
            i += 2;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
        }
        if i < b.len() && b[i] == b'.' {
            i += 1;
        }
    } else {
        i += 1;
    }
    let ws = i;
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    (i > ws).then_some(&s[..i])
}

fn strip_own_number(content: &str) -> &str {
    own_number_prefix(content).map_or(content, |prefix| &content[prefix.len()..])
}

/// Prefixes ATX headings from `from_level` down with outline numbers
/// (`1.`, `1.1`, `1.1.1`), replacing numbers a previous run wrote.
pub fn number_headings(text: &str, from_level: u32) -> String {
    let from = from_level.clamp(1, 6) as usize;
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let mut counters: Vec<usize> = Vec::new();
    let mut fence: Option<Fence> = None;
    let start = {
        let views: Vec<&str> = lines.iter().map(String::as_str).collect();
        content_start(&views)
    };

    for i in start..lines.len() {
        toggle_fence(&lines[i], &mut fence);
        if fence.is_some() {
            continue;
        }
        let Some(heading) = parse_heading(&lines[i]) else { continue };
        if heading.level < from {
            continue;
        }
        let content = strip_own_number(heading.content);
        if content.trim().is_empty() {
            continue;
        }
        let depth = heading.level - from;
        counters.resize(depth + 1, 0);
        for d in 0..=depth {
            if d < depth {
                if counters[d] == 0 {
                    counters[d] = 1;
                }
            } else {
                counters[d] += 1;
            }
        }
        let label = if depth == 0 {
            format!("{}.", counters[0])
        } else {
            counters.iter().map(usize::to_string).collect::<Vec<_>>().join(".")
        };
        lines[i] = format!("{}{}{} {}", heading.hashes, heading.space, label, content);
    }
    lines.join("\n")
}

/// Removes outline numbers a previous `number_headings` run wrote.
pub fn unnumber_headings(text: &str) -> String {
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let mut fence: Option<Fence> = None;
    let start = {
        let views: Vec<&str> = lines.iter().map(String::as_str).collect();
        content_start(&views)
    };

    for i in start..lines.len() {
        toggle_fence(&lines[i], &mut fence);
        if fence.is_some() {
            continue;
        }
        let Some(heading) = parse_heading(&lines[i]) else { continue };
        let content = strip_own_number(heading.content);
        if content.len() == heading.content.len() {
            continue;
        }
        lines[i] = if content.trim().is_empty() {
            format!("{} ", heading.hashes)
        } else {
            format!("{}{}{}", heading.hashes, heading.space, content)
        };
    }
    lines.join("\n")
}

/// The single replacement turning `before` into `after`, as UTF-16 offsets:
/// `(from, to, insert)`. Character-aligned so surrogate pairs are never split.
pub fn replacement(before: &str, after: &str) -> Option<(u32, u32, String)> {
    if before == after {
        return None;
    }
    let a: Vec<char> = before.chars().collect();
    let b: Vec<char> = after.chars().collect();
    let max = a.len().min(b.len());
    let mut s = 0;
    while s < max && a[s] == b[s] {
        s += 1;
    }
    let mut ea = a.len();
    let mut eb = b.len();
    while ea > s && eb > s && a[ea - 1] == b[eb - 1] {
        ea -= 1;
        eb -= 1;
    }
    let from: u32 = a[..s].iter().map(|c| c.len_utf16() as u32).sum();
    let to: u32 = from + a[s..ea].iter().map(|c| c.len_utf16() as u32).sum::<u32>();
    Some((from, to, b[s..eb].iter().collect()))
}

/// One undoable `TextEdit` for the focused document, or `None` if unchanged.
pub fn text_edit(before: &str, after: &str) -> Option<TextEdit> {
    let (from, to, insert) = replacement(before, after)?;
    let start = position_utf16(before, from)?;
    let end = position_utf16(before, to)?;
    Some(TextEdit { range: Range::new(start, end), text: insert })
}

#[cfg(test)]
mod tests {
    use super::*;
    use openidea_plugin::Position;

    #[test]
    fn numbers_every_level_and_restarts_deeper_counters() {
        let out = number_headings("# A\n\n## B\n\n## C\n\n### D\n\n# E\n\n## F\n", 1);
        assert_eq!(out, "# 1. A\n\n## 1.1 B\n\n## 1.2 C\n\n### 1.2.1 D\n\n# 2. E\n\n## 2.1 F\n");
    }

    #[test]
    fn is_idempotent_and_replaces_stale_numbers() {
        let once = number_headings("# A\n## B\n## C\n", 1);
        assert_eq!(number_headings(&once, 1), once);
        assert_eq!(number_headings("# 3. A\n## 9.9 B\n", 1), "# 1. A\n## 1.1 B\n");
    }

    #[test]
    fn keeps_titles_that_merely_start_with_a_number() {
        assert_eq!(number_headings("# 2024 plan\n", 1), "# 1. 2024 plan\n");
        assert_eq!(number_headings("# 1. 2024 plan\n", 1), "# 1. 2024 plan\n");
    }

    #[test]
    fn skips_code_fences_front_matter_and_non_headings() {
        let text = "---\ntitle: x\n# not\n---\n# A\n```md\n# code\n```\n#hash\n    # indented\n";
        assert_eq!(
            number_headings(text, 1),
            "---\ntitle: x\n# not\n---\n# 1. A\n```md\n# code\n```\n#hash\n    # indented\n"
        );
    }

    #[test]
    fn starts_at_the_given_level_and_fills_skipped_levels() {
        assert_eq!(
            number_headings("# Title\n## A\n#### B\n", 2),
            "# Title\n## 1. A\n#### 1.1.1 B\n"
        );
    }

    #[test]
    fn replacement_narrows_to_the_changed_middle() {
        assert_eq!(replacement("abcXYZdef", "abcQdef"), Some((3, 6, "Q".into())));
        assert_eq!(replacement("same", "same"), None);
    }

    #[test]
    fn unnumber_round_trips_number_headings() {
        let text = "# A\n\n## B\n\n### C\n\n# 2. E\n";
        assert_eq!(
            unnumber_headings(&number_headings(text, 1)),
            "# A\n\n## B\n\n### C\n\n# E\n"
        );
    }

    #[test]
    fn unnumber_removes_only_formatter_numbers() {
        assert_eq!(
            unnumber_headings("# 1. A\n## 1.2 B\n### 1.2.1 C\n"),
            "# A\n## B\n### C\n"
        );
        assert_eq!(unnumber_headings("# 2024 plan\n## 1.2 plan\n"), "# 2024 plan\n## plan\n");
    }

    #[test]
    fn unnumber_skips_code_fences_and_front_matter_and_is_idempotent() {
        let text = "---\n# 1. front\n---\n# 1. A\n```md\n# 9. code\n```\n";
        assert_eq!(
            unnumber_headings(text),
            "---\n# 1. front\n---\n# A\n```md\n# 9. code\n```\n"
        );
        assert_eq!(unnumber_headings("# A\n## B\n"), "# A\n## B\n");
        assert_eq!(unnumber_headings(&unnumber_headings("# 1. A\n")), "# A\n");
    }

    #[test]
    fn text_edit_uses_utf16_columns_for_non_ascii_titles() {
        let before = "## 😀 标题\n## 中文\n";
        let after = number_headings(before, 1);
        assert_eq!(after, "## 1.1 😀 标题\n## 1.2 中文\n");
        let edit = text_edit(before, &after).unwrap();
        // The first line's "## 😀 标题\n" is 9 UTF-16 units (emoji = 2),
        // plus "##" on line 2, so the replacement ends at (1, 2).
        assert_eq!(edit.range.start, Position::new(0, 3));
        assert_eq!(edit.range.end, Position::new(1, 2));
        assert_eq!(edit.text, "1.1 😀 标题\n## 1.2");
    }

    #[test]
    fn text_edit_handles_multiline_insertions() {
        let before = "# A\n## B\n";
        let after = number_headings(before, 1);
        let edit = text_edit(before, &after).unwrap();
        assert_eq!(edit.range.start, Position::new(0, 2));
        assert_eq!(edit.range.end, Position::new(1, 2));
        assert_eq!(edit.text, "1. A\n## 1.1");
    }
}
