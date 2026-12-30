//! Consume a flowchart statement from left to right, keeping label text separate from operators.
use crate::mermaid::breaks;
use topolayout::render::{Arrowheads, NodeShape, Style};

pub(super) struct Line<'a>(pub &'a str);

pub(super) struct Link {
    pub text: Option<String>,
    arrows: Arrowheads,
    dashed: bool,
    thick: bool,
}

impl Link {
    pub fn apply(&self, style: &mut Style) {
        style.arrows(self.arrows).dashed(self.dashed);
        if self.thick {
            style.stroke_width(3.6);
        }
    }
}

impl<'a> Line<'a> {
    pub fn take(&mut self, prefix: &str) -> bool {
        if let Some(rest) = self.0.strip_prefix(prefix) {
            self.0 = rest.trim_start();
            true
        } else {
            false
        }
    }

    pub fn id(&mut self) -> Result<&'a str, String> {
        let mut end = 0;
        for (i, c) in self.0.char_indices() {
            if c == '-' && (self.0[i..].starts_with("--") || self.0[i..].starts_with("-.")) {
                break;
            }
            if !c.is_alphanumeric() && !matches!(c, '_' | '-' | '.') {
                break;
            }
            end = i + c.len_utf8();
        }
        if end == 0 {
            return Err(format!("expected a node ID near {:?}", self.0));
        }
        let id = &self.0[..end];
        self.0 = self.0[end..].trim_start();
        Ok(id)
    }

    pub fn group(source: &'a str) -> Result<(&'a str, String), String> {
        if let Some((id, label)) = source.split_once('[') {
            let mut line = Line(label.trim_start());
            let text = line.label("]")?;
            if !line.0.is_empty() {
                return Err(format!("unexpected text after subgraph title: {}", line.0));
            }
            return Ok((id.trim(), text));
        }
        let title = source.trim_matches('"');
        Ok((title, breaks(title)))
    }

    // Match the longest delimiter first, e.g. "[(db)]" before "[text]".
    pub fn shape(&mut self) -> Result<Option<(NodeShape, String)>, String> {
        use NodeShape::*;
        if self.0.starts_with("[/") || self.0.starts_with("[\\") {
            return Err("slanted flowchart shapes are not supported".into());
        }
        for (open, close, shape) in [
            ("[(", ")]", Cylinder),
            ("([", "])", Stadium),
            ("((", "))", Circle),
            ("[[", "]]", Subroutine),
            ("{{", "}}", Hexagon),
            ("[", "]", Rectangle),
            ("(", ")", Rounded),
            ("{", "}", Diamond),
        ] {
            if self.take(open) {
                return Ok(Some((shape, self.label(close)?)));
            }
        }
        Ok(None)
    }

    fn label(&mut self, close: &str) -> Result<String, String> {
        let mut quoted = false;
        let mut text = String::new();
        let mut chars = self.0.char_indices();
        while let Some((i, c)) = chars.next() {
            if !quoted && self.0[i..].starts_with(close) {
                self.0 = self.0[i + close.len()..].trim_start();
                return Ok(breaks(text.trim()));
            }
            match c {
                '"' => quoted = !quoted,
                '\\' if quoted => match chars.next() {
                    Some((_, 'n')) => text.push('\n'),
                    Some((_, c @ ('"' | '\\'))) => text.push(c),
                    Some((_, c)) => {
                        text.push('\\');
                        text.push(c);
                    }
                    None => break,
                },
                _ => text.push(c),
            }
        }
        Err(format!("expected closing {close}"))
    }

    pub fn link(&mut self) -> Result<Link, String> {
        let both = self.take("<");
        let mut text = None;
        // Labels can follow a complete link in pipes or split the link into two halves.
        let operator = [
            ("-->", false, false, true),
            ("---", false, false, false),
            ("-.->", true, false, true),
            ("-.-", true, false, false),
            ("==>", false, true, true),
            ("===", false, true, false),
        ]
        .into_iter()
        .find(|(token, ..)| self.0.starts_with(token));
        let (dashed, thick, arrow) = if let Some((token, dashed, thick, arrow)) = operator {
            let rest = &self.0[token.len()..];
            if !arrow && rest.starts_with(['o', 'x', '-', '=', '>']) {
                return Err("unsupported link ending or length".into());
            }
            self.0 = rest.trim_start();
            (dashed, thick, arrow)
        } else {
            let (end, dashed, thick) = if self.take("--") {
                ("--", false, false)
            } else if self.take("-.") {
                (".-", true, false)
            } else if self.take("==") {
                ("==", false, true)
            } else {
                return Err(format!("expected a link near {:?}", self.0));
            };
            text = Some(self.label(end)?);
            let arrow = self.take(">");
            if !arrow && !dashed && !self.take(if thick { "=" } else { "-" }) {
                return Err("incomplete link".into());
            }
            (dashed, thick, arrow)
        };
        if text.is_none() && self.take("|") {
            text = Some(self.label("|")?);
        }
        let arrows = match (both, arrow) {
            (true, true) => Arrowheads::Both,
            (false, true) => Arrowheads::End,
            (false, false) => Arrowheads::None,
            (true, false) => return Err("incomplete bidirectional link".into()),
        };
        Ok(Link {
            text,
            arrows,
            dashed,
            thick,
        })
    }
}
