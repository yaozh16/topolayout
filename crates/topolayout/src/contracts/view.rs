//! Logical sets and the geometry of a single, stateless projection.
use super::*;

pub type MembershipId = usize;

/// Index values in a view refer to its own geometry arrays.
#[derive(Debug, Clone, PartialEq)]
pub struct RegionLayout {
    pub id: MembershipId,
    pub name: String,
    pub members: Vec<NodeId>,
    pub areas: Vec<Rect>,
    /// Crowded sets use a visible marker with edges instead of overlapping fills.
    pub anchor: Option<NodeId>,
    pub z: i32,
}

#[derive(Debug, Clone, Default)]
pub struct ViewSpec {
    pub(crate) collapsed: std::collections::BTreeMap<GroupId, Size>,
    pub(crate) aggregates: Vec<(String, Vec<NodeId>, Size)>,
    pub(crate) classes: std::collections::BTreeMap<EdgeId, String>,
    pub(crate) sets: Vec<(String, Vec<NodeId>)>,
    pub(crate) contacts: std::collections::BTreeMap<EdgeId, [Option<MembershipId>; 2]>,
}

impl ViewSpec {
    pub fn new() -> Self {
        Self::default()
    }
    /// Connect nodes, groups or sets in this view. The underlying graph routes
    /// through a member until the view can measure the set's outer boundary.
    pub fn add_edge(
        &mut self,
        graph: &mut Graph,
        source: &str,
        target: &str,
    ) -> Result<EdgeId, LayoutError> {
        let resolve = |name: &str| {
            if let Ok(item) = graph.item_id(name) {
                return Ok((item, None));
            }
            let set = self.sets.iter().position(|(key, _)| key == name);
            match set.and_then(|i| self.sets[i].1.last()) {
                Some(&node) if node < graph.sizes.len() => Ok((node, set)),
                _ => Err(LayoutError::UnknownNode(name.into())),
            }
        };
        let (a, from) = resolve(source)?;
        let (b, to) = resolve(target)?;
        let id = graph.push_edge(a, b);
        if from.is_some() || to.is_some() {
            self.contacts.insert(id, [from, to]);
        }
        Ok(id)
    }
    /// A node may belong to any number of sets without changing its parent.
    pub fn add_membership(
        &mut self,
        name: impl Into<String>,
        nodes: &[NodeId],
    ) -> Result<MembershipId, LayoutError> {
        let name = name.into();
        if self.sets.iter().any(|(key, _)| *key == name) {
            return Err(LayoutError::DuplicateNode(name));
        }
        let id = self.sets.len();
        let mut members = nodes.to_vec();
        members.sort_unstable();
        members.dedup();
        self.sets.push((name, members));
        Ok(id)
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ViewLayout {
    pub geometry: LayoutResult,
    pub node_names: Vec<String>,
    pub group_names: Vec<String>,
    pub regions: Vec<RegionLayout>,
    pub origins: OriginMap,
    pub bundles: Vec<BundleLayout>,
}

impl Graph {
    /// Compute a new drawing without editing the input graph.
    pub fn layout_view(
        &self,
        view: &ViewSpec,
        options: &LayoutOptions,
    ) -> Result<ViewLayout, LayoutError> {
        crate::view::draw(self, view, options)
    }

    /// Place a shared node in the deepest physical group common to its users.
    /// With no common group the node is placed at the root.
    pub fn place_shared(&mut self, node: NodeId, users: &[NodeId]) -> Result<(), LayoutError> {
        if node >= self.sizes.len() {
            return Err(LayoutError::UnknownNodeId(node));
        }
        let mut common = vec![];
        for (index, &id) in users.iter().enumerate() {
            if id >= self.sizes.len() {
                return Err(LayoutError::UnknownNodeId(id));
            }
            let mut path = vec![];
            let mut group = self.groups.members.get(&id).copied();
            while let Some(k) = group {
                path.push(k);
                group = self.groups.parents[k];
            }
            path.reverse();
            if index == 0 {
                common = path
            } else {
                common.truncate(
                    common
                        .iter()
                        .zip(path)
                        .take_while(|(a, b)| **a == *b)
                        .count(),
                )
            }
        }
        if let Some(&g) = common.last() {
            self.groups.members.insert(node, g);
        } else {
            self.groups.members.remove(&node);
        }
        Ok(())
    }
}

/// Where an original edge appears in the projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeTarget {
    Visible(EdgeId),
    Internal(NodeId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupTarget {
    Visible(GroupId),
    Collapsed(NodeId),
}

/// Forward arrays use original insertion indices. Reverse arrays use
/// drawing indices and are empty for synthesized membership markers.
#[derive(Default, Debug, Clone, PartialEq)]
pub struct OriginMap {
    pub node_map: Vec<NodeId>,
    pub edge_map: Vec<EdgeTarget>,
    pub group_map: Vec<GroupTarget>,
    pub nodes: Vec<Vec<NodeId>>,
    pub edges: Vec<Vec<EdgeId>>,
    pub groups: Vec<GroupId>,
    pub collapsed_groups: Vec<Vec<GroupId>>,
    pub internal_edges: Vec<Vec<EdgeId>>,
}

/// One maximal straight stretch shared by the same visible edge IDs.
#[derive(Debug, Clone, PartialEq)]
pub struct BundleLayout {
    pub start: Point,
    pub end: Point,
    pub edges: Vec<EdgeId>,
}

impl ViewSpec {
    /// Default dimensions for a node representing a group or an aggregate.
    pub const DEFAULT_PROXY_SIZE: Size = Graph::DEFAULT_NODE_SIZE;

    /// Replace sibling nodes with a measured proxy in this view only.
    pub fn aggregate(
        &mut self,
        name: impl Into<String>,
        nodes: &[NodeId],
        size: Size,
    ) -> Result<(), LayoutError> {
        let name = name.into();
        if nodes.is_empty() {
            return Err(LayoutError::InvalidAggregate);
        }
        let mut ids = nodes.to_vec();
        ids.sort_unstable();
        ids.dedup();
        if self.aggregates.iter().any(|(other, items, _)| {
            other == &name || items.iter().any(|i| ids.binary_search(i).is_ok())
        }) {
            return Err(LayoutError::InvalidAggregate);
        }
        self.aggregates.push((name, ids, size));
        Ok(())
    }

    /// Use a compact default proxy, or override it with collapse_with_size.
    pub fn collapse_group(&mut self, id: GroupId) -> Result<(), LayoutError> {
        self.collapse_with_size(id, Self::DEFAULT_PROXY_SIZE)
    }
    pub fn collapse_with_size(&mut self, id: GroupId, size: Size) -> Result<(), LayoutError> {
        if ![size.width, size.height]
            .iter()
            .all(|x| x.is_finite() && *x > 0.)
        {
            return Err(LayoutError::InvalidSize);
        }
        self.collapsed.insert(id, size);
        Ok(())
    }
    pub fn expand_group(&mut self, id: GroupId) {
        self.collapsed.remove(&id);
    }
    pub fn expand_aggregate(&mut self, name: &str) {
        self.aggregates.retain(|(id, _, _)| id != name);
    }
    /// Only edges of the same class may be merged by a projection.
    pub fn set_edge_class(&mut self, edge: EdgeId, class: impl Into<String>) {
        self.classes.insert(edge, class.into());
    }
}
