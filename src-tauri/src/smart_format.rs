/// Built-in rule-based voice transcription formatter.
/// No downloads, no external services — runs instantly.

const ORDINALS: &[&str] = &[
    "first", "second", "third", "fourth", "fifth",
    "sixth", "seventh", "eighth", "ninth", "tenth",
    "finally",
];

const LIST_TRIGGERS: &[&str] = &[
    "i need to", "i need:", "make sure to", "make sure:",
    "here are", "the following are", "the following:",
    "things to", "steps:", "tasks:", "items:", "to do:",
    "don't forget", "do not forget", "remember to",
];

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

fn strip_fillers(text: &str) -> String {
    let mut s = text.to_string();
    // Longer / more specific patterns first to avoid partial matches
    for (from, to) in [
        (", you know,", ","), (" you know,", ""), (", you know", ""), (" you know ", " "),
        (", You know,", ","), (" You know,", ""), (", You know", ""), (" You know ", " "),
        (", I mean,", ","),   (" I mean,",  ""), (", I mean",  ""), (" I mean ",  " "),
        (", i mean,", ","),   (" i mean,",  ""), (", i mean",  ""), (" i mean ",  " "),
        (", umm,", ","), (" umm,", ""), (" umm ", " "),
        (", uhh,", ","), (" uhh,", ""), (" uhh ", " "),
        (", um,", ","),  (" um,",  ""), (", um ", " "), (" um ", " "),
        (", Um,", ","),  (" Um,",  ""), (", Um ", " "), (" Um ", " "),
        (", uh,", ","),  (" uh,",  ""), (", uh ", " "), (" uh ", " "),
        (", Uh,", ","),  (" Uh,",  ""), (", Uh ", " "), (" Uh ", " "),
    ] {
        s = s.replace(from, to);
    }
    while s.contains("  ") {
        s = s.replace("  ", " ");
    }
    s.trim().to_string()
}

/// Detects "First X, second Y, third Z" patterns → numbered list
fn detect_ordinal_list(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    if !lower.contains("first") || !lower.contains("second") {
        return None;
    }

    let mut positions: Vec<(usize, usize)> = Vec::new(); // (byte_pos, ord_len)
    for &ord in ORDINALS {
        if let Some(pos) = lower.find(ord) {
            // Simple word-boundary check: char before must not be alphabetic
            let ok = pos == 0
                || !lower
                    .as_bytes()
                    .get(pos.saturating_sub(1))
                    .map(|b| b.is_ascii_alphabetic())
                    .unwrap_or(false);
            if ok {
                positions.push((pos, ord.len()));
            }
        }
    }

    if positions.len() < 2 {
        return None;
    }
    positions.sort_by_key(|&(p, _)| p);

    let mut items: Vec<String> = Vec::new();
    for i in 0..positions.len() {
        let (start, len) = positions[i];
        let content_start = start + len;
        let end = positions
            .get(i + 1)
            .map(|&(p, _)| p)
            .unwrap_or(text.len());

        let item = text[content_start..end]
            .trim_start_matches(|c: char| c == ',' || c == ':' || c == ' ')
            .trim_end_matches(|c: char| c == '.' || c == ',' || c == ';' || c == ' ')
            .trim();

        if item.len() >= 2 {
            items.push(item.to_string());
        }
    }

    if items.len() < 2 {
        return None;
    }

    Some(
        items
            .iter()
            .enumerate()
            .map(|(i, item)| format!("{}. {}", i + 1, capitalize_first(item)))
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

/// Detects "I need to: X, Y, and Z" patterns → bullet list
fn detect_comma_list(text: &str) -> Option<String> {
    let lower = text.to_lowercase();

    let (trigger_end, _) = LIST_TRIGGERS
        .iter()
        .filter_map(|&t| lower.find(t).map(|p| (p + t.len(), t)))
        .min_by_key(|&(end, _)| end)?;

    let after = text[trigger_end..]
        .trim_start_matches(|c: char| c == ',' || c == ':' || c == ' ');

    let items: Vec<&str> = after
        .split(',')
        .flat_map(|s| {
            // Handle "X and Y" at the tail
            let parts: Vec<&str> = s.splitn(2, " and ").collect();
            parts.into_iter()
        })
        .map(|s| s.trim().trim_end_matches(['.', ',', ';']))
        .filter(|s| {
            let wc = s.split_whitespace().count();
            wc >= 1 && wc <= 12 && !s.is_empty()
        })
        .collect();

    if items.len() < 2 {
        return None;
    }

    Some(
        items
            .iter()
            .map(|item| format!("- {}", capitalize_first(item)))
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

fn cleanup_prose(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let mut s = capitalize_first(text.trim());
    if !matches!(s.chars().last(), Some('.') | Some('!') | Some('?')) {
        s.push('.');
    }
    s
}

pub fn format(text: &str) -> String {
    let cleaned = strip_fillers(text.trim());
    if cleaned.is_empty() {
        return String::new();
    }

    if let Some(result) = detect_ordinal_list(&cleaned) {
        return result;
    }

    if let Some(result) = detect_comma_list(&cleaned) {
        return result;
    }

    cleanup_prose(&cleaned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_ordinal_list() {
        let input = "First, buy milk. Second, call John. Third, finish the report.";
        let out = format(input);
        assert!(out.contains("1."), "got: {out}");
        assert!(out.contains("2."), "got: {out}");
        assert!(out.contains("3."), "got: {out}");
    }

    #[test]
    fn formats_comma_list() {
        let input = "I need to buy milk, call John, and finish the report.";
        let out = format(input);
        assert!(out.contains("- "), "got: {out}");
    }

    #[test]
    fn strips_fillers() {
        let input = "um, I need to, uh, buy milk";
        let out = format(input);
        assert!(!out.to_lowercase().contains(" um "), "got: {out}");
        assert!(!out.to_lowercase().contains(" uh "), "got: {out}");
    }
}
