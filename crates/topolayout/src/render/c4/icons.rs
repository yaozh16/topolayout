//! Draw the SVG symbols and frames for C4 elements.
use std::fmt::{self, Write};

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Person,
    External,
    Database,
    Component,
    System,
}

impl Icon {
    pub fn for_kind(kind: &str) -> Self {
        match kind {
            "Person" | "External Person" => Self::Person,
            "External System" => Self::External,
            "Database" | "External Database" => Self::Database,
            "Component" | "External Component" => Self::Component,
            _ => Self::System,
        }
    }

    pub fn extra_height(self) -> f64 {
        match self {
            Self::Person => 34.,
            Self::Database => 22.,
            _ => 0.,
        }
    }

    pub fn text_offset(self) -> f64 {
        match self {
            Self::Person => self.extra_height() / 2.,
            Self::Database => 5.,
            _ => 0.,
        }
    }

    fn palette(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Person => ("#563597", "#f5f1ff", "#9675cc"),
            Self::External => ("#45556b", "#f1f4f8", "#94a3b8"),
            Self::Database => ("#985016", "#fff7e9", "#d69a51"),
            Self::Component => ("#08675e", "#ebfaf6", "#51aa9d"),
            Self::System => ("#174d96", "#edf5ff", "#6399d9"),
        }
    }

    pub fn ink(self) -> &'static str {
        self.palette().0
    }

    pub fn draw(self, out: &mut String, w: f64, h: f64) -> fmt::Result {
        let (ink, fill, line) = self.palette();
        let cx = w / 2.;
        if matches!(self, Self::Database) {
            let foot = h - 9.;
            return writeln!(
                out,
                r#"<path d="M0 9 A{cx} 9 0 0 1 {w} 9 V{foot} A{cx} 9 0 0 1 0 {foot} Z M0 9 A{cx} 9 0 0 0 {w} 9" fill="{fill}" stroke="{line}" stroke-width="1.6"/>"#
            );
        }
        writeln!(
            out,
            r#"<rect width="{w}" height="{h}" rx="11" fill="{fill}" stroke="{line}" stroke-width="1.6"/>"#
        )?;
        if matches!(self, Self::Person) {
            writeln!(
                out,
                r#"<g transform="translate({cx} 21)" fill="{ink}"><circle r="7"/><path d="M-14 21 Q-14 9 0 9 Q14 9 14 21 Z"/></g>"#
            )?;
        }
        Ok(())
    }
}
