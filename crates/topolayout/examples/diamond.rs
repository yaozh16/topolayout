//! Print a small split and join without depending on a renderer.
use topolayout::{Graph, LayoutError};
fn main() -> Result<(), LayoutError> {
    let mut graph = Graph::new();
    for name in ["gateway", "auth", "cache", "db"] {
        graph.add_default_node(name)?;
    }
    for service in ["auth", "cache"] {
        graph.add_edge("gateway", service)?;
        graph.add_edge(service, "db")?;
    }
    println!("{:#?}", graph.layout()?);
    Ok(())
}
