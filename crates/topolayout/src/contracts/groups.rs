//! Named containers and a single-parent hierarchy.
use crate::{Graph, LayoutError, Rect};

pub type GroupId = usize;

#[derive(Debug, Clone, PartialEq)]
pub struct GroupLayout {
    pub id: GroupId,
    pub bounds: Rect,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Hierarchy {
    pub names: std::collections::HashMap<String, GroupId>,
    pub parents: Vec<Option<GroupId>>,
    pub members: std::collections::HashMap<usize, GroupId>,
}

impl Graph {
    /// Add a container. Groups and nodes share a name space.
    pub fn add_group(&mut self, name: impl Into<String>) -> Result<GroupId, LayoutError> {
        let name = name.into();
        if self.node_id(&name).is_some() || self.group_id(&name).is_some() {
            return Err(LayoutError::DuplicateNode(name));
        }
        let id = self.groups.parents.len();
        self.groups.names.insert(name, id);
        self.groups.parents.push(None);
        Ok(id)
    }
    pub fn group_id(&self, name: &str) -> Option<GroupId> {
        self.groups.names.get(name).copied()
    }
    /// Move an existing node or group into a group. Cycles are rejected.
    pub fn set_parent(&mut self, child: &str, parent: &str) -> Result<(), LayoutError> {
        let p = self
            .group_id(parent)
            .ok_or_else(|| LayoutError::UnknownGroup(parent.into()))?;
        if let Some(id) = self.node_id(child) {
            self.groups.members.insert(id, p);
        } else if let Some(id) = self.group_id(child) {
            let mut curr = Some(p);
            while let Some(g) = curr {
                if g == id {
                    return Err(LayoutError::GroupCycle);
                }
                curr = self.groups.parents[g]
            }
            self.groups.parents[id] = Some(p);
        } else {
            return Err(LayoutError::UnknownNode(child.into()));
        }
        Ok(())
    }
}
