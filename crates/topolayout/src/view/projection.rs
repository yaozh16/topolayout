//! Derive a visible graph and two-way identity tables without mutating the source.
use crate::*;
use std::collections::HashMap;

fn names(map: &HashMap<String, usize>) -> Vec<&str> {
    let mut result = vec![""; map.len()];
    for (name, &id) in map {
        result[id] = name;
    }
    result
}

// A folded ancestor hides any folds below it. Resolve parent chains once,
// including groups declared before their parents.
pub(crate) fn fold_roots(g: &Graph, spec: &ViewSpec) -> Result<Vec<Option<GroupId>>, LayoutError> {
    let n = g.groups.parents.len();
    if let Some(&id) = spec.collapsed.keys().find(|&&id| id >= n) {
        return Err(LayoutError::UnknownGroup(id.to_string()));
    }
    let mut roots = vec![None; n];
    let mut seen = vec![false; n];
    for i in 0..n {
        let mut path = Vec::new();
        let mut cur = Some(i);
        while let Some(k) = cur {
            if seen[k] {
                break;
            }
            path.push(k);
            cur = g.groups.parents[k];
        }
        let mut root = cur.and_then(|k| roots[k]);
        for k in path.into_iter().rev() {
            if root.is_none() && spec.collapsed.contains_key(&k) {
                root = Some(k);
            }
            roots[k] = root;
            seen[k] = true;
        }
    }
    Ok(roots)
}

fn groups(
    src: &Graph,
    spec: &ViewSpec,
    g: &mut Graph,
    map: &mut OriginMap,
) -> Result<(), LayoutError> {
    let roots = fold_roots(src, spec)?;
    let labels = names(&src.groups.names);
    let mut proxies = vec![0; roots.len()];
    for (id, &root) in roots.iter().enumerate() {
        if root == Some(id) {
            let size = spec.collapsed[&id];
            proxies[id] = g.add_node(labels[id], size.width, size.height)?;
        }
    }
    for (id, &root) in roots.iter().enumerate() {
        map.group_map.push(match root {
            Some(k) => GroupTarget::Collapsed(proxies[k]),
            None => GroupTarget::Visible(g.insert_group(labels[id].into(), src.groups.titles[id])?),
        });
    }
    for (id, parent) in src.groups.parents.iter().enumerate() {
        if let Some(p) = *parent
            && roots[p].is_none()
        {
            g.set_parent(labels[id], labels[p])?;
        }
    }
    map.groups = vec![0; g.groups.parents.len()];
    map.collapsed_groups = vec![vec![]; g.sizes.len()];
    for (i, &target) in map.group_map.iter().enumerate() {
        match target {
            GroupTarget::Collapsed(k) => map.collapsed_groups[k].push(i),
            GroupTarget::Visible(k) => map.groups[k] = i,
        }
    }
    Ok(())
}

fn nodes(
    src: &Graph,
    spec: &ViewSpec,
    g: &mut Graph,
    map: &mut OriginMap,
) -> Result<(), LayoutError> {
    let mut aggregate = vec![None; src.sizes.len()];
    let mut proxies = vec![None; spec.aggregates.len()];
    for (key, (name, ids, size)) in spec.aggregates.iter().enumerate() {
        if src.names.contains_key(name) || src.groups.names.contains_key(name) {
            return Err(LayoutError::DuplicateNode(name.clone()));
        }
        if ![size.width, size.height]
            .iter()
            .all(|x| x.is_finite() && *x > 0.)
        {
            return Err(LayoutError::InvalidSize);
        }
        for &i in ids {
            *aggregate.get_mut(i).ok_or(LayoutError::UnknownNodeId(i))? = Some(key);
            if src.groups.members.get(&i) != src.groups.members.get(&ids[0]) {
                return Err(LayoutError::InvalidAggregate);
            }
        }
    }
    for (i, name) in names(&src.names).into_iter().enumerate() {
        let parent = src.groups.members.get(&i).map(|&id| map.group_map[id]);
        let visible = if let Some(GroupTarget::Collapsed(v)) = parent {
            v
        } else {
            let node = if let Some(key) = aggregate[i] {
                if let Some(v) = proxies[key] {
                    v
                } else {
                    let (label, _, s) = &spec.aggregates[key];
                    let v = g.add_node(label, s.width, s.height)?;
                    proxies[key] = Some(v);
                    v
                }
            } else {
                g.add_node(name, src.sizes[i].width, src.sizes[i].height)?
            };
            if let Some(GroupTarget::Visible(id)) = parent {
                g.groups.members.insert(node, id);
            }
            node
        };
        map.node_map.push(visible);
    }
    map.nodes = vec![vec![]; g.sizes.len()];
    map.internal_edges = vec![vec![]; g.sizes.len()];
    map.collapsed_groups.resize_with(g.sizes.len(), Vec::new);
    for (i, &v) in map.node_map.iter().enumerate() {
        map.nodes[v].push(i)
    }
    Ok(())
}

fn edges(
    src: &Graph,
    spec: &ViewSpec,
    g: &mut Graph,
    map: &mut OriginMap,
) -> Result<(), LayoutError> {
    if let Some(&id) = spec.classes.keys().find(|&&id| id >= src.edges.len()) {
        return Err(LayoutError::UnknownEdge(id));
    }
    let mut merged = HashMap::new();
    let endpoint = |id: usize| {
        if let Some(&node) = map.node_map.get(id) {
            return node;
        }
        match map.group_map[!id] {
            GroupTarget::Visible(group) => !group,
            GroupTarget::Collapsed(node) => node,
        }
    };
    for (i, &(s, t)) in src.edges.iter().enumerate() {
        let (a, b) = (endpoint(s), endpoint(t));
        let folded = |v: usize| {
            v < map.nodes.len() && (map.nodes[v].len() > 1 || !map.collapsed_groups[v].is_empty())
        };
        if a == b && folded(a) {
            map.edge_map.push(EdgeTarget::Internal(a));
            map.internal_edges[a].push(i);
            continue;
        }
        let ports = src.ports.get(&i).copied().unwrap_or_default();
        let label = src.labels.get(&i);
        let key = (
            a,
            b,
            spec.contacts.get(&i),
            spec.classes.get(&i),
            label.map(|l| (&l.text, l.size.width.to_bits(), l.size.height.to_bits())),
            ports.map(|p| p.map(|c| (c.side as usize, c.offset.to_bits()))),
        );
        // Parallel records with unchanged endpoints stay independent.
        let id = if folded(a) || folded(b) {
            *merged.entry(key).or_insert(g.edges.len())
        } else {
            g.edges.len()
        };
        if id == g.edges.len() {
            g.push_edge(a, b);
            if let Some(label) = label {
                g.set_edge_label(id, label.clone())?;
            }
            g.set_ports(id, ports[0], ports[1])?;
            map.edges.push(vec![]);
        }
        map.edge_map.push(EdgeTarget::Visible(id));
        map.edges[id].push(i);
    }
    Ok(())
}

fn constraints(src: &Graph, g: &mut Graph, map: &OriginMap) {
    // A hidden item's local coordinates have no meaning outside its group.
    // Preserve constraints on a collapsed group's own rectangle.
    for rule in &src.rules {
        let mut items = vec![];
        let mut slots = vec![];
        for (i, &id) in rule.items.iter().enumerate() {
            let item = if id < src.sizes.len() {
                let v = map.node_map[id];
                if map.nodes[v].len() > 1 || !map.collapsed_groups[v].is_empty() {
                    continue;
                }
                v
            } else {
                let idx = !id;
                match map.group_map[idx] {
                    GroupTarget::Visible(v) => !v,
                    GroupTarget::Collapsed(v) => {
                        // A collapsed group is now a fixed-size node.
                        if matches!(rule.kind, Constraint::EqualSize) {
                            continue;
                        }
                        if src.groups.parents[idx]
                            .is_some_and(|p| matches!(map.group_map[p], GroupTarget::Collapsed(_)))
                        {
                            continue;
                        }
                        v
                    }
                }
            };
            if let Constraint::Arrange(_, leaves) = &rule.kind {
                slots.push(leaves[i]);
            }
            items.push(item);
        }
        if !items.is_empty() {
            g.rules.push(Rule {
                items,
                kind: match &rule.kind {
                    Constraint::Arrange(tree, _) => Constraint::Arrange(tree.clone(), slots),
                    kind => kind.clone(),
                },
            })
        }
    }
}

pub(super) fn build(src: &Graph, spec: &ViewSpec) -> Result<(Graph, OriginMap), LayoutError> {
    let mut g = Graph::new();
    let mut map = OriginMap::default();
    groups(src, spec, &mut g, &mut map)?;
    nodes(src, spec, &mut g, &mut map)?;
    edges(src, spec, &mut g, &mut map)?;
    constraints(src, &mut g, &map);
    Ok((g, map))
}
