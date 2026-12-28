//! Fit captions beside routed paths and include them in the final canvas.
use crate::{
    Constraint, EdgeId, EdgeLabelLayout, EdgeLayout, Graph, LayoutError, LayoutOptions,
    LayoutResult, Point, Rect, Size,
};

impl EdgeLabelLayout {
    /// A leader from the route to the nearest point on a displaced label.
    /// Adjacent labels need no leader.
    pub fn leader(&self) -> Option<[Point; 2]> {
        let a = self.anchor;
        let b = self.bounds;
        let end = Point {
            x: a.x.clamp(b.x, b.right()),
            y: a.y.clamp(b.y, b.bottom()),
        };
        ((a.x - end.x).hypot(a.y - end.y) > self.gap + 1e-6).then_some([a, end])
    }
}

impl LayoutResult {
    pub(crate) fn with_labels(mut self, graph: &Graph, custom: bool) -> Result<Self, LayoutError> {
        if graph.labels.is_empty() {
            return Ok(self);
        }
        let mut space = Space::new(&self, &[]);
        // A leader can cross a frame, but the caption must clear the entire
        // border. Keep both away from group titles.
        for group in &self.groups {
            let b = group.bounds;
            space.boxes.push(Rect {
                height: graph.groups.titles[group.id].height,
                ..b
            });
            let a = Point { x: b.x, y: b.y };
            let c = Point {
                x: b.right(),
                y: b.bottom(),
            };
            let bottom = Point { x: a.x, y: c.y };
            let right = Point { x: c.x, y: a.y };
            space.lines.extend([
                (usize::MAX, a, bottom),
                (usize::MAX, bottom, c),
                (usize::MAX, c, right),
            ]);
        }
        space.fixed_origin = custom
            || graph
                .rules
                .iter()
                .any(|r| matches!(r.kind, Constraint::Pin(_)));
        let (mut left, mut top) = (0_f64, 0_f64);
        for (&id, caption) in &graph.labels {
            let edge = &mut self.edges[id];
            let mut label = space.place(edge, caption.size)?;
            let b = label.bounds;
            left = left.min(b.x);
            top = top.min(b.y);
            self.width = self.width.max(b.right());
            self.height = self.height.max(b.bottom());
            label.text.clone_from(&caption.text);
            edge.label = Some(Box::new(label));
        }
        if left < 0. || top < 0. {
            self.translate(-left, -top);
        }
        if !self.width.is_finite() || !self.height.is_finite() {
            return Err(LayoutError::NumericOverflow);
        }
        Ok(self)
    }

    // Views derive their regions and bundles from these final coordinates.
    fn translate(&mut self, dx: f64, dy: f64) {
        let shift = |b: &mut Rect| {
            b.x += dx;
            b.y += dy;
        };
        for n in &mut self.nodes {
            shift(&mut n.bounds);
        }
        for g in &mut self.groups {
            shift(&mut g.bounds);
        }
        for e in &mut self.edges {
            for p in &mut e.points {
                p.x += dx;
                p.y += dy;
            }
            if let Some(l) = &mut e.label {
                shift(&mut l.bounds);
                l.anchor.x += dx;
                l.anchor.y += dy;
            }
        }
        for j in &mut self.jumps {
            j.center.x += dx;
            j.center.y += dy;
        }
        self.width += dx;
        self.height += dy;
    }

    /// Place horizontal label boxes in request order. Reserve extra rectangles
    /// for items such as group headings. Include text padding in each size.
    ///
    /// Boxes can extend outside the drawing. Include them in the rendered bounds
    /// and draw the optional [leader](EdgeLabelLayout::leader) for each box.
    /// Existing geometry and the drawing's width and height stay unchanged.
    pub fn place_edge_labels(
        &self,
        labels: &[(EdgeId, Size)],
        reserved: &[Rect],
    ) -> Result<Vec<EdgeLabelLayout>, LayoutError> {
        let mut space = Space::new(self, reserved);
        let mut result = Vec::with_capacity(labels.len());
        for &(id, size) in labels {
            let edge = self.edges.get(id).ok_or(LayoutError::UnknownEdge(id))?;
            if ![size.width, size.height]
                .iter()
                .all(|v| v.is_finite() && *v > 0.)
            {
                return Err(LayoutError::InvalidSize);
            }
            result.push(space.place(edge, size)?);
        }
        Ok(result)
    }
}

struct Space {
    boxes: Vec<Rect>,
    lines: Vec<(EdgeId, Point, Point)>,
    fixed_origin: bool,
    options: LayoutOptions,
    extent: f64,
}

fn around(p: Point, r: f64) -> Rect {
    Rect {
        x: p.x - r,
        y: p.y - r,
        width: r * 2.,
        height: r * 2.,
    }
}

impl Space {
    fn new(layout: &LayoutResult, reserved: &[Rect]) -> Self {
        let mut boxes = reserved.to_vec();
        boxes.extend(layout.nodes.iter().map(|n| n.bounds));
        boxes.extend(layout.jumps.iter().map(|j| around(j.center, j.radius)));
        let mut lines = vec![];
        for e in &layout.edges {
            if let Some(label) = &e.label {
                boxes.push(label.bounds);
                if let Some([a, b]) = label.leader() {
                    lines.push((e.id, a, b));
                }
            }
            if let Some(&end) = e.points.last() {
                boxes.push(around(end, layout.options.arrow_size));
            }
            lines.extend(e.points.windows(2).map(|p| (e.id, p[0], p[1])));
        }
        Self {
            boxes,
            lines,
            fixed_origin: false,
            options: layout.options,
            extent: layout.width.max(layout.height),
        }
    }

    // Try the preferred gap first, then search successive routing channels
    // out to the drawing boundary. Always advance past a large custom gap.
    fn distances(&self) -> impl Iterator<Item = f64> + '_ {
        std::iter::successors(Some(self.options.edge_label_gap), |&gap| {
            let next = self.options.edge_spacing.max(2. * gap);
            (next > gap && next <= self.extent).then_some(next)
        })
    }

    fn place(&mut self, edge: &EdgeLayout, size: Size) -> Result<EdgeLabelLayout, LayoutError> {
        let label = self
            .locate(edge, size)
            .ok_or(LayoutError::Unroutable(edge.id))?;
        if let Some([a, b]) = label.leader() {
            self.lines.push((edge.id, a, b));
        }
        self.boxes.push(label.bounds);
        Ok(label)
    }

    fn clear(&self, b: Rect, edge: EdgeId, segment: &[Point]) -> bool {
        if self.fixed_origin && (b.x < 0. || b.y < 0.) {
            return false;
        }
        let padded = b.expanded(self.options.edge_label_clearance);
        !self.boxes.iter().any(|r| padded.overlaps(*r))
            && !self.lines.iter().any(|&(id, start, end)| {
                // Only the attachment segment may enter the clearance zone.
                // Other legs of the same polyline still need space.
                let area = if id == edge && segment == [start, end] {
                    b
                } else {
                    padded
                };
                area.crosses(start, end)
            })
    }

    fn locate(&self, edge: &EdgeLayout, size: Size) -> Option<EdgeLabelLayout> {
        let length = |p: &[Point]| (p[0].x - p[1].x).hypot(p[0].y - p[1].y);
        let total: f64 = edge.points.windows(2).map(length).sum();
        let mut best = None;
        let mut cost = f64::INFINITY;
        let mut start = 0.;
        // Compare positions along the whole polyline. Short segments and
        // shared trunks are less useful than an unobstructed middle span.
        for (segment, p) in edge.points.windows(2).enumerate() {
            let len = length(p);
            let vertical = (p[0].x - p[1].x).abs() < (p[0].y - p[1].y).abs();
            let extent = if vertical { size.height } else { size.width };
            let steps = ((len / 40.) as usize).min(12) * 2 + 1;
            for i in 0..steps {
                let t = (i as f64 + 0.5) / steps as f64;
                let anchor = Point {
                    x: p[0].x + (p[1].x - p[0].x) * t,
                    y: p[0].y + (p[1].y - p[0].y) * t,
                };
                let center = (start + t * len - total / 2.).abs() / total.max(1.);
                let overlap = (extent / 2. - len * t.min(1. - t)).max(0.);
                let mut base = 40. * center + 0.35 * overlap;
                if base >= cost {
                    continue;
                }
                let zone = around(anchor, self.options.edge_label_anchor_radius);
                if self
                    .lines
                    .iter()
                    .any(|&(id, a, b)| id != edge.id && zone.crosses(a, b))
                {
                    base += 100.;
                }
                if base >= cost {
                    continue;
                }
                // Prefer a close fit. Move farther from the path only when
                // there is no clear space alongside it.
                for sign in [1., -1.] {
                    let (dx, dy) = if vertical { (sign, 0.) } else { (0., -sign) };
                    for gap in self.distances() {
                        let score = base + (gap - self.options.edge_label_gap) * 1.5;
                        if score >= cost {
                            break;
                        }
                        let bounds = Rect {
                            x: anchor.x - size.width / 2. + dx * (gap + size.width / 2.),
                            y: anchor.y - size.height / 2. + dy * (gap + size.height / 2.),
                            width: size.width,
                            height: size.height,
                        };
                        if self.clear(bounds, edge.id, p) {
                            let label = EdgeLabelLayout {
                                edge: edge.id,
                                gap: self.options.edge_label_gap,
                                text: vec![],
                                segment,
                                anchor,
                                bounds,
                            };
                            // A longer leader is useful only if its path remains readable.
                            if let Some([a, b]) = label.leader()
                                && self.boxes.iter().any(|r| r.crosses(a, b))
                            {
                                break;
                            }
                            cost = score;
                            best = Some(label);
                            break;
                        }
                    }
                }
            }
            start += len;
        }
        // When both normal directions are blocked, try a diagonal leader to
        // a nearby free corner before moving the label outside the drawing.
        best.or_else(|| self.diagonal(edge, size)).or_else(|| {
            let p = edge.points.windows(2).next()?;
            let anchor = Point {
                x: (p[0].x + p[1].x) * 0.5,
                y: (p[0].y + p[1].y) * 0.5,
            };
            let right = self
                .boxes
                .iter()
                .map(|b| b.right())
                .chain(self.lines.iter().map(|(_, a, b)| a.x.max(b.x)))
                .fold(anchor.x, f64::max);
            let bounds = Rect {
                x: right
                    + self
                        .options
                        .edge_label_gap
                        .max(self.options.edge_label_clearance),
                y: (anchor.y - size.height / 2.).max(0.),
                width: size.width,
                height: size.height,
            };
            Some(EdgeLabelLayout {
                edge: edge.id,
                gap: self.options.edge_label_gap,
                text: vec![],
                segment: 0,
                anchor,
                bounds,
            })
        })
    }

    fn diagonal(&self, edge: &EdgeLayout, size: Size) -> Option<EdgeLabelLayout> {
        for radius in self.distances() {
            for (segment, p) in edge.points.windows(2).enumerate() {
                let anchor = Point {
                    x: (p[0].x + p[1].x) * 0.5,
                    y: (p[0].y + p[1].y) * 0.5,
                };
                for (u, v) in [(1., 1.), (1., 0.5), (0.5, 1.), (1., 0.25), (0.25, 1.)] {
                    for (dx, dy) in [(u, v), (-u, v), (u, -v), (-u, -v)] {
                        let end = Point {
                            x: anchor.x + radius * dx,
                            y: anchor.y + radius * dy,
                        };
                        let bounds = Rect {
                            x: if dx < 0. { end.x - size.width } else { end.x },
                            y: if dy < 0. { end.y - size.height } else { end.y },
                            width: size.width,
                            height: size.height,
                        };
                        if self.clear(bounds, edge.id, p)
                            && !self.boxes.iter().any(|b| b.crosses(anchor, end))
                        {
                            return Some(EdgeLabelLayout {
                                edge: edge.id,
                                gap: self.options.edge_label_gap,
                                text: vec![],
                                segment,
                                anchor,
                                bounds,
                            });
                        }
                    }
                }
            }
        }
        None
    }
}
