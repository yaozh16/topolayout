//! Exercise Mermaid input through the CLI and inspect the resulting geometry and images.
use super::documents::compare_outputs;
use serde_json::Value;
use std::{
    fs,
    io::Write,
    process::{Command, Output, Stdio},
};

fn run(source: &str, args: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_topolayout"))
        .arg("layout")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn output(source: &str, format: &str) -> Vec<u8> {
    let out = run(source, &["-f", format]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}

fn item<'a>(layout: &'a Value, collection: &str, id: &str) -> &'a Value {
    layout[collection]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["id"] == id)
        .unwrap()
}

fn contains(parent: &Value, child: &Value) {
    for (position, size) in [("x", "width"), ("y", "height")] {
        let start = parent[position].as_f64().unwrap();
        let end = start + parent[size].as_f64().unwrap();
        let low = child[position].as_f64().unwrap();
        assert!(start < low && low + child[size].as_f64().unwrap() < end);
    }
}

#[test]
fn c4_files_and_pipes_share_cards_boundaries_and_bidirectional_relationships() {
    let layout: Value = serde_json::from_slice(&compare_outputs("containers.mmd", "json")).unwrap();
    assert_eq!(layout["nodes"].as_array().unwrap().len(), 4);
    assert_eq!(layout["edges"].as_array().unwrap().len(), 3);
    contains(
        item(&layout, "groups", "shop"),
        item(&layout, "groups", "backend"),
    );
    contains(
        item(&layout, "groups", "backend"),
        item(&layout, "nodes", "api"),
    );
    assert_eq!(
        layout["edges"][1]["label"]["text"],
        serde_json::json!(["Read, write", "SQL"])
    );

    let svg = String::from_utf8(compare_outputs("containers.mmd", "svg")).unwrap();
    for text in [
        "Order service",
        "Accepts orders",
        "Reports status",
        "Container · Rust",
        "Database · SQL",
    ] {
        assert!(svg.contains(text), "{text}");
    }
    assert_eq!(svg.matches("marker-start=").count(), 1);
    assert_eq!(svg.matches("marker-end=").count(), 3);
    let png =
        resvg::tiny_skia::Pixmap::decode_png(&compare_outputs("containers.mmd", "png")).unwrap();
    assert!(svg.contains(&format!("viewBox=\"0 0 {} {}\"", png.width(), png.height())));
}

#[test]
fn flowchart_files_and_pipes_keep_shapes_labels_and_nested_subgraphs() {
    let layout: Value = serde_json::from_slice(&compare_outputs("flowchart.mmd", "json")).unwrap();
    assert_eq!(layout["nodes"].as_array().unwrap().len(), 7);
    assert_eq!(layout["edges"].as_array().unwrap().len(), 7);
    contains(
        item(&layout, "groups", "backend"),
        item(&layout, "groups", "cache"),
    );
    contains(
        item(&layout, "groups", "cache"),
        item(&layout, "nodes", "cached"),
    );
    assert_eq!(
        layout["edges"][2]["label"]["text"],
        serde_json::json!(["No"])
    );

    let svg = String::from_utf8(compare_outputs("flowchart.mmd", "svg")).unwrap();
    for text in [
        "<ellipse ",
        "<polygon ",
        "Backend &amp; storage",
        ">fetch</text>",
        "stroke-dasharray=",
        "stroke-width=\"3.6\"",
    ] {
        assert!(svg.contains(text), "{text}");
    }
    assert_eq!(svg.matches("marker-start=").count(), 1);
    assert_eq!(svg.matches("marker-end=").count(), 6);
    let png =
        resvg::tiny_skia::Pixmap::decode_png(&compare_outputs("flowchart.mmd", "png")).unwrap();
    assert!(png.pixels().iter().any(|p| *p != png.pixels()[0]));
}

#[test]
fn graph_directions_keep_chains_fanout_and_repeated_labels() {
    for direction in ["TB", "TD", "BT", "LR", "RL"] {
        let source = format!(
            "\u{feff}%% comment\r\ngraph {direction}; A & B --> C --> D; C[Updated]; A[\"你好 & <client>; %% text\"]\r\n"
        );
        let layout: Value = serde_json::from_slice(&output(&source, "json")).unwrap();
        assert_eq!(layout["nodes"].as_array().unwrap().len(), 4);
        assert_eq!(layout["edges"].as_array().unwrap().len(), 3);
        let a = item(&layout, "nodes", "A");
        let c = item(&layout, "nodes", "C");
        assert_eq!(c["text"], "Updated");
        let axis = if matches!(direction, "LR" | "RL") {
            "x"
        } else {
            "y"
        };
        assert_eq!(
            a[axis].as_f64() < c[axis].as_f64(),
            !matches!(direction, "BT" | "RL")
        );
        let svg = String::from_utf8(output(&source, "svg")).unwrap();
        assert!(svg.contains("你好 &amp; &lt;client&gt;; %% text"));
    }
}

#[test]
fn forward_subgraph_references_connect_to_the_frame() {
    let source =
        "flowchart TB\nstart --> group\nsubgraph group [Backend]\nA --> B\nend\ngroup --> done\n";
    let layout: Value = serde_json::from_slice(&output(source, "json")).unwrap();
    assert_eq!(layout["nodes"].as_array().unwrap().len(), 4);
    let group = item(&layout, "groups", "group");
    let contact = layout["edges"][0]["points"]
        .as_array()
        .unwrap()
        .last()
        .unwrap();
    let [x, y] = [contact[0].as_f64().unwrap(), contact[1].as_f64().unwrap()];
    let [left, top, width, height] =
        ["x", "y", "width", "height"].map(|k| group[k].as_f64().unwrap());
    assert!(x == left || x == left + width || y == top || y == top + height);
    contains(group, item(&layout, "nodes", "A"));
}

#[test]
fn c4_context_components_dynamic_and_deployment_use_the_same_export_path() {
    for kind in ["C4Context", "C4Component", "C4Dynamic", "C4Deployment"] {
        let source = format!(
            "{kind}\nDeployment_Node(host, \"Host\", \"Linux\") {{\nPerson_Ext(user, \"用户\")\nComponentQueue(queue, \"Jobs\", \"AMQP\")\nComponentDb_Ext(db, \"Storage\", \"SQL\")\n}}\nRel_Back(queue, user, \"Sends\")\nRelIndex(9, queue, db, \"Stores\")\n"
        );
        let layout: Value = serde_json::from_slice(&output(&source, "json")).unwrap();
        assert_eq!(layout["edges"][0]["source"], "user");
        assert_eq!(layout["edges"][0]["target"], "queue");
        let caption = if kind == "C4Dynamic" {
            "2. Stores"
        } else {
            "Stores"
        };
        assert_eq!(layout["edges"][1]["label"]["text"][0], caption);
        let svg = String::from_utf8(output(&source, "svg")).unwrap();
        assert!(
            svg.contains("External Person")
                && svg.contains("Queue · AMQP")
                && svg.contains("External Database · SQL")
        );
    }
}

#[test]
fn invalid_mermaid_preserves_existing_output_and_reports_source_lines() {
    let path = std::env::temp_dir().join(format!("topolayout-{}-mermaid.svg", std::process::id()));
    fs::write(&path, "previous").unwrap();
    for (source, line) in [
        ("%% comment\nflowchart TB\nA -->\n", 3),
        ("flowchart LR\nsubgraph g\nA\n", 3),
        (
            "C4Context\nPerson(a, \"A\")\nRel(a, missing, \"Uses\")\n",
            3,
        ),
        ("flowchart LR\nclassDef red fill:#f00\n", 2),
        ("flowchart LR\nA---oB\n", 2),
        ("flowchart LR\nA----B\n", 2),
    ] {
        let out = run(source, &["-o", path.to_str().unwrap()]);
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).contains(&format!("Mermaid line {line}")));
        assert_eq!(fs::read_to_string(&path).unwrap(), "previous");
    }
    fs::remove_file(path).unwrap();
}
