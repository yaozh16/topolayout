//! Compare styled output across the CLI, geometry adapter and Rust SVG renderer.
use serde_json::{Value, json};
use std::{
    io::Write,
    process::{Command, Stdio},
};
use topolayout_render::{Diagram, Icon, IconPosition};

fn export(request: &Value, format: &str) -> Vec<u8> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_topolayout"))
        .args(["layout", "--format", format])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(request.to_string().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    output.stdout
}

#[test]
fn only_image_exports_apply_style_rules() {
    let mut request: Value =
        serde_json::from_str(include_str!("../../../examples/input-json/26-styled.json")).unwrap();
    let geometry = export(&request, "json");
    let svg = String::from_utf8(export(&request, "svg")).unwrap();
    assert!(svg.contains(r##"fill="#f4f8fc""##));
    assert_eq!(svg.matches(r#"data-icon="gpu""#).count(), 2);
    assert!(svg.contains(r##"stroke="#7351b5" stroke-width="2" marker-end="url(#arrow-7351b5)""##));
    let styled = export(&request, "png");
    assert!(styled.starts_with(b"\x89PNG\r\n\x1a\n"));
    request.as_object_mut().unwrap().remove("style");
    assert_eq!(geometry, export(&request, "json"));
    assert_ne!(styled, export(&request, "png"));
    // Even a different renderer's presentation data leaves geometry unchanged.
    request["style"] = json!({"custom": true});
    assert_eq!(geometry, export(&request, "json"));
}

#[test]
fn rust_and_json_render_the_same_svg() -> Result<(), topolayout::LayoutError> {
    let mut graph = Diagram::new();
    graph.background("#edf5ff");
    graph
        .add_labeled_node("cpu", 132., 72., "CPU 0")?
        .icon(Icon::Cpu)
        .icon_position(IconPosition::Top);
    graph.node("GPU 0")?.icon(Icon::Gpu).fill("#fff");
    graph.add_edge("cpu", "GPU 0")?.stroke("#187");
    let width = graph.layout()?.nodes[1].bounds.width;
    let request = json!({
        "nodes": [
            {"id": "cpu", "text": "CPU 0", "width": 132, "height": 72},
            {"id": "gpu", "text": "GPU 0", "width": width, "height": 44}
        ],
        "edges": [{"source": "cpu", "target": "gpu"}],
        "style": [
            {"background": "#edf5ff"},
            {"nodes": ["cpu"], "icon": "cpu"},
            {"nodes": ["cpu"], "icon_position": "top"},
            {"nodes": ["gpu"], "icon": "gpu", "fill": "#abc"},
            {"nodes": ["gpu"], "fill": "#fff"},
            {"edges": [0], "stroke": "#187"}
        ]
    });
    assert_eq!(
        graph.svg()?,
        String::from_utf8(export(&request, "svg")).unwrap()
    );
    Ok(())
}

#[test]
fn worker_comparison_keeps_both_groups_in_one_drawing() {
    let request: Value = serde_json::from_str(include_str!(
        "../../../examples/input-json/25-worker-pools.json"
    ))
    .unwrap();
    let layout: Value = serde_json::from_slice(&export(&request, "json")).unwrap();
    let groups = layout["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0]["y"], groups[1]["y"]);
    assert_eq!(groups[0]["height"], groups[1]["height"]);
    assert!(
        groups[0]["x"].as_f64().unwrap() + groups[0]["width"].as_f64().unwrap()
            < groups[1]["x"].as_f64().unwrap()
    );

    let svg = String::from_utf8(export(&request, "svg")).unwrap();
    assert_eq!(svg.matches("<svg ").count(), 1);
    assert_eq!(svg.matches("marker-end=").count(), 24 + 6);
    for i in 1..=12 {
        assert_eq!(svg.matches(&format!(">W{i:02}</text>")).count(), 2);
    }
    for pool in ["Pool A", "Pool B", "Pool C"] {
        assert_eq!(svg.matches(&format!(">{pool}</text>")).count(), 1);
    }
}

#[test]
fn aggregated_edges_use_original_indices_and_nodes_use_visible_names() {
    let mut request: Value = serde_json::from_str(include_str!(
        "../../../examples/input-json/25-worker-pools.json"
    ))
    .unwrap();
    request["view"]["aggregates"][0]["show_members"] = json!(false);
    let edge = request["edges"]
        .as_array()
        .unwrap()
        .iter()
        .position(|edge| edge["source"] == "Queue" && edge["target"] == "W04")
        .unwrap();
    request["style"] = json!([
        {"nodes": ["Pool A"], "icon": "group"},
        {"nodes": ["W04"], "icon": "user"},
        {"edges": [edge], "stroke": "#123456"}
    ]);
    let svg = String::from_utf8(export(&request, "svg")).unwrap();
    assert!(svg.contains(r#"data-icon="group""#));
    assert!(!svg.contains(r#"data-icon="user""#));
    assert!(svg.contains(r#"url(#arrow-123456)"><title>Queue → Pool A</title>"#));
}

#[test]
fn member_detail_is_per_proxy_and_only_changes_image_content() {
    let mut request: Value = serde_json::from_str(include_str!(
        "../../../examples/input-json/27-member-detail.json"
    ))
    .unwrap();
    let geometry = export(&request, "json");
    let detailed = String::from_utf8(export(&request, "svg")).unwrap();
    let png = export(&request, "png");
    for label in ["Pool A", "W01", "W04", "Pool B", "Storage", "East", "West"] {
        assert_eq!(detailed.matches(&format!(">{label}</text>")).count(), 1);
    }
    assert!(!detailed.contains("W05") && !detailed.contains("W06"));
    assert_eq!(detailed.matches(r#"data-icon="database""#).count(), 2);
    assert_eq!(detailed.matches("marker-end=").count(), 4);
    assert!(!detailed.contains("East → West"));

    request["view"]["aggregates"][0]["show_members"] = json!(false);
    request["view"]["collapsed_groups"][0]
        .as_object_mut()
        .unwrap()
        .remove("show_members");
    let compact = String::from_utf8(export(&request, "svg")).unwrap();
    assert!(!compact.contains("W01") && !compact.contains("East"));
    assert_eq!(geometry, export(&request, "json"));
    assert_ne!(png, export(&request, "png"));

    // Member labels can repeat. Style selectors still use unique input IDs.
    request["view"]["collapsed_groups"][0]["show_members"] = json!(true);
    for n in [7, 8] {
        request["nodes"][n]["text"] = json!("A & B");
    }
    let repeated = String::from_utf8(export(&request, "svg")).unwrap();
    assert_eq!(repeated.matches(">A &amp; B</text>").count(), 2);
    assert_eq!(repeated.matches(r#"data-icon="database""#).count(), 2);
    assert!(!repeated.contains("W01"));
}

#[test]
fn hidden_group_detail_does_not_enable_a_parent_or_sibling() {
    let mut request = json!({
        "nodes":[
            {"id":"one","parent":"child","width":80,"height":40},
            {"id":"two","parent":"other","width":80,"height":40}
        ],
        "groups":[{"id":"child","parent":"outer"},{"id":"outer"},{"id":"other"}],
        "view":{"collapsed_groups":[
            {"id":"child","show_members":true}, "outer", {"id":"other","show_members":true}
        ]}
    });
    let svg = String::from_utf8(export(&request, "svg")).unwrap();
    assert!(svg.contains(">outer</text>") && !svg.contains(">one</text>"));
    assert!(svg.contains(">two</text>"));
    let geometry = export(&request, "json");
    request["view"]["collapsed_groups"][1] = json!({"id":"outer","show_members":true});
    let svg = String::from_utf8(export(&request, "svg")).unwrap();
    assert_eq!(svg.matches(">one</text>").count(), 1);
    assert!(!svg.contains(">child</text>"));
    assert_eq!(geometry, export(&request, "json"));
}
