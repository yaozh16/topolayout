//! Named containers and a single-parent hierarchy.
use crate::{Graph, LayoutError, Rect, Size, TextConfig, TextLayout};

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
    pub titles: Vec<Size>,
    pub members: std::collections::HashMap<usize, GroupId>,
}

impl Graph {
    /// Add a container. Groups and nodes share a name space.
    pub fn add_group(&mut self, name: impl Into<String>) -> Result<GroupId, LayoutError> {
        let name = name.into();
        let title = TextLayout::measure(&name, &TextConfig::group())?;
        self.insert_group(name, title.size)
    }
    /// Reserve the measured title independently of the group's identifier.
    pub fn add_group_with_title(
        &mut self,
        name: impl Into<String>,
        title: &TextLayout,
    ) -> Result<GroupId, LayoutError> {
        self.insert_group(name.into(), title.size)
    }
    pub(crate) fn insert_group(
        &mut self,
        name: String,
        title: Size,
    ) -> Result<GroupId, LayoutError> {
        if self.node_id(&name).is_some() || self.group_id(&name).is_some() {
            return Err(LayoutError::DuplicateNode(name));
        }
        let id = self.groups.parents.len();
        self.groups.names.insert(name, id);
        self.groups.parents.push(None);
        self.groups.titles.push(title);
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
