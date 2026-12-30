//! Compare styled output across the CLI, geometry adapter and Rust SVG renderer.
use serde_json::{Value, json};
use std::{
    io::Write,
    process::{Command, Stdio},
};
use topolayout::render::{Diagram, Icon, IconPosition};

pub(super) fn export(request: &Value, format: &str) -> Vec<u8> {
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
fn group_titles_share_their_measured_space_with_the_renderer() {
    let mut request = json!({
        "groups": [{"id":"hidden"}, {"id":"outer","text":"Rust SDK\nworkspace crates"}],
        "nodes": [{"id":"worker","parent":"outer"},{"id":"end","parent":"outer"}],
        "edges": [{"source":"worker","target":"end","label":{"text":"calls"}}],
        "view": {"collapsed_groups":["hidden"]}
    });
    let svg = String::from_utf8(export(&request, "svg")).unwrap();
    for (text, size) in [
        ("Rust SDK", 18),
        ("workspace crates", 18),
        ("worker", 15),
        ("calls", 14),
    ] {
        let line = svg
            .lines()
            .find(|s| s.ends_with(&format!(">{text}</text>")))
            .unwrap();
        assert!(line.contains(&format!(r#"font-size="{size}""#)));
    }

    // The remaining group has a different visible index after the collapse.
    request["group_defaults"] = json!({"text_layout":{"font_size":24,"padding_x":13}});
    request["groups"][1]["text_layout"] = json!({"padding_y":6,"line_height":30});
    let result: Value = serde_json::from_slice(&export(&request, "json")).unwrap();
    let group = &result["groups"][0];
    let top = group["y"].as_f64().unwrap();
    let worker = result["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["id"] == "worker")
        .unwrap();
    assert!(worker["y"].as_f64().unwrap() >= top + 2. * 30. + 2. * 6.);
    let svg = String::from_utf8(export(&request, "svg")).unwrap();
    let title = svg
        .lines()
        .find(|s| s.ends_with(">Rust SDK</text>"))
        .unwrap();
    assert!(title.contains(r#"x="13""#));
    assert!(title.contains(r#"font-size="24""#));
}

#[test]
fn dashed_paths_start_at_the_two_shared_crate_frames() {
    let request = json!({
        "groups": [{"id":"registry"}, {"id":"artifacts"}],
        "nodes": [
            {"id":"render","parent":"registry"},
            {"id":"cli","parent":"registry"},
            {"id":"core","parent":"registry"},
            {"id":"adapter","parent":"registry"},
            {"id":"ffi","parent":"registry"},
            {"id":"bin","parent":"artifacts"},
            {"id":"so","parent":"artifacts"}
        ],
        "view": {"memberships": [
            {"id":"CLI","members":["core","adapter","cli","render"]},
            {"id":"FFI","members":["core","adapter","ffi"]}
        ]},
        "edges": [{"source":"CLI","target":"bin"}, {"source":"FFI","target":"so"}],
        "style": [{"edges":[0,1],"dashed":true}]
    });
    let layout: Value = serde_json::from_slice(&export(&request, "json")).unwrap();
    let svg = String::from_utf8(export(&request, "svg")).unwrap();
    let arrows: Vec<_> = svg
        .lines()
        .filter(|s| s.contains("marker-end=") && s.contains("stroke-dasharray="))
        .collect();
    assert_eq!(arrows.len(), 2);
    for (set, artifact) in [("CLI", "bin"), ("FFI", "so")] {
        let regions = layout["view"]["regions"].as_array().unwrap();
        let region = regions.iter().find(|r| r["id"] == set).unwrap();
        let areas = region["areas"].as_array().unwrap();
        assert_eq!(areas.len(), 1);
        let frame = &areas[0];
        let edges = layout["edges"].as_array().unwrap();
        let edge = edges.iter().find(|e| e["source"] == set).unwrap();
        assert_eq!(edge["target"], artifact);
        let start = &edge["points"][0];
        assert_eq!(
            start[1],
            frame["y"].as_f64().unwrap() + frame["height"].as_f64().unwrap()
        );
        assert!(
            arrows
                .iter()
                .any(|s| s.contains(&format!("<title>{set} → ")))
        );
    }
}

#[test]
fn only_image_exports_apply_style_rules() {
    let mut request: Value = serde_json::from_str(include_str!("data/26-styled.json")).unwrap();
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
fn rust_and_json_render_the_same_svg() -> Result<(), topolayout::render::LayoutError> {
    let mut graph = Diagram::new();
    graph.background("#edf5ff");
    graph
        .add_labeled_node("cpu", 132., 72., "CPU 0")?
        .icon(Icon::Cpu)
        .icon_position(IconPosition::Top);
    graph.node("GPU 0")?.icon(Icon::Gpu).fill("#fff");
    graph.add_edge("cpu", "GPU 0")?.stroke("#187");
    let gpu = graph.layout()?.nodes[1].bounds;
    let request = json!({
        "nodes": [
            {"id": "cpu", "text": "CPU 0", "width": 132, "height": 72},
            {"id": "gpu", "text": "GPU 0", "width": gpu.width, "height": gpu.height}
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
    let request: Value = serde_json::from_str(include_str!("data/25-worker-pools.json")).unwrap();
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
    let mut request: Value =
        serde_json::from_str(include_str!("data/25-worker-pools.json")).unwrap();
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
    let mut request: Value =
        serde_json::from_str(include_str!("data/27-member-detail.json")).unwrap();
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

    request["node_defaults"]["text_layout"] = json!({});
    assert_eq!(detailed.as_bytes(), export(&request, "svg"));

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
    let geometry: Value = serde_json::from_slice(&export(&request, "json")).unwrap();
    request["view"]["collapsed_groups"][1] = json!({"id":"outer","show_members":true});
    let svg = String::from_utf8(export(&request, "svg")).unwrap();
    assert_eq!(svg.matches(">one</text>").count(), 1);
    assert!(!svg.contains(">child</text>"));
    let detailed: Value = serde_json::from_slice(&export(&request, "json")).unwrap();
    assert_eq!(geometry["nodes"][1], detailed["nodes"][1]);
    assert_eq!(
        detailed["nodes"][0]["height"].as_f64().unwrap(),
        geometry["nodes"][0]["height"].as_f64().unwrap() + 40.
    );
}

#[test]
fn measured_lines_are_shared_by_rust_json_svg_and_png() {
    use topolayout::render::{Dimension, TextConfig};
    let request = json!({
        "nodes":[
            {"id":"x","text":"输入数据","width":56,"height":"auto"},
            {"id":"y","text":"结果","width":"auto","height":"auto"}
        ],
        "edges":[{"source":"x","target":"y","label":{
            "text":"实际结果","width":40,"height":"auto","text_layout":{"padding_y":6}
        }}],
        "style":[{"nodes":["x"],"icon":"cpu"}]
    });
    let mut diagram = Diagram::new();
    diagram
        .add_text_node(
            "x",
            "输入数据",
            &TextConfig {
                width: Dimension::Fixed(56.),
                ..TextConfig::node()
            },
        )
        .unwrap()
        .icon(Icon::Cpu);
    diagram
        .add_text_node("y", "结果", &TextConfig::node())
        .unwrap();
    diagram
        .add_text_edge(
            "x",
            "y",
            "实际结果",
            &TextConfig {
                width: Dimension::Fixed(40.),
                padding_y: 6.,
                ..TextConfig::edge_label()
            },
        )
        .unwrap();

    let json = export(&request, "json");
    let bytes = request.to_string();
    assert_eq!(
        json.strip_suffix(b"\n").unwrap(),
        topolayout::json::compute(bytes.as_bytes()).unwrap()
    );
    let drawing: Value = serde_json::from_slice(&json).unwrap();
    let svg = String::from_utf8(export(&request, "svg")).unwrap();
    assert_eq!(svg, diagram.svg().unwrap());
    for (item, count) in [
        (&drawing["nodes"][0], 4),
        (&drawing["edges"][0]["label"], 2),
    ] {
        let lines = item["lines"].as_array().unwrap();
        assert_eq!(lines.len(), count);
        for line in lines {
            assert!(svg.contains(&format!(">{}</text>", line.as_str().unwrap())));
        }
    }
    assert_eq!(
        export(&request, "png"),
        topolayout::render::svg_to_png(svg.as_bytes()).unwrap()
    );
}

#[test]
fn collapsed_member_uses_its_own_width_without_resizing_the_proxy() {
    let mut doc = json!({
        "nodes":[{"id":"x","parent":"g","text":"内部成员","width":56,"height":"auto"}],
        "groups":[{"id":"g","text":"Group"}],
        "view":{"collapsed_groups":[{"id":"g","width":120,"height":100}]}
    });
    let geometry = export(&doc, "json");
    assert!(
        !String::from_utf8(export(&doc, "svg"))
            .unwrap()
            .contains("内部")
    );
    doc["view"]["collapsed_groups"][0]["show_members"] = json!(true);
    assert_eq!(export(&doc, "json"), geometry);
    let detailed = String::from_utf8(export(&doc, "svg")).unwrap();
    for s in ["Group", "内部成员"] {
        assert_eq!(detailed.matches(&format!(">{s}</text>")).count(), 1);
    }
}

#[test]
fn empty_text_settings_preserve_fixed_nodes_and_caption_baselines() {
    let mut request = json!({
        "nodes": [{"id":"a","text":"iiiiiiiiii","width":96,"height":40}, {"id":"b"}],
        "edges": [{"source":"a","target":"b","label":{"text":"calls"}}]
    });
    let svg = export(&request, "svg");
    request["nodes"][0]["text_layout"] = json!({});
    request["edges"][0]["label"]["text_layout"] = json!({});
    assert_eq!(svg, export(&request, "svg"));
    let text = String::from_utf8(svg).unwrap();
    assert!(
        text.lines()
            .any(|s| s.ends_with(">iiiiiiiiii</text>") && s.contains(r#"font-size="15""#))
    );

    request["edges"][0]["label"]["text_layout"] = json!({"baseline_em":0});
    let geometry: Value = serde_json::from_slice(&export(&request, "json")).unwrap();
    let b = &geometry["edges"][0]["label"];
    let center = b["y"].as_f64().unwrap() + b["height"].as_f64().unwrap() / 2.;
    let svg = String::from_utf8(export(&request, "svg")).unwrap();
    assert!(
        svg.lines()
            .any(|s| s.ends_with(">calls</text>") && s.contains(&format!(r#"y="{center}""#)))
    );
}

#[test]
fn drawing_overrides_share_route_geometry_and_preserve_other_defaults() {
    let mut request = json!({
        "nodes": [{"id":"a"}, {"id":"b"}],
        "edges": [{"source":"a","target":"b"}],
        "options": {"arrow_size":12},
    });
    let geometry = export(&request, "json");
    request["style"] = json!([
        {"render":{"margin":5,"min_width":0,"node_radius":3,"edge_color":"#abc"}},
        {"render":{"edge_width":2.5,"edge_dash":[7,3]},"edges":[0],"dashed":true}
    ]);
    let svg = String::from_utf8(export(&request, "svg")).unwrap();
    assert_eq!(geometry, export(&request, "json"));
    assert!(svg.contains(r#"translate(5 5)"#));
    assert!(svg.contains(r#"rx="3""#));
    assert!(svg.contains(r#"markerWidth="12" markerHeight="12" refX="12" refY="6""#));
    assert!(svg.contains(r##"stroke="#abc" stroke-width="2.5""##));
    assert!(svg.contains(r#"stroke-dasharray="7 3""#));
}
