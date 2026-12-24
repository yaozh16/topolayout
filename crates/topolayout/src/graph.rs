//! Split the graph and orient cycles without changing public node or edge IDs.
use crate::*;

#[derive(Default)]
pub(crate) struct Component {
    pub nodes: Vec<usize>,
    pub edges: Vec<usize>,
}
pub(crate) fn split(g: &Graph) -> Vec<Component> {
    let n = g.sizes.len();
    let mut neighbors = vec![vec![]; n];
    for &(a, b) in &g.edges {
        neighbors[a].push(b);
        neighbors[b].push(a)
    }
    let mut owner = vec![usize::MAX; n];
    let mut parts = vec![];
    for root in 0..n {
        if owner[root] != usize::MAX {
            continue;
        }
        let mut part = Component::default();
        let mut stack = vec![root];
        owner[root] = parts.len();
        while let Some(a) = stack.pop() {
            part.nodes.push(a);
            for &b in &neighbors[a] {
                if owner[b] == usize::MAX {
                    owner[b] = parts.len();
                    stack.push(b)
                }
            }
        }
        part.nodes.sort_unstable();
        parts.push(part)
    }
    for (i, &(a, _)) in g.edges.iter().enumerate() {
        parts[owner[a]].edges.push(i)
    }
    if !g.affinity.is_empty() {
        parts.sort_by_key(|c| c.nodes.iter().map(|&i| g.affinity[i]).min());
    }
    parts
}

#[derive(Default)]
pub(crate) struct Vertex {
    pub up: Vec<usize>,
    pub down: Vec<usize>,
    pub loops: Vec<usize>,
    pub size: Size,
    pub x: f64,
    pub y: f64,
}
pub(crate) struct Link {
    pub id: usize,
    pub chain: Vec<usize>,
    pub reversed: bool,
}
pub(crate) struct Layers {
    pub vertices: Vec<Vertex>,
    pub rows: Vec<Vec<usize>>,
    pub links: Vec<Link>,
}

impl Layers {
    pub fn build(
        g: &Graph,
        c: &Component,
        index: &[usize],
        sideways: bool,
    ) -> Result<Self, LayoutError> {
        let n = c.nodes.len();
        let mut vertices: Vec<_> = c
            .nodes
            .iter()
            .map(|&id| {
                let mut size = g.sizes[id];
                if sideways {
                    std::mem::swap(&mut size.width, &mut size.height)
                }
                Vertex {
                    size,
                    ..Default::default()
                }
            })
            .collect();
        let mut outgoing = vec![vec![]; n];
        for &id in &c.edges {
            let (a, b) = g.edges[id];
            let (a, b) = (index[a], index[b]);
            if a == b {
                vertices[a].loops.push(id)
            } else {
                outgoing[a].push(b)
            }
        }
        // Reverse postorder makes every non-back edge point forward.
        let order = Self::orient(&outgoing);
        let mut pos = vec![0; n];
        for (i, &v) in order.iter().enumerate() {
            pos[v] = i
        }
        let mut dag = vec![vec![]; n];
        let mut incoming = vec![0; n];
        let mut links = vec![];
        for &id in &c.edges {
            let (a, b) = g.edges[id];
            let (mut a, mut b) = (index[a], index[b]);
            if a == b {
                continue;
            }
            let reversed = pos[a] > pos[b];
            if reversed {
                std::mem::swap(&mut a, &mut b)
            }
            dag[a].push(b);
            incoming[b] += 1;
            links.push(Link {
                id,
                chain: vec![a, b],
                reversed,
            })
        }
        let mut rank = vec![0; n];
        for &a in &order {
            for &b in &dag[a] {
                rank[b] = rank[b].max(rank[a] + 1)
            }
        }
        // Pull sources towards their children when this shortens more edges than it extends.
        for &a in order.iter().rev() {
            if dag[a].len() > incoming[a] {
                rank[a] = dag[a].iter().map(|&b| rank[b] - 1).min().unwrap()
            }
        }
        let mut rows = vec![vec![]; 1 + *rank.iter().max().unwrap()];
        for (i, &r) in rank.iter().enumerate() {
            rows[r].push(i)
        }
        if !g.affinity.is_empty() {
            for row in &mut rows {
                row.sort_by_key(|&i| g.affinity[c.nodes[i]])
            }
        }
        // Each long edge owns a clear vertical slot through each intermediate layer.
        for link in &mut links {
            let b = link.chain.pop().unwrap();
            let a = link.chain[0];
            for row in &mut rows[rank[a] + 1..rank[b]] {
                if vertices.len() - n >= 200_000 {
                    return Err(LayoutError::TooManyWaypoints);
                }
                row.push(vertices.len());
                link.chain.push(vertices.len());
                vertices.push(Vertex::default())
            }
            link.chain.push(b);
            for pair in link.chain.windows(2) {
                vertices[pair[0]].down.push(pair[1]);
                vertices[pair[1]].up.push(pair[0])
            }
        }
        Ok(Self {
            vertices,
            rows,
            links,
        })
    }
    // Compare DFS with a sink-oriented order for reciprocal hubs. Visiting a
    // hub halfway through a fan can otherwise split its peers across ranks.
    fn orient(out: &[Vec<usize>]) -> Vec<usize> {
        let order = Self::order(out);
        if !out.iter().any(|v| v.len() >= 4) {
            return order;
        }
        let mut incoming = vec![Vec::new(); out.len()];
        for (i, row) in out.iter().enumerate() {
            for &j in row {
                incoming[j].push(i)
            }
        }
        let mut reduced = out.to_vec();
        let mut changed = false;
        for (i, row) in reduced.iter_mut().enumerate() {
            if row.len() >= 4 && row.len() == incoming[i].len() {
                let mut sorted = row.clone();
                sorted.sort_unstable();
                if sorted == incoming[i] {
                    row.clear();
                    changed = true;
                }
            }
        }
        if !changed {
            return order;
        }
        let candidate = Self::order(&reduced);
        let score = |seq: &[usize]| {
            let mut pos = vec![0; seq.len()];
            for (i, &v) in seq.iter().enumerate() {
                pos[v] = i
            }
            let mut backwards = 0;
            let mut rank = vec![0; seq.len()];
            for &a in seq {
                for &b in out[a].iter().chain(&incoming[a]) {
                    if pos[a] < pos[b] {
                        rank[b] = rank[b].max(rank[a] + 1)
                    }
                }
                backwards += out[a].iter().filter(|&&b| pos[b] < pos[a]).count();
            }
            let span: usize = out
                .iter()
                .enumerate()
                .map(|(a, row)| {
                    row.iter()
                        .map(|&b| usize::abs_diff(rank[a], rank[b]))
                        .sum::<usize>()
                })
                .sum();
            (backwards, span)
        };
        if score(&candidate) < score(&order) {
            candidate
        } else {
            order
        }
    }
    fn order(out: &[Vec<usize>]) -> Vec<usize> {
        let mut seen = vec![false; out.len()];
        let mut result = vec![];
        for root in 0..out.len() {
            if seen[root] {
                continue;
            }
            let mut stack = vec![(root, 0)];
            seen[root] = true;
            while let Some((a, i)) = stack.pop() {
                if let Some(&b) = out[a].get(i) {
                    stack.push((a, i + 1));
                    if !seen[b] {
                        seen[b] = true;
                        stack.push((b, 0))
                    }
                } else {
                    result.push(a)
                }
            }
        }
        result.reverse();
        result
    }
}
