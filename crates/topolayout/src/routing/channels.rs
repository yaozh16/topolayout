//! Schedule a shared trunk as a single turn across the gap between two ranks.
use super::{Layers, Leg};
use crate::{Bundling, LayoutOptions, Routing};

type Ports = [Option<usize>; 2];
type Interval = (f64, f64, usize, usize);

impl Layers {
    // Keep reciprocal links in distinct lanes. Parallel links have their own
    // contacts, even when a larger fan on this face shares a contact.
    pub(super) fn bundle_ports(
        &self,
        opt: &LayoutOptions,
        ends: &mut [[f64; 2]],
        tree: bool,
        spine: bool,
    ) -> Vec<Ports> {
        let mut bus = vec![[None; 2]; self.links.len()];
        if opt.routing != Routing::Orthogonal || opt.bundling == Bundling::Off {
            return bus;
        }
        let mut faces = vec![Vec::new(); self.vertices.len() * 2];
        for (i, e) in self.links.iter().enumerate() {
            if spine && e.chain.len() == 2 {
                continue;
            }
            let (a, b) = (e.chain[0], *e.chain.last().unwrap());
            // Never join shortcuts on opposite sides of the central path.
            let left = spine && self.vertices[e.chain[1]].x < self.vertices[a].x;
            faces[2 * a].push(((e.reversed, left), b, i));
            faces[2 * b + 1].push(((e.reversed, left), a, i));
        }
        let mut fans = vec![];
        for (face, list) in faces.iter_mut().enumerate() {
            // Small terminal fans can share a single T junction.
            if list.len() < 2 {
                continue;
            }
            // Returning traffic to the same neighbor needs two visible
            // branches. Keep these contacts in neighbor order on both sides.
            list.sort_unstable_by_key(|p| p.1);
            let mut unique: Vec<_> = list
                .chunk_by(|a, b| a.1 == b.1)
                .filter(|p| p.len() == 1)
                .map(|p| p[0])
                .collect();
            unique.sort_unstable();
            for group in unique.chunk_by(|a, b| a.0 == b.0) {
                if group.len() < 2
                    || (!tree
                        && group.len() < 4
                        && group.iter().any(|&(_, v, _)| {
                            self.vertices[v].up.len() + self.vertices[v].down.len() > 1
                        }))
                {
                    continue;
                }
                let ids: Vec<_> = group.iter().map(|p| p.2).collect();
                fans.push((face, ids));
            }
        }
        // A short edge has just one turn, so prefer its larger fan.
        fans.sort_by_key(|(_, ids)| std::cmp::Reverse(ids.len()));
        for (key, (face, mut ids)) in fans.into_iter().enumerate() {
            let side = face % 2;
            ids.retain(|&i| self.links[i].chain.len() > 2 || bus[i][1 - side].is_none());
            if ids.len() < 2 {
                continue;
            }
            ids.sort_by(|&i, &j| ends[i][side].total_cmp(&ends[j][side]));
            let x = if ids.len() % 2 == 0 && ids.len() == faces[face].len() {
                (ends[ids[0]][side] + ends[*ids.last().unwrap()][side]) / 2.
            } else {
                ends[ids[ids.len() / 2]][side]
            };
            for i in ids {
                ends[i][side] = x;
                bus[i][side] = Some(key);
            }
        }
        bus
    }
}

struct Turn {
    lo: f64,
    hi: f64,
    from: f64,
    to: f64,
    track: usize,
}

impl Turn {
    fn cost(&self, b: &Turn) -> i32 {
        i32::from(self.lo < b.from && b.from < self.hi)
            + i32::from(b.lo < self.to && self.to < b.hi)
    }
}

// Each branch keeps its own endpoints. Only its turn height is shared.
pub(super) fn assign(band: &[Interval], buses: &[Ports], legs: &mut [Vec<Leg>]) -> usize {
    if band.len() < 2 {
        return band.len();
    }
    let mut turns: Vec<Turn> = Vec::with_capacity(band.len());
    let mut indices = Vec::with_capacity(band.len());
    let mut groups = std::collections::BTreeMap::new();
    for &(lo, hi, i, j) in band {
        let key = if j == 0 { buses[i][0] } else { None }.or_else(|| {
            if j + 1 == legs[i].len() {
                buses[i][1]
            } else {
                None
            }
        });
        let index = key.map_or(turns.len(), |id| *groups.entry(id).or_insert(turns.len()));
        if index == turns.len() {
            let l = legs[i][j];
            turns.push(Turn {
                lo,
                hi,
                from: l.from,
                to: l.to,
                track: 0,
            });
        } else {
            turns[index].lo = turns[index].lo.min(lo);
            turns[index].hi = turns[index].hi.max(hi);
        }
        indices.push(index);
    }
    let mut sorted: Vec<_> = (0..turns.len()).collect();
    sorted.sort_by(|&a, &b| turns[a].lo.total_cmp(&turns[b].lo));
    // Insertion compares the additional crossings on both sides of a turn.
    // Bound the search window instead of switching to a different objective.
    let mut order = Vec::with_capacity(sorted.len());
    for i in sorted {
        let n = order.len();
        let (mut pos, mut best, mut change) = (n, 0, 0);
        for j in (n.saturating_sub(256)..n).rev() {
            let other: &Turn = &turns[order[j]];
            change += turns[i].cost(other) - other.cost(&turns[i]);
            if change < best {
                best = change;
                pos = j
            }
        }
        order.insert(pos, i);
    }
    // Compute maximum previous track over a closed interval. Large bands
    // use coordinate compression and a range tree instead of all pairs.
    let mut count = 0;
    if turns.len() <= 64 {
        for (idx, &i) in order.iter().enumerate() {
            let track = order[..idx]
                .iter()
                .filter(|&&j| turns[j].lo <= turns[i].hi && turns[i].lo <= turns[j].hi)
                .map(|&j| turns[j].track + 1)
                .max()
                .unwrap_or(0);
            turns[i].track = track;
            count = count.max(track + 1);
        }
        if count > 3 && band.len() == turns.len() {
            count = compact(&mut turns, &mut order, count);
        }
    } else {
        let mut levels = Levels::new(&turns);
        for i in order {
            let t = &mut turns[i];
            t.track = levels.reserve(t.lo, t.hi);
            count = count.max(t.track + 1);
        }
    }
    for (&(_, _, i, j), k) in band.iter().zip(indices) {
        legs[i][j].track = turns[k].track
    }
    count
}

// Two turns can change order when both orders cost the same number of
// crossings. Schedule the longest chains of required turns first, and reuse
// vacant track intervals. The small-band limit bounds the quadratic work.
fn compact(turns: &mut [Turn], order: &mut [usize], current: usize) -> usize {
    let mut depth = [0; 64];
    let mut conflicts = [0u64; 64];
    for (pos, &i) in order.iter().enumerate().rev() {
        for &j in &order[pos + 1..] {
            if turns[i].lo <= turns[j].hi && turns[j].lo <= turns[i].hi {
                conflicts[i] |= 1 << j;
                conflicts[j] |= 1 << i;
                if turns[i].cost(&turns[j]) != turns[j].cost(&turns[i]) {
                    depth[i] = depth[i].max(depth[j] + 1);
                }
            }
        }
    }
    order.sort_by_key(|&i| std::cmp::Reverse(depth[i]));
    let mut used = [0u64; 64];
    let mut tracks = [0usize; 64];
    let mut count = 0;
    for (pos, &i) in order.iter().enumerate() {
        let mut floor = 0;
        for &j in &order[..pos] {
            if conflicts[i] & (1 << j) != 0 && turns[i].cost(&turns[j]) != turns[j].cost(&turns[i])
            {
                floor = floor.max(tracks[j] + 1);
            }
        }
        while floor < current && used[floor] & conflicts[i] != 0 {
            floor += 1;
        }
        if floor + 1 >= current {
            return current;
        }
        used[floor] |= 1 << i;
        tracks[i] = floor;
        count = count.max(floor + 1);
    }
    for (t, track) in turns.iter_mut().zip(tracks) {
        t.track = track;
    }
    count
}

// Range maximum with monotonic updates. Each stored height is larger than
// all previous heights in that interval, so pending values need no push.
struct Levels {
    x: Vec<f64>,
    max: Vec<usize>,
    cover: Vec<usize>,
}
impl Levels {
    fn new(turns: &[Turn]) -> Self {
        let mut x: Vec<_> = turns.iter().flat_map(|t| [t.lo, t.hi]).collect();
        x.sort_unstable_by(f64::total_cmp);
        x.dedup();
        let n = x.len().next_power_of_two() * 2;
        Self {
            x,
            max: vec![0; n],
            cover: vec![0; n],
        }
    }
    fn reserve(&mut self, lo: f64, hi: f64) -> usize {
        let base = self.max.len() / 2;
        let a = base + self.x.partition_point(|&x| x < lo);
        let b = base + self.x.partition_point(|&x| x < hi);
        let (mut l, mut r, mut height) = (a, b, 0);
        while l <= r {
            if l % 2 == 1 {
                height = height.max(self.max[l]);
                l += 1
            }
            if r % 2 == 0 {
                height = height.max(self.max[r]);
                r -= 1
            }
            l /= 2;
            r /= 2;
        }
        for mut i in [a, b] {
            while i > 0 {
                height = height.max(self.cover[i]);
                i /= 2
            }
        }
        let (mut l, mut r) = (a, b);
        while l <= r {
            if l % 2 == 1 {
                self.cover[l] = height + 1;
                self.max[l] = height + 1;
                l += 1
            }
            if r % 2 == 0 {
                self.cover[r] = height + 1;
                self.max[r] = height + 1;
                r -= 1
            }
            l /= 2;
            r /= 2;
        }
        for mut i in [a, b] {
            while i > 0 {
                self.max[i] = self.max[i].max(height + 1);
                i /= 2
            }
        }
        height
    }
}
