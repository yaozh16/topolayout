//! Read C4-PlantUML and Mermaid C4 into the same cards, boundaries and relations.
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
    mermaid: bool,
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
    both: bool,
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
        diagram.finish()
    }

    pub fn parse_mermaid<'a>(
        kind: &str,
        lines: impl Iterator<Item = (usize, &'a str)>,
    ) -> Result<Self, String> {
        let mut diagram = Self {
            mermaid: true,
            style: Style {
                font: topolayout::render::RenderConfig::default()
                    .font_family
                    .trim_end_matches(", sans-serif")
                    .to_owned(),
                ..Style::default()
            },
            ..Self::default()
        };
        let mut groups = Vec::new();
        let mut last = 0;
        for (number, line) in lines {
            last = number;
            if let Some(title) = line.strip_prefix("title ") {
                diagram.title = title.trim().to_owned();
            } else if line == "}" {
                groups
                    .pop()
                    .ok_or_else(|| format!("Mermaid line {number}: unexpected closing brace"))?;
            } else {
                diagram
                    .statement(line, number, &mut groups)
                    .map_err(|message| format!("Mermaid line {number}: {message}"))?;
            }
        }
        if !groups.is_empty() {
            return Err(format!("Mermaid line {last}: unclosed boundary"));
        }
        if kind == "C4Dynamic" {
            for (i, relation) in diagram.relations.iter_mut().enumerate() {
                relation.label = format!("{}. {}", i + 1, relation.label);
            }
        }
        diagram.finish()
    }

    fn source(&self) -> &'static str {
        if self.mermaid { "Mermaid" } else { "PUML" }
    }

    fn finish(self) -> Result<Self, String> {
        for r in &self.relations {
            for id in [&r.source, &r.target] {
                if !self.nodes.iter().any(|n| n.id == *id) {
                    return Err(format!(
                        "{} line {}: unknown endpoint {id}",
                        self.source(),
                        r.line
                    ));
                }
            }
        }
        Ok(self)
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
        let mut name = name.trim();
        let mut args = arguments(args)?;
        // Normalize Mermaid aliases before applying the shared C4 rules.
        if self.mermaid {
            name = match name {
                "UpdateElementStyle" | "UpdateRelStyle" | "UpdateLayoutConfig" if !boundary => {
                    eprintln!("Mermaid line {number}: {name} uses topolayout defaults");
                    return Ok(());
                }
                "RelIndex" if !args.is_empty() => {
                    args.remove(0);
                    "Rel"
                }
                "Rel_Back" if args.len() >= 2 => {
                    args.swap(0, 1);
                    "Rel"
                }
                "Rel_Right" => "Rel_R",
                "Rel_Left" => "Rel_L",
                "Rel_Up" => "Rel_U",
                "Rel_Down" => "Rel_D",
                "Node" | "Node_L" | "Node_R" => "Deployment_Node",
                _ => name,
            };
            args = mermaid_arguments(name, args);
        }
        let get = |i: usize| args.get(i).cloned().unwrap_or_default();
        let arity = args.len();
        let relation = matches!(name, "Rel" | "Rel_R" | "Rel_D" | "Lay_R")
            || self.mermaid && matches!(name, "Rel_L" | "Rel_U" | "BiRel");
        if relation {
            let lay = name == "Lay_R";
            if boundary || (lay && arity != 2) || (!lay && !(3..=4).contains(&arity)) {
                return Err(format!("invalid {name} arguments"));
            }
            if !matches!(name, "Rel" | "BiRel") {
                let (a, b) = if matches!(name, "Rel_L" | "Rel_U") {
                    (1, 0)
                } else {
                    (0, 1)
                };
                self.orders.push(Order {
                    source: get(a),
                    target: get(b),
                    horizontal: !matches!(name, "Rel_D" | "Rel_U"),
                    line: number,
                });
            }
            if !lay {
                self.relations.push(Relation {
                    source: get(0),
                    target: get(1),
                    label: get(2),
                    technology: get(3),
                    both: name == "BiRel",
                    line: number,
                });
            }
            return Ok(());
        }
        let (base, external) = if self.mermaid {
            name.strip_suffix("_Ext")
                .map_or((name, false), |s| (s, true))
        } else {
            (name, false)
        };
        let (kind, tech, max) = match base {
            "Person" => ("Person", false, 3),
            "System" if external => ("External System", false, 3),
            "System" => ("Software System", false, 3),
            "System_Ext" => ("External System", false, 3),
            "Container" => ("Container", true, 4),
            "ContainerDb" => ("Database", true, 4),
            "Component" => ("Component", true, 4),
            "System_Boundary" => ("Software System", false, 2),
            "Container_Boundary" => ("Container", false, 2),
            "Boundary" => ("Boundary", false, 3),
            "Enterprise_Boundary" if self.mermaid => ("Enterprise", false, 2),
            "Deployment_Node" if self.mermaid => ("Deployment Node", false, 3),
            "SystemDb" if self.mermaid => ("Database", false, 3),
            "ComponentDb" if self.mermaid => ("Database", true, 4),
            "SystemQueue" if self.mermaid => ("Queue", false, 3),
            "ComponentQueue" | "ContainerQueue" if self.mermaid => ("Queue", true, 4),
            _ => return Err(format!("unsupported C4 macro {name}")),
        };
        if boundary != (name.ends_with("Boundary") || name == "Deployment_Node")
            || !(2..=max).contains(&arity)
        {
            return Err(format!("invalid {name} declaration"));
        }
        let id = get(0);
        if self.groups.iter().chain(&self.nodes).any(|n| n.id == id) {
            return Err(format!("duplicate alias {id}"));
        }
        let item = Item {
            id,
            name: get(1),
            kind: if external && base != "System" {
                format!("External {kind}")
            } else {
                kind.into()
            },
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

// Named fields can omit earlier optional arguments. Tags, links and sprites
// have no representation in the local C4 cards.
fn mermaid_arguments(name: &str, args: Vec<String>) -> Vec<String> {
    let relation = name.starts_with("Rel") || name == "BiRel";
    let boundary = name.ends_with("Boundary") || name == "Deployment_Node";
    let tech = !boundary && (name.starts_with("Container") || name.starts_with("Component"));
    let limit = if relation || tech {
        4
    } else if name.ends_with("_Boundary") {
        2
    } else {
        3
    };
    let mut fields = Vec::new();
    for (i, arg) in args.iter().enumerate() {
        let (index, value) = match arg.split_once('=') {
            Some((key, value)) if key.starts_with('$') => {
                let index = match key.trim_end() {
                    "$techn" if relation => 3,
                    "$techn" if tech => 2,
                    "$descr" if !relation && !boundary => {
                        if tech {
                            3
                        } else {
                            2
                        }
                    }
                    "$type" if boundary => 2,
                    _ => continue,
                };
                (index, value.trim())
            }
            _ => (i, arg.as_str()),
        };
        if index < limit {
            if fields.len() <= index {
                fields.resize(index + 1, String::new());
            }
            fields[index] = crate::mermaid::breaks(value);
        }
    }
    fields
}
