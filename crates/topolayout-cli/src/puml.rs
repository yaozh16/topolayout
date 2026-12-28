//! Read the C4-PlantUML statements supported by the CLI without running a preprocessor.
mod export;
mod layout;

#[derive(Default)]
pub struct Diagram {
    pub title: String,
    pub nodes: Vec<Item>,
    pub groups: Vec<Item>,
    pub relations: Vec<Relation>,
    pub legend: String,
    pub style: Style,
    orders: Vec<Order>,
}

#[derive(Default)]
pub struct Style {
    pub font: String,
    pub legend_text: String,
    pub legend_fill: String,
    pub legend_border: String,
}

pub struct Item {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub technology: String,
    pub description: String,
    pub note: String,
    parent: Option<usize>,
}

pub struct Relation {
    source: String,
    target: String,
    pub label: String,
    pub technology: String,
    line: usize,
}

struct Order {
    source: String,
    target: String,
    horizontal: bool,
    line: usize,
}

impl Diagram {
    pub fn parse(input: &str) -> Result<Self, String> {
        let mut diagram = Self::default();
        let mut groups = vec![];
        let mut lines = input.lines().enumerate();
        let (mut started, mut ended) = (false, false);
        while let Some((i, raw)) = lines.next() {
            let line = raw.trim();
            let error = |message: &str| format!("PUML line {}: {message}", i + 1);
            if line.is_empty() || line.starts_with('\'') {
                continue;
            }
            if !started {
                if line.split_whitespace().next() != Some("@startuml") {
                    return Err(error("expected @startuml"));
                }
                started = true;
            } else if ended {
                return Err(error("expected a single diagram"));
            } else if line == "@enduml" {
                if !groups.is_empty() {
                    return Err(error("unclosed boundary"));
                }
                ended = true;
            } else if matches!(
                line,
                "!include <C4/C4_Context>"
                    | "!include <C4/C4_Container>"
                    | "!include <C4/C4_Component>"
                    | "LAYOUT_TOP_DOWN()"
            ) {
                // These built-ins select the supported vocabulary and default direction.
            } else if let Some(title) = line.strip_prefix("title ") {
                diagram.title = title.trim().to_owned();
            } else if let Some(style) = line.strip_prefix("skinparam ") {
                diagram.style.set(style).map_err(error)?;
            } else if line == "legend bottom" || line.starts_with("note right of ") {
                let target = line.strip_prefix("note right of ");
                let end = if target.is_some() {
                    "end note"
                } else {
                    "endlegend"
                };
                let mut block = Vec::new();
                loop {
                    let (_, text) = lines
                        .next()
                        .ok_or_else(|| error("unterminated text block"))?;
                    if text.trim() == end {
                        break;
                    }
                    block.push(text.trim());
                }
                let text = block.join("\n");
                if let Some(id) = target {
                    diagram
                        .nodes
                        .iter_mut()
                        .find(|n| n.id == id.trim())
                        .ok_or_else(|| error("unknown note target"))?
                        .note = text;
                } else {
                    diagram.legend = text
                }
            } else if line == "}" {
                groups
                    .pop()
                    .ok_or_else(|| error("unexpected boundary closing brace"))?;
            } else {
                diagram
                    .statement(line, i + 1, &mut groups)
                    .map_err(|message| error(&message))?;
            }
        }
        if !ended {
            return Err(format!(
                "PUML line {}: expected @enduml",
                input.lines().count() + 1
            ));
        }
        for r in &diagram.relations {
            for id in [&r.source, &r.target] {
                if !diagram.nodes.iter().any(|n| n.id == *id) {
                    return Err(format!("PUML line {}: unknown endpoint {id}", r.line));
                }
            }
        }
        Ok(diagram)
    }

    fn statement(
        &mut self,
        line: &str,
        number: usize,
        groups: &mut Vec<usize>,
    ) -> Result<(), String> {
        let boundary = line.ends_with('{');
        let call = line.strip_suffix('{').unwrap_or(line).trim_end();
        let (name, args) = call
            .strip_suffix(')')
            .and_then(|s| s.split_once('('))
            .ok_or_else(|| format!("unsupported C4 statement {line}"))?;
        let name = name.trim();
        let args = arguments(args)?;
        let get = |i: usize| args.get(i).cloned().unwrap_or_default();
        let arity = args.len();
        match name {
            "Rel" | "Rel_R" | "Rel_D" | "Lay_R" => {
                let lay = name == "Lay_R";
                if boundary || (lay && arity != 2) || (!lay && !(3..=4).contains(&arity)) {
                    return Err(format!("invalid {name} arguments"));
                }
                if name != "Rel" {
                    self.orders.push(Order {
                        source: get(0),
                        target: get(1),
                        horizontal: name != "Rel_D",
                        line: number,
                    });
                }
                if !lay {
                    self.relations.push(Relation {
                        source: get(0),
                        target: get(1),
                        label: get(2),
                        technology: get(3),
                        line: number,
                    });
                }
                return Ok(());
            }
            _ => {}
        }
        let (kind, tech, max) = match name {
            "Person" => ("Person", false, 3),
            "System" => ("Software System", false, 3),
            "System_Ext" => ("External System", false, 3),
            "Container" => ("Container", true, 4),
            "ContainerDb" => ("Database", true, 4),
            "Component" => ("Component", true, 4),
            "System_Boundary" => ("Software System", false, 2),
            "Container_Boundary" => ("Container", false, 2),
            "Boundary" => ("Boundary", false, 3),
            _ => return Err(format!("unsupported C4 macro {name}")),
        };
        if boundary != name.ends_with("Boundary") || !(2..=max).contains(&arity) {
            return Err(format!("invalid {name} declaration"));
        }
        let id = get(0);
        if self.groups.iter().chain(&self.nodes).any(|n| n.id == id) {
            return Err(format!("duplicate alias {id}"));
        }
        let item = Item {
            id,
            name: get(1),
            kind: kind.into(),
            parent: groups.last().copied(),
            technology: if tech { get(2) } else { String::new() },
            description: get(if tech { 3 } else { 2 }),
            note: String::new(),
        };
        if boundary {
            groups.push(self.groups.len());
            self.groups.push(item)
        } else {
            self.nodes.push(item)
        }
        Ok(())
    }
}

impl Style {
    fn set(&mut self, source: &str) -> Result<(), &'static str> {
        let (key, value) = source
            .trim()
            .split_once(char::is_whitespace)
            .ok_or("expected skinparam value")?;
        let value = value.trim().trim_matches('"');
        if key == "defaultFontName" {
            self.font = value.into();
            return Ok(());
        }
        let field = match key {
            "legendFontColor" => &mut self.legend_text,
            "legendBackgroundColor" => &mut self.legend_fill,
            "legendBorderColor" => &mut self.legend_border,
            _ => return Err("unsupported skinparam"),
        };
        if !value.starts_with('#')
            || !matches!(value.len(), 4 | 7)
            || !value[1..].bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err("expected a hex color");
        }
        *field = value.into();
        Ok(())
    }
}

// Only unquoted commas delimit arguments. Preserve explicit label line breaks.
fn arguments(source: &str) -> Result<Vec<String>, String> {
    let mut fields = vec![];
    let mut value = String::new();
    let mut quoted = false;
    let mut chars = source.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => {
                fields.push(value.trim().into());
                value.clear()
            }
            '\\' if quoted => match chars.next() {
                Some('n') => value.push('\n'),
                Some(c @ ('"' | '\\')) => value.push(c),
                Some(c) => {
                    value.push('\\');
                    value.push(c)
                }
                None => return Err("incomplete escape".into()),
            },
            _ => value.push(c),
        }
    }
    if quoted {
        return Err("unterminated quoted string".into());
    }
    fields.push(value.trim().into());
    Ok(fields)
}
