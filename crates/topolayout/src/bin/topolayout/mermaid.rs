//! Dispatch Mermaid sources and preserve physical line numbers for diagnostics.
mod flowchart;

use crate::{Format, puml};
use std::path::Path;

pub(super) fn recognizes(path: &Path, input: &[u8]) -> bool {
    path.extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("mmd") || s.eq_ignore_ascii_case("mermaid"))
        || input
            .split(|&c| c == b'\n')
            .map(<[u8]>::trim_ascii_start)
            .find(|s| !s.is_empty() && !s.starts_with(b"%%"))
            .is_some_and(|s| {
                s.starts_with(b"flowchart") || s.starts_with(b"graph") || s.starts_with(b"C4")
            })
}

pub(super) fn export(input: &str, format: Format) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut lines = input
        .lines()
        .enumerate()
        .flat_map(|(i, line)| statements(line).map(move |s| (i + 1, s)));
    let (number, header) = lines.next().ok_or("Mermaid line 1: expected a diagram")?;
    let (kind, rest) = header
        .split_once(char::is_whitespace)
        .unwrap_or((header, ""));
    match kind {
        "flowchart" | "graph" => flowchart::export(number, rest.trim(), lines, format),
        "C4Context" | "C4Container" | "C4Component" | "C4Dynamic" | "C4Deployment"
            if rest.is_empty() =>
        {
            puml::Diagram::parse_mermaid(kind, lines)?.export(format)
        }
        _ => {
            Err(format!("Mermaid line {number}: expected a C4 diagram, flowchart or graph").into())
        }
    }
}

// A quoted string, node label or pipe label may contain literal separators.
fn statements(mut line: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        line = line.trim_start_matches(|c: char| c == ';' || c.is_whitespace());
        if line.is_empty() || line.starts_with("%%") {
            return None;
        }
        let mut quoted = false;
        let mut pipe = false;
        let mut depth = 0usize;
        let mut chars = line.char_indices();
        while let Some((i, c)) = chars.next() {
            match c {
                '\\' if quoted => {
                    chars.next();
                }
                '"' => quoted = !quoted,
                _ if quoted => {}
                '|' if depth == 0 => pipe = !pipe,
                _ if pipe => {}
                '{' if depth == 0 && line[..i].trim_end().ends_with(')') => {}
                '[' | '(' | '{' => depth += 1,
                ']' | ')' | '}' => depth = depth.saturating_sub(1),
                ';' if depth == 0 => {
                    let statement = &line[..i];
                    line = &line[i + 1..];
                    return Some(statement.trim_end());
                }
                '%' if depth == 0 && line[i..].starts_with("%%") => {
                    line = &line[..i];
                    break;
                }
                _ => {}
            }
        }
        Some(std::mem::take(&mut line).trim_end())
    })
}

pub(super) fn breaks(text: &str) -> String {
    text.replace("<br/>", "\n")
        .replace("<br />", "\n")
        .replace("<br>", "\n")
}
