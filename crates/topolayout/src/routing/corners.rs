//! Round orthogonal bends without moving the original route or its crossings.
use super::obstacles::Obstacles;
use crate::{CornerLayout, LayoutResult, LineJump, Point, Rect};

impl LayoutResult {
    /// Quarter circles in edge and point order. The requested radius shrinks
    /// to fit short runs and avoid nodes and jumps on either crossing edge.
    pub fn rounded_corners(&self) -> impl Iterator<Item = CornerLayout> + '_ {
        self.rounded_corners_with_bounds(|b| b)
    }

    /// Use the visible node rectangles when layout bounds include extra padding.
    pub fn rounded_corners_with_bounds(
        &self,
        visible: impl Fn(Rect) -> Rect,
    ) -> impl Iterator<Item = CornerLayout> + '_ {
        let crossings = self.jumps.iter().map(|j| {
            j.arc_bounds(if j.style == LineJump::Gap {
                j.radius
            } else {
                1.
            })
        });
        let obstacles = Obstacles::new(self.nodes.iter().map(|n| visible(n.bounds)), crossings);
        self.edges
            .iter()
            .flat_map(|e| {
                e.points
                    .windows(3)
                    .enumerate()
                    .map(move |(i, p)| (e.id, i + 1, p))
            })
            .filter_map(move |(edge, point, p)| {
                let (a, b, c) = (p[0], p[1], p[2]);
                let horizontal = a.y == b.y && b.x == c.x;
                let vertical = a.x == b.x && b.y == c.y;
                if !horizontal && !vertical {
                    return None;
                }
                // Neighbouring bends can each use at most half of a shared run.
                let (dx, dy) = (c.x - a.x, c.y - a.y);
                let mut radius = self
                    .options
                    .corner_radius
                    .min(dx.abs() / 2.)
                    .min(dy.abs() / 2.);
                while radius >= 1. {
                    let (rx, ry) = (radius.copysign(dx), radius.copysign(dy));
                    let (start, end) = if horizontal {
                        (Point { x: b.x - rx, ..b }, Point { y: b.y + ry, ..b })
                    } else {
                        (Point { y: b.y - ry, ..b }, Point { x: b.x + rx, ..b })
                    };
                    let bounds = Rect {
                        x: start.x.min(end.x),
                        y: start.y.min(end.y),
                        width: radius,
                        height: radius,
                    };
                    if obstacles.clear(bounds, &[]) {
                        return Some(CornerLayout {
                            edge,
                            point,
                            start,
                            end,
                            radius,
                            clockwise: (rx * ry > 0.) == horizontal,
                        });
                    }
                    radius /= 2.;
                }
                None
            })
    }
}
