//! Find proper crossings in the final coordinate system without changing routes.
use super::obstacles::Obstacles;
use crate::*;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound::Excluded;

// Layout coordinates are finite. Normalize signed zero at shared boundaries.
#[derive(Clone, Copy, PartialEq)]
struct Coord(f64);
impl Eq for Coord {}
impl PartialOrd for Coord {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Coord {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.partial_cmp(&other.0).unwrap()
    }
}

struct Span {
    vertical: bool,
    fixed: f64,
    lo: f64,
    hi: f64,
    // A shared run has no single owner. Only the other line can jump it.
    owner: Option<(EdgeId, usize)>,
}

impl Span {
    fn bounds(&self) -> Rect {
        let len = self.hi - self.lo;
        if self.vertical {
            Rect {
                x: self.fixed,
                y: self.lo,
                width: 0.,
                height: len,
            }
        } else {
            Rect {
                x: self.lo,
                y: self.fixed,
                width: len,
                height: 0.,
            }
        }
    }

    // Split coincident runs at every bend and contact. This makes open-interval
    // intersections exclude T junctions, including branches on a shared trunk.
    fn collect(edges: &[EdgeLayout]) -> Vec<Self> {
        let mut events = Vec::new();
        for e in edges {
            for (segment, p) in e.points.windows(2).enumerate() {
                let (a, b) = (p[0], p[1]);
                let vertical = a.x == b.x;
                let (fixed, u, v) = if vertical {
                    (a.x, a.y, b.y)
                } else {
                    (a.y, a.x, b.x)
                };
                if u == v {
                    continue;
                }
                for (at, open) in [(u.min(v), true), (u.max(v), false)] {
                    events.push((vertical, Coord(fixed), Coord(at), open, e.id, segment));
                }
            }
        }
        events.sort_unstable();
        let mut spans = vec![];
        let mut active = BTreeSet::new();
        let mut lo = 0.;
        for (vertical, Coord(fixed), Coord(hi), open, i, j) in events {
            if !active.is_empty() && hi > lo {
                let owner = if active.len() == 1 {
                    active.first().copied()
                } else {
                    None
                };
                spans.push(Self {
                    vertical,
                    fixed,
                    lo,
                    hi,
                    owner,
                });
            }
            if open {
                active.insert((i, j));
            } else {
                active.remove(&(i, j));
            }
            lo = hi;
        }
        spans
    }
}

struct Crossing {
    ids: [usize; 2], // horizontal, vertical
    center: Point,
    room: [[f64; 2]; 2], // left/right, top/bottom
}

impl Crossing {
    // Process closes before vertical queries, then opens. Each line sees its
    // crossings in increasing coordinate order, so spacing needs one lookback.
    fn sweep(spans: &[Span]) -> Vec<Self> {
        let mut events = Vec::new();
        for (i, s) in spans.iter().enumerate() {
            if s.vertical {
                events.push((Coord(s.fixed), 1, i));
            } else {
                events.extend([(Coord(s.lo), 2, i), (Coord(s.hi), 0, i)]);
            }
        }
        events.sort_unstable();
        let mut last: Vec<Option<usize>> = vec![None; spans.len()];
        let mut live = BTreeMap::<Coord, usize>::new();
        let mut out: Vec<Self> = vec![];
        for (Coord(x), event, i) in events {
            let s = &spans[i];
            match event {
                0 => {
                    live.remove(&Coord(s.fixed));
                }
                2 => {
                    live.insert(Coord(s.fixed), i);
                }
                _ => {
                    for (&Coord(y), &j) in
                        live.range((Excluded(Coord(s.lo)), Excluded(Coord(s.hi))))
                    {
                        let h = &spans[j];
                        if h.owner.map(|v| v.0) == s.owner.map(|v| v.0) {
                            continue;
                        }
                        let mut hit = Self {
                            ids: [j, i],
                            center: Point { x, y },
                            room: [[x - h.lo, h.hi - x], [y - s.lo, s.hi - y]],
                        };
                        for (axis, id) in hit.ids.into_iter().enumerate() {
                            if let Some(prev) = last[id].replace(out.len()) {
                                let p = &mut out[prev];
                                let half = if axis == 0 {
                                    x - p.center.x
                                } else {
                                    y - p.center.y
                                } * 0.5;
                                p.room[axis][1] = half;
                                hit.room[axis][0] = half;
                            }
                        }
                        out.push(hit);
                    }
                }
            }
        }
        out
    }

    fn decorate(
        &self,
        spans: &[Span],
        obstacles: &Obstacles,
        opt: &LayoutOptions,
    ) -> Option<JumpLayout> {
        let mut best = None;
        let mut gap = None;
        let wanted = opt.jump_radius;
        for axis in [1, 0] {
            let Some((edge, segment)) = spans[self.ids[axis]].owner else {
                continue;
            };
            let [before, after] = self.room[axis];
            let free = before.min(after) * 0.8;
            let sides = if axis == 1 {
                [Side::Left, Side::Right]
            } else {
                [Side::Top, Side::Bottom]
            };
            let make = |style, side, radius| JumpLayout {
                edge,
                segment,
                center: self.center,
                radius,
                style,
                side,
            };
            if gap.is_none_or(|p: JumpLayout| p.radius < free.min(wanted)) {
                gap = Some(make(LineJump::Gap, sides[0], free.min(wanted)));
            }
            if opt.line_jump != LineJump::Arc {
                continue;
            }
            for (k, side) in sides.into_iter().enumerate() {
                let radius = free.min(self.room[1 - axis][k] * 0.8).min(wanted);
                if radius < wanted * 0.5 || best.is_some_and(|p: JumpLayout| p.radius >= radius) {
                    continue;
                }
                let arc = make(LineJump::Arc, side, radius);
                if obstacles.clear(arc.arc_bounds(0.), &self.ids) {
                    if radius == wanted {
                        return Some(arc);
                    }
                    best = Some(arc);
                }
            }
        }
        best.or(gap)
    }
}

impl JumpLayout {
    // Reserve the semicircle and an optional strip on the straight side.
    // The strip keeps bends on the opposite side clear of the crossing.
    pub(super) fn arc_bounds(&self, back: f64) -> Rect {
        let Point { x, y } = self.center;
        let r = self.radius;
        let (x, y, width, height) = match self.side {
            Side::Left => (x - r, y - r, r + back, 2. * r),
            Side::Right => (x - back, y - r, r + back, 2. * r),
            Side::Top => (x - r, y - r, 2. * r, r + back),
            Side::Bottom => (x - r, y - back, 2. * r, r + back),
        };
        Rect {
            x,
            y,
            width,
            height,
        }
    }
}

impl LayoutResult {
    pub(crate) fn with_jumps(mut self, opt: &LayoutOptions) -> Self {
        if opt.line_jump == LineJump::None
            || opt.routing != Routing::Orthogonal
            || self.edges.len() < 2
        {
            return self;
        }
        let spans = Span::collect(&self.edges);
        let hits = Crossing::sweep(&spans);
        if hits.is_empty() {
            return self;
        }
        let obstacles = if opt.line_jump == LineJump::Arc {
            Obstacles::new(
                self.nodes.iter().map(|n| n.bounds),
                spans.iter().map(Span::bounds),
            )
        } else {
            Obstacles::default()
        };
        self.jumps = hits
            .iter()
            .filter_map(|h| h.decorate(&spans, &obstacles, opt))
            .collect();
        // Input order matters for reversed links and for drawing multiple arcs
        // on a segment without backtracking.
        self.jumps.sort_unstable_by_key(|j| {
            let p = self.edges[j.edge].points[j.segment];
            let d = (j.center.x - p.x).abs() + (j.center.y - p.y).abs();
            (j.edge, j.segment, Coord(d))
        });
        self
    }
}
