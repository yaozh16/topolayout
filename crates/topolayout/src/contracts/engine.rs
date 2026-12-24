//! Custom placement and opt-in reuse across successive layout calls.
use crate::*;

/// Position one scope of measured rectangles. Each edge uses local indices.
/// Fill in the top-left positions in input order. The SDK applies constraints
/// and routes the edges after this call.
pub trait LayoutAlgorithm {
    fn place(
        &self,
        sizes: &[Size],
        edges: &[(NodeId, NodeId)],
        options: &LayoutOptions,
        positions: &mut [Point],
    ) -> Result<(), LayoutError>;
}

impl Graph {
    /// Replace built-in placement for this call, including nested scopes.
    pub fn layout_using(
        &self,
        options: &LayoutOptions,
        algorithm: &dyn LayoutAlgorithm,
    ) -> Result<LayoutResult, LayoutError> {
        self.compute(options, Some(algorithm))
    }
    pub fn resize(&mut self, name: &str, width: f64, height: f64) -> Result<(), LayoutError> {
        let id = self
            .node_id(name)
            .ok_or_else(|| LayoutError::UnknownNode(name.into()))?;
        if ![width, height].iter().all(|x| x.is_finite() && *x > 0.) {
            return Err(LayoutError::InvalidSize);
        }
        self.sizes[id] = Size { width, height };
        Ok(())
    }
}

/// Retains at most one generation of independent layered components.
/// Grouped, constrained and grid drawings are recomputed in full.
#[derive(Default)]
pub struct LayoutSession {
    pub(crate) cache: crate::layout::incremental::Cache,
}
impl LayoutSession {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn clear(&mut self) {
        *self = Self::new()
    }
    pub fn reused_components(&self) -> usize {
        self.cache.hits
    }
    pub fn layout(
        &mut self,
        g: &Graph,
        options: &LayoutOptions,
    ) -> Result<LayoutResult, LayoutError> {
        g.validate_options(options)?;
        if !g.rules.is_empty()
            || !g.ports.is_empty()
            || !g.groups.parents.is_empty()
            || options.algorithm != Algorithm::Layered
        {
            self.clear();
            return g.layout_with(options);
        }
        self.cache
            .run(g, options)?
            .with_jumps(options)
            .with_labels(g, false)
    }
}
