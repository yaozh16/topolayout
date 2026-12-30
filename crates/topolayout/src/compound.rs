//! Collapse child groups to measured rectangles, then expand in canvas coordinates.
mod boundary;
mod channels;
mod direct;
mod peers;
mod terminals;
use crate::{
    routing::{path::connect, simplify},
    *,
};
use boundary::{Boundary, Trunks};

#[derive(Default)]
struct Scope {
    items: Vec<usize>,
    links: Vec<usize>,
    graph: Graph,
    drawing: LayoutResult,
    branches: std::collections::BTreeMap<EdgeId, Vec<EdgeId>>,
    boundary: Boundary,
    direct: std::collections::BTreeMap<EdgeId, peers::Route>,
    padding: f64,
    title: Size,
}

impl Scope {
    // Boundary lanes and the title can share the top inset. Keep the other
    // three sides at their routing padding even when the title is tall.
    fn frame(&self, padding: f64) -> Rect {
        Rect {
            width: (self.drawing.width + 2. * padding).max(self.title.width),
            height: self.drawing.height + padding.max(self.title.height) + padding,
            ..Rect::default()
        }
    }

    fn content_offset(&self, width: f64, padding: f64, custom: bool) -> Point {
        let pinned = self
            .graph
            .rules
            .iter()
            .any(|r| matches!(r.kind, Constraint::Pin(_) | Constraint::Arrange(..)));
        Point {
            x: if custom || pinned {
                padding
            } else {
                padding.max((width - self.drawing.width) / 2.)
            },
            y: padding.max(self.title.height),
        }
    }
}

struct Tree {
    n: usize,
    root: usize,
    parent: Vec<usize>,
    depth: Vec<usize>,
    local: Vec<usize>,
    bounds: Vec<Rect>,
    order: Vec<usize>,
    scopes: Vec<Scope>,
}
impl Graph {
    // Once the node count is fixed, groups follow leaves in the tree and output.
    fn item_index(&self, id: usize) -> usize {
        let n = self.sizes.len();
        if id < n { id } else { n + !id }
    }

    fn endpoints(&self, id: EdgeId) -> (usize, usize) {
        let (a, b) = self.edges[id];
        (self.item_index(a), self.item_index(b))
    }
}

impl Tree {
    fn new(g: &Graph, opt: &LayoutOptions) -> Result<Self, LayoutError> {
        let n = g.sizes.len();
        let root = n + g.groups.parents.len();
        let mut tree = Tree {
            n,
            root,
            parent: vec![root; root],
            depth: vec![0; root + 1],
            local: vec![0; root],
            bounds: vec![Rect::default(); root + 1],
            order: vec![root],
            scopes: (n..=root).map(|_| Scope::default()).collect(),
        };
        // Global item indices put all groups after the original leaves.
        for item in 0..root {
            let group = if item < n {
                g.groups.members.get(&item).copied()
            } else {
                g.groups.parents[item - n]
            };
            let p = group.map_or(root, |k| k + n);
            tree.parent[item] = p;
            let scope = &mut tree.scopes[p - n];
            tree.local[item] = scope.items.len();
            scope.items.push(item);
            if item < n {
                tree.bounds[item].width = g.sizes[item].width;
                tree.bounds[item].height = g.sizes[item].height
            }
        }
        let mut k = 0;
        while k < tree.order.len() {
            let p = tree.order[k];
            k += 1;
            for &i in &tree.scopes[p - n].items {
                tree.depth[i] = tree.depth[p] + 1;
                if i >= n {
                    tree.order.push(i)
                }
            }
        }
        if !g.affinity.is_empty() {
            let mut keys = g.affinity.clone();
            keys.resize(root + 1, usize::MAX);
            for &p in tree.order.iter().rev() {
                let s = &mut tree.scopes[p - n];
                s.graph.affinity = s.items.iter().map(|&i| keys[i]).collect();
                keys[p] = s.graph.affinity.iter().copied().min().unwrap_or(usize::MAX);
            }
        }
        // An edge is laid out once, at its lowest common ancestor.
        let mut trunks = Trunks::new(
            g,
            opt.bundling == Bundling::Auto && opt.routing == Routing::Orthogonal,
        );
        for id in 0..g.edges.len() {
            let (source, target) = g.endpoints(id);
            let (mut a, mut b) = (source, target);
            while tree.depth[a] > tree.depth[b] {
                a = tree.parent[a]
            }
            while tree.depth[b] > tree.depth[a] {
                b = tree.parent[b]
            }
            while tree.parent[a] != tree.parent[b] {
                a = tree.parent[a];
                b = tree.parent[b]
            }
            let leader = trunks.assign(g, id, a, b);
            for (mut v, end, incoming) in [(source, a, false), (target, b, true)] {
                while v != end {
                    let child = tree.local[v];
                    v = tree.parent[v];
                    tree.scopes[v - n]
                        .boundary
                        .register(leader, child, incoming);
                }
            }
            let s = &mut tree.scopes[tree.parent[a] - n];
            if leader != id {
                s.branches.entry(leader).or_default().push(id);
                continue;
            }
            if let Some(&[from, to]) = g.ports.get(&id) {
                let pair = [from.filter(|_| a == source), to.filter(|_| b == target)];
                if pair != [None, None] {
                    s.graph.ports.insert(s.links.len(), pair);
                }
            }
            if let Some(label) = g.labels.get(&id) {
                s.graph.labels.insert(s.links.len(), label.clone());
            }
            s.links.push(id);
            s.graph.edges.push((tree.local[a], tree.local[b]));
        }
        for r in &g.rules {
            let ids: Vec<_> = r.items.iter().map(|&i| g.item_index(i)).collect();
            let p = tree.parent[ids[0]];
            if ids.iter().any(|&i| tree.parent[i] != p) {
                return Err(LayoutError::ConstraintConflict);
            }
            let items = ids.iter().map(|&i| tree.local[i]).collect();
            tree.scopes[p - n].graph.rules.push(Rule {
                kind: r.kind.clone(),
                items,
            });
        }
        Ok(tree)
    }

    fn place(
        &mut self,
        g: &Graph,
        opt: &LayoutOptions,
        custom: Option<&dyn LayoutAlgorithm>,
    ) -> Result<(), LayoutError> {
        let auto = custom.is_none()
            && opt.algorithm == Algorithm::Layered
            && opt.routing == Routing::Orthogonal;
        for &p in self.order.iter().rev() {
            let s = &mut self.scopes[p - self.n];
            if p != self.root {
                s.title = g.groups.titles[p - self.n];
                if opt.bundling == Bundling::Off && opt.routing == Routing::Orthogonal {
                    s.boundary.port_spacing = Some(opt.port_spacing);
                }
                s.padding = s.boundary.padding(opt, 0);
            }
            for &item in &s.items {
                let b = self.bounds[item];
                s.graph.sizes.push(Size {
                    width: b.width,
                    height: b.height,
                });
            }
            layout::equalize_groups(&mut s.graph);
            let s = &self.scopes[p - self.n];
            let mut plan = peers::Plan::default();
            let mut local = *opt;
            if auto {
                local.direction = self.terminal_direction(p, opt.direction);
            }
            // An intermediate gate belongs to boundary routing. Only actual
            // sibling endpoints can share a permanent contact in this scope.
            let drawing = layout::solve_with(
                &s.graph,
                &local,
                custom,
                |component, out| auto && plan.place(self, s, g, opt, component, out),
                |edge| {
                    let (a, b) = s.graph.edges[edge];
                    (s.items[a], s.items[b]) == g.endpoints(s.links[edge])
                },
            )
            .map_err(|e| match e {
                LayoutError::Unroutable(i) if i < s.links.len() => {
                    LayoutError::Unroutable(s.links[i])
                }
                other => other,
            })?;
            let vertical = matches!(
                opt.direction,
                Direction::TopToBottom | Direction::BottomToTop
            );
            for (group, padding, mirror) in plan.groups {
                let child = &mut self.scopes[group - self.n];
                child.padding = padding;
                child.boundary.remove_direct(&plan.routes);
                if mirror {
                    child.mirror(vertical);
                }
            }
            let s = &mut self.scopes[p - self.n];
            s.drawing = drawing;
            s.direct = plan.routes;
            if custom.is_none()
                && opt.algorithm == Algorithm::Layered
                && s.graph.ports.is_empty()
                && s.direct.is_empty()
            {
                if auto && p != self.root {
                    s.pack_members(&local);
                }
                s.orient(local.direction);
            }
            self.bounds[p] = s.frame(s.padding);
        }
        for &p in &self.order {
            let s = &mut self.scopes[p - self.n];
            let origin = s.content_offset(self.bounds[p].width, s.padding, custom.is_some());
            let (dx, dy) = (self.bounds[p].x + origin.x, self.bounds[p].y + origin.y);
            for (&item, node) in s.items.iter().zip(&s.drawing.nodes) {
                self.bounds[item] = node.bounds;
                self.bounds[item].x += dx;
                self.bounds[item].y += dy;
            }
            for edge in &mut s.drawing.edges {
                for point in &mut edge.points {
                    point.x += dx;
                    point.y += dy
                }
            }
        }
        Ok(())
    }

    // Continue from each boundary through its direct children, so that
    // unrelated groups are obstacles even when they contain empty space.
    fn extend(
        &self,
        node: usize,
        group: usize,
        path: &mut Vec<Point>,
        id: usize,
        leader: usize,
        port: Option<Port>,
    ) -> Result<(), LayoutError> {
        let mut chain = vec![];
        let mut current = node;
        while current != group {
            chain.push(current);
            current = self.parent[current]
        }
        for &child in chain.iter().rev() {
            let p = *path.last().unwrap();
            let b = self.bounds[child];
            let parent = self.parent[child];
            let scope = &self.scopes[parent - self.n];
            let gate = scope.boundary.between(self.bounds[parent], p, leader);
            let mut offset = gate.offset;
            if child >= self.n {
                // A single remaining gate can line up with its destination through
                // nested frames. Multiple gates retain their physical order.
                let aim = if self.scopes[child - self.n].boundary.single_lane() {
                    port.unwrap_or(Port {
                        offset: 0.5,
                        ..gate
                    })
                    .point(self.bounds[node])
                } else {
                    p
                };
                offset = match gate.side {
                    Side::Top | Side::Bottom => (aim.x - b.x) / b.width,
                    _ => (aim.y - b.y) / b.height,
                }
                .clamp(0.1, 0.9);
            }
            if child != node || port.is_none() {
                offset = scope.boundary.free_offset(
                    Port { offset, ..gate },
                    b,
                    self.local[child],
                    &scope.drawing,
                );
            }
            let dest = port
                .filter(|_| child == node)
                .unwrap_or(Port { offset, ..gate })
                .point(b);
            let boxes = scope
                .items
                .iter()
                .map(|&i| self.bounds[i])
                .collect::<Vec<_>>();
            path.extend(
                scope
                    .boundary
                    .branch(p, dest, gate, scope.padding, &boxes)
                    .ok_or(LayoutError::Unroutable(id))?,
            );
        }
        Ok(())
    }
}

pub(crate) fn solve(
    g: &Graph,
    opt: &LayoutOptions,
    custom: Option<&dyn LayoutAlgorithm>,
) -> Result<LayoutResult, LayoutError> {
    let mut t = Tree::new(g, opt)?;
    t.place(g, opt, custom)?;
    let mut out = LayoutResult {
        options: *opt,
        jumps: vec![],
        nodes: t.bounds[..t.n]
            .iter()
            .enumerate()
            .map(|(id, &bounds)| NodeLayout { id, bounds })
            .collect(),
        groups: t.bounds[t.n..t.root]
            .iter()
            .enumerate()
            .map(|(id, &bounds)| GroupLayout { id, bounds })
            .collect(),
        edges: g
            .edges
            .iter()
            .enumerate()
            .map(|(id, &(source, target))| EdgeLayout {
                id,
                source: g.item_index(source),
                target: g.item_index(target),
                points: vec![],
                label: None,
            })
            .collect(),
        width: t.bounds[t.root].width,
        height: t.bounds[t.root].height,
    };
    for s in &t.scopes {
        for (&leader, edge) in s.links.iter().zip(&s.drawing.edges) {
            // Direct channels reach the original leaves without boundary bends.
            if let Some(route) = s.direct.get(&leader) {
                let e = &mut out.edges[leader];
                e.points = route.points(t.bounds[e.source], t.bounds[e.target], opt.direction);
                continue;
            }
            for id in std::iter::once(leader)
                .chain(s.branches.get(&leader).into_iter().flatten().copied())
            {
                let result = &mut out.edges[id];
                let path = &mut result.points;
                path.extend(edge.points.iter().rev().copied());
                let ports = g.ports.get(&id).copied().unwrap_or_default();
                t.extend(
                    result.source,
                    s.items[edge.source],
                    path,
                    id,
                    leader,
                    ports[0],
                )?;
                path.reverse();
                t.extend(
                    result.target,
                    s.items[edge.target],
                    path,
                    id,
                    leader,
                    ports[1],
                )?;
                simplify(path);
            }
        }
    }
    if opt.routing == Routing::Orthogonal {
        t.straighten(g, opt, &mut out.edges);
        t.route_channels(g, opt, &mut out.edges);
    }
    Ok(out)
}
