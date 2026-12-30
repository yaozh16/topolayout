//! Project logical sets onto measured geometry without duplicating entities.
use crate::*;
mod bundles;
mod projection;
#[cfg(feature = "json")]
pub(crate) use projection::fold_roots;
mod regions;

pub(crate) fn draw(
    source: &Graph,
    spec: &ViewSpec,
    options: &LayoutOptions,
) -> Result<ViewLayout, LayoutError> {
    let (mut graph, mut origins) = projection::build(source, spec)?;
    let mut sets = spec.sets.clone();
    for (_, ids) in &mut sets {
        for id in ids.iter_mut() {
            *id = *origins
                .node_map
                .get(*id)
                .ok_or(LayoutError::UnknownNodeId(*id))?;
        }
        ids.sort_unstable();
        ids.dedup();
    }
    let mut degree = vec![0; graph.sizes.len()];
    graph.affinity = vec![usize::MAX; degree.len()];
    for (key, (_, nodes)) in sets.iter().enumerate() {
        for &id in nodes {
            *degree.get_mut(id).ok_or(LayoutError::UnknownNodeId(id))? += 1;
            // Shared members lead into the next set, keeping its exclusive
            // members beside the overlap in insertion order.
            graph.affinity[id] = key;
        }
    }
    let mut regions = vec![];
    for (id, (name, nodes)) in sets.iter().enumerate() {
        // Avoid stacking several translucent regions on the same rectangle.
        let anchor = if nodes.iter().any(|&i| degree[i] >= 3) {
            let mut label = format!("@set/{name}");
            while graph.names.contains_key(&label) || graph.groups.names.contains_key(&label) {
                label.insert(0, '@')
            }
            let marker = graph.add_default_node(label)?;
            graph.affinity.push(id);
            graph.place_shared(marker, nodes)?;
            for &node in nodes {
                graph.add_edge_by_id(marker, node)?;
            }
            Some(marker)
        } else {
            None
        };
        regions.push(RegionLayout {
            id,
            name: name.clone(),
            members: nodes.clone(),
            areas: vec![],
            anchor,
            z: 20,
        });
    }
    origins.nodes.resize_with(graph.sizes.len(), Vec::new);
    origins
        .internal_edges
        .resize_with(graph.sizes.len(), Vec::new);
    origins
        .collapsed_groups
        .resize_with(graph.sizes.len(), Vec::new);
    origins.edges.resize_with(graph.edges.len(), Vec::new);
    // Resolve set contacts before measuring labels, crossings or shared paths.
    let geometry = if spec.contacts.is_empty() {
        let drawing = graph.layout_with(options)?;
        regions::paint(&mut regions, &drawing, options);
        drawing
    } else {
        regions::connect(&mut graph, &mut regions, spec, &origins, options)?
    };
    let bundles = if options.bundling == Bundling::Auto && options.routing == Routing::Orthogonal {
        bundles::trunks(&geometry, &graph)
    } else {
        vec![]
    };
    let mut node_names = vec![String::new(); graph.sizes.len()];
    let mut group_names = vec![String::new(); graph.groups.parents.len()];
    for (name, id) in graph.names {
        node_names[id] = name;
    }
    for (name, id) in graph.groups.names {
        group_names[id] = name;
    }
    Ok(ViewLayout {
        geometry,
        node_names,
        group_names,
        regions,
        origins,
        bundles,
    })
}
