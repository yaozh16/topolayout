//! Assign boundary contacts and disjoint tracks in the gaps between ranks.
mod channels;
mod corners;
mod jumps;
mod labels;
pub(crate) mod obstacles;
pub(crate) mod path;
use crate::{
    graph::{Component, Layers},
    *,
};
#[derive(Clone, Copy, Default)]
struct Leg {
    from: f64,
    to: f64,
    track: usize,
}

pub(crate) fn simplify(points: &mut Vec<Point>) {
    let mut n = 0;
    for i in 0..points.len() {
        let p = points[i];
        if n > 0 && points[n - 1] == p {
            continue;
        }
        if n >= 2 {
            let (a, b) = (points[n - 2], points[n - 1]);
            if (a.x == b.x && b.x == p.x) || (a.y == b.y && b.y == p.y) {
                n -= 1
            }
        }
        points[n] = p;
        n += 1
    }
    points.truncate(n);
}

impl Layers {
    fn ports(&self, opt: &LayoutOptions, spine: bool) -> Vec<[f64; 2]> {
        let mut lists = vec![[vec![], vec![]]; self.vertices.len()];
        let mut ends = vec![[0.; 2]; self.links.len()];
        for (i, e) in self.links.iter().enumerate() {
            let k = e.chain.len() - 1;
            lists[e.chain[0]][0].push((self.vertices[e.chain[1]].x, i));
            lists[e.chain[k]][1].push((self.vertices[e.chain[k - 1]].x, i));
        }
        for (v, faces) in self.vertices.iter().zip(lists.iter_mut()) {
            for (side, list) in faces.iter_mut().enumerate() {
                list.sort_by(|a, b| a.0.total_cmp(&b.0));
                // Keep the through edge centered even for an asymmetric fan.
                let mut mid = (list.len() as f64 - 1.) / 2.;
                if spine && let Some(j) = list.iter().position(|&(x, _)| x == v.x) {
                    mid = j as f64;
                }
                let slots = mid.max(list.len() as f64 - 1. - mid) + 1.;
                let pitch = opt.port_spacing.min(v.size.width / (2. * slots));
                for (j, &(x, i)) in list.iter().enumerate() {
                    ends[i][side] =
                        if spine && list.len() == 2 && (x - v.x).abs() <= v.size.width * 0.35 {
                            x
                        } else {
                            v.x + (j as f64 - mid) * pitch
                        };
                }
            }
        }
        // Straighten short offsets by moving a lone port along its own face.
        for (i, link) in self.links.iter().enumerate() {
            let last = link.chain.len() - 1;
            for (side, index, near) in [(0, 0, 1), (1, last, last - 1)] {
                let id = link.chain[index];
                if lists[id][side].len() != 1 {
                    continue;
                }
                let v = &self.vertices[id];
                let target = if last == 1 {
                    ends[i][1 - side]
                } else {
                    self.vertices[link.chain[near]].x
                };
                if (target - v.x).abs() <= v.size.width * 0.35 {
                    ends[i][side] = target
                }
            }
        }
        ends
    }

    pub(crate) fn route(
        &mut self,
        g: &Graph,
        opt: &LayoutOptions,
        c: &Component,
        out: &mut LayoutResult,
        spine: bool,
    ) -> Result<(), LayoutError> {
        let mut ends = self.ports(opt, spine);
        let tree = self.links.len() + 1 == c.nodes.len();
        let buses = self.bundle_ports(opt, &mut ends, tree, spine);
        if !spine && self.vertices.len() > c.nodes.len() && opt.routing == Routing::Orthogonal {
            self.straighten(opt, &ends);
        }
        let mut rank = vec![0; self.vertices.len()];
        let mut bands = vec![vec![]; self.rows.len()];
        for (r, row) in self.rows.iter().enumerate() {
            for &id in row {
                rank[id] = r
            }
        }
        let mut legs = Vec::with_capacity(self.links.len());
        for (i, e) in self.links.iter().enumerate() {
            let mut path = Vec::with_capacity(e.chain.len() - 1);
            for (j, pair) in e.chain.windows(2).enumerate() {
                let from = if j == 0 {
                    ends[i][0]
                } else {
                    self.vertices[pair[0]].x
                };
                let to = if j + 2 == e.chain.len() {
                    ends[i][1]
                } else {
                    self.vertices[pair[1]].x
                };
                if from != to {
                    bands[rank[pair[0]]].push((from.min(to), from.max(to), i, j))
                }
                path.push(Leg { from, to, track: 0 })
            }
            legs.push(path)
        }
        // Greedy interval coloring. Horizontal runs can share a track if disjoint.
        let mut y = 0.;
        let sideways = matches!(
            opt.direction,
            Direction::LeftToRight | Direction::RightToLeft
        );
        // Reserve space in the middle band of each labeled path. Keep the
        // other ranks compact and leave clearance at both arrow contacts.
        let mut track_y = vec![opt.rank_spacing; bands.len()];
        if !g.labels.is_empty() {
            for link in &self.links {
                if let Some(label) = g.labels.get(&link.id) {
                    let span = if sideways {
                        label.size.width
                    } else {
                        label.size.height
                    };
                    let band = rank[link.chain[(link.chain.len() - 2) / 2]];
                    track_y[band] = track_y[band].max(span + 24.);
                }
            }
        }
        for (r, (row, band)) in self.rows.iter().zip(&mut bands).enumerate() {
            let h = row
                .iter()
                .map(|&i| self.vertices[i].size.height)
                .fold(0., f64::max);
            for &i in row {
                self.vertices[i].y = y + h / 2.
            }
            y += h;
            // Separate opposing vertical runs that would otherwise share an x.
            if band.len() > 1 {
                let mut departures: Vec<_> =
                    band.iter().map(|&(_, _, i, j)| legs[i][j].from).collect();
                departures.sort_by(f64::total_cmp);
                for (lo, hi, i, j) in band.iter_mut() {
                    let leg = legs[*i][*j];
                    if buses[*i][1].is_some()
                        || *j + 1 != legs[*i].len()
                        || departures
                            .binary_search_by(|x| x.total_cmp(&leg.to))
                            .is_err()
                    {
                        continue;
                    }
                    let dst = &self.vertices[*self.links[*i].chain.last().unwrap()];
                    let delta = opt
                        .port_spacing
                        .min(dst.size.width / (dst.up.len() + 1) as f64)
                        / 4.;
                    let to = leg.to + (leg.from - leg.to).clamp(-delta, delta);
                    legs[*i][*j].to = to;
                    ends[*i][1] = to;
                    *lo = leg.from.min(to);
                    *hi = leg.from.max(to);
                }
            }
            let count = channels::assign(band, &buses, &mut legs);
            let span = count.saturating_sub(1) as f64 * opt.edge_spacing;
            let gap = track_y[r].max(span + 2. * opt.edge_spacing);
            track_y[r] = y + (gap - span) / 2.;
            if r + 1 < self.rows.len() {
                y += gap
            }
        }
        let mut width = 0_f64;
        for v in &self.vertices {
            let x = v.x + v.size.width / 2.;
            width = width.max(x + v.loops.len() as f64 * opt.edge_spacing);
            // Nested loops use different right-hand ports and clearances.
            for (k, &id) in v.loops.iter().enumerate() {
                let reach = x + (k + 1) as f64 * opt.edge_spacing;
                let d = v.size.height * 0.5 * (k + 1) as f64 / (v.loops.len() + 1) as f64;
                out.edges[id].points = vec![
                    Point { x, y: v.y - d },
                    Point {
                        x: reach,
                        y: v.y - d,
                    },
                    Point {
                        x: reach,
                        y: v.y + d,
                    },
                    Point { x, y: v.y + d },
                ];
            }
        }
        if !width.is_finite() || !y.is_finite() {
            return Err(LayoutError::NumericOverflow);
        }
        for (i, e) in self.links.iter().enumerate() {
            let a = &self.vertices[e.chain[0]];
            let b = &self.vertices[*e.chain.last().unwrap()];
            let path = &mut out.edges[e.id].points;
            path.reserve_exact(2 + 2 * legs[i].iter().filter(|l| l.from != l.to).count());
            path.push(Point {
                x: ends[i][0],
                y: a.y + a.size.height / 2.,
            });
            if opt.routing == Routing::Orthogonal {
                for (j, l) in legs[i].iter().enumerate() {
                    if l.from == l.to {
                        continue;
                    }
                    let y = track_y[rank[e.chain[j]]] + l.track as f64 * opt.edge_spacing;
                    path.push(Point { x: l.from, y });
                    path.push(Point { x: l.to, y })
                }
            }
            path.push(Point {
                x: ends[i][1],
                y: b.y - b.size.height / 2.,
            });
            simplify(path);
            if e.reversed {
                path.reverse()
            }
        }

        // Transform local coordinates once. Pack components perpendicular to flow.
        let offset = if sideways { out.height } else { out.width };
        let offset = if offset > 0. {
            offset + opt.node_spacing
        } else {
            0.
        };
        let transform = |x: f64, t: f64| {
            let x = x + offset;
            match opt.direction {
                Direction::TopToBottom => Point { x, y: t },
                Direction::BottomToTop => Point { x, y: y - t },
                Direction::LeftToRight => Point { x: t, y: x },
                Direction::RightToLeft => Point { x: y - t, y: x },
            }
        };
        for (v, &id) in self.vertices.iter().zip(&c.nodes) {
            let p = transform(v.x, v.y);
            let rect = &mut out.nodes[id].bounds;
            rect.x = p.x - rect.width / 2.;
            rect.y = p.y - rect.height / 2.;
            if !rect.x.is_finite()
                || !rect.y.is_finite()
                || rect.right() <= rect.x
                || rect.bottom() <= rect.y
            {
                return Err(LayoutError::NumericOverflow);
            }
        }
        for &i in &c.edges {
            let points = &mut out.edges[i].points;
            for p in points.iter_mut() {
                *p = transform(p.x, p.y)
            }
            if points.len() < 2 || points.iter().any(|p| !p.x.is_finite() || !p.y.is_finite()) {
                return Err(LayoutError::Unroutable(i));
            }
        }
        if sideways {
            out.height = offset + width;
            out.width = out.width.max(y)
        } else {
            out.width = offset + width;
            out.height = out.height.max(y)
        }
        Ok(())
    }
}
