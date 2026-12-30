//! Size node outlines and extend orthogonal paths from the layout box to the outline.
use crate::{Point, Rect, Size};

/// Outline drawn within a node's rectangular layout bounds.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NodeShape {
    Rectangle,
    #[default]
    Rounded,
    Stadium,
    Circle,
    Diamond,
    Hexagon,
    Cylinder,
    Subroutine,
}

impl NodeShape {
    /// Reserve space around a padded label before the graph is laid out.
    pub fn enclosing_size(self, label: Size) -> Size {
        let Size {
            width: w,
            height: h,
        } = label;
        let (width, height) = match self {
            Self::Diamond => (w * 2., h * 2.),
            Self::Circle => (w.hypot(h), w.hypot(h)),
            Self::Stadium => (w + h, h),
            Self::Hexagon => (w + h / 2., h),
            Self::Cylinder => (w, h + 24.),
            Self::Subroutine => (w + 20., h),
            _ => (w, h),
        };
        Size { width, height }
    }

    pub(super) fn frame(self, w: f64, h: f64, radius: f64) -> String {
        let (x, y) = (w / 2., h / 2.);
        match self {
            Self::Circle => format!(r#"ellipse cx="{x}" cy="{y}" rx="{x}" ry="{y}""#),
            Self::Diamond => format!(r#"polygon points="{x},0 {w},{y} {x},{h} 0,{y}""#),
            Self::Hexagon => {
                let a = x.min(h / 4.);
                let b = w - a;
                format!(r#"polygon points="{a},0 {b},0 {w},{y} {b},{h} {a},{h} 0,{y}""#)
            }
            Self::Cylinder => {
                let r = y.min(8.);
                let bottom = h - r;
                format!(
                    r#"path d="M0 {r} A{x} {r} 0 0 1 {w} {r} V{bottom} A{x} {r} 0 0 1 0 {bottom}Z""#
                )
            }
            _ => {
                let r = match self {
                    Self::Rounded => radius,
                    Self::Stadium => x.min(y),
                    _ => 0.,
                };
                format!(r#"rect width="{w}" height="{h}" rx="{r}""#)
            }
        }
    }

    pub(super) fn detail(self, w: f64, h: f64) -> Option<String> {
        match self {
            Self::Cylinder => {
                let r = 8_f64.min(h / 2.);
                Some(format!("M0 {r} A{} {r} 0 0 0 {w} {r}", w / 2.))
            }
            Self::Subroutine => {
                let inset = 10_f64.min(w / 2.);
                Some(format!("M{inset} 0V{h} M{} 0V{h}", w - inset))
            }
            _ => None,
        }
    }

    // Keep the port's coordinate along its side. Move the endpoint inward
    // along the last segment until it meets the sloped or curved boundary.
    pub(super) fn contact(self, b: Rect, mut p: Point) -> Point {
        let (x, y) = (b.width / 2., b.height / 2.);
        let (dx, dy) = (p.x - b.x - x, p.y - b.y - y);
        let side = p.x == b.x || p.x == b.right();
        let (along, across, offset) = if side {
            (x, y, dy.abs())
        } else {
            (y, x, dx.abs())
        };
        let arc = |r: f64, d: f64| r - (r * r - d * d).max(0.).sqrt();
        let inset = match self {
            Self::Diamond => along * offset / across,
            Self::Circle => along * arc(1., offset / across),
            Self::Hexagon => {
                let a = x.min(y / 2.);
                if side {
                    a * offset / y
                } else {
                    y * (offset - x + a).max(0.) / a
                }
            }
            Self::Stadium => {
                let r = x.min(y);
                arc(r, (offset - across + r).max(0.))
            }
            Self::Cylinder => {
                let r = y.min(8.);
                if side {
                    x * arc(1., (offset - y + r).max(0.) / r)
                } else {
                    r * arc(1., offset / x)
                }
            }
            _ => return p,
        };
        if side {
            p.x -= inset.copysign(dx);
        } else {
            p.y -= inset.copysign(dy);
        }
        p
    }
}
