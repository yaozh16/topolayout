//! Compare geometry and image output from files and pipes.
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};
fn command() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_topolayout"));
    c.arg("layout");
    c
}

fn assert_transparent_label(svg: &str, label: &serde_json::Value) {
    let [x, y, w, h] = ["x", "y", "width", "height"].map(|k| label[k].as_f64().unwrap());
    assert!(!svg.contains(&format!(
        r#"<rect x="{x}" y="{y}" width="{w}" height="{h}""#
    )));
}

#[test]
fn file_and_pipe_agree() {
    let json = String::from_utf8(compare_outputs("graph.json", "json")).unwrap();
    assert!(json.contains("\"shared\"") && json.contains("\"points\""));
    let geometry: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(geometry["nodes"][0]["text"], "<client>");
    assert_eq!(geometry["groups"][1]["text"], "A & B");
    assert_eq!(geometry["edges"][0]["source"], "a");
    let label = &geometry["edges"][0]["label"];
    assert_eq!(label["text"][2], "第三行 & <data>");
    assert!(geometry["edges"][1].get("label").is_none());

    let svg = String::from_utf8(compare_outputs("graph.json", "svg")).unwrap();
    for line in [
        "hello",
        "line2",
        "第三行 &amp; &lt;data&gt;",
        "A &amp; B",
        "&lt;client&gt;",
        "outer",
    ] {
        assert!(svg.contains(&format!(">{line}</text>")));
    }
    assert!(svg.contains("<title>&lt;client&gt; → shared</title>"));
    assert_transparent_label(&svg, label);
    assert!(
        svg.starts_with("<svg ") && svg.contains(">shared</text>") && svg.contains("marker-end")
    );
    assert!(
        svg.lines()
            .any(|line| line.contains("marker-end=") && line.contains(" A8 8 "))
    );

    let png = resvg::tiny_skia::Pixmap::decode_png(&compare_outputs("graph.json", "png")).unwrap();
    assert!(png.pixels().iter().any(|pixel| pixel != &png.pixels()[0]));
}

pub(super) fn compare_outputs(input: &str, format: &str) -> Vec<u8> {
    let fixture = format!("{}/tests/cli/data/{input}", env!("CARGO_MANIFEST_DIR"));
    let file = std::env::temp_dir().join(format!(
        "topolayout-{}-{input}.{format}",
        std::process::id()
    ));
    assert!(
        command()
            .args([fixture.as_str(), "--output"])
            .arg(&file)
            .status()
            .unwrap()
            .success()
    );
    // Pipes use the default for JSON and an explicit format for images.
    let mut pipe = command();
    if format != "json" {
        pipe.args(["--format", format]);
    }
    let mut child = pipe
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&fs::read(fixture).unwrap())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout, fs::read(&file).unwrap());
    // Failed requests must leave an existing output file intact.
    let bad = command()
        .arg("-o")
        .arg(&file)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!bad.status.success() && bad.stdout.is_empty());
    assert_eq!(out.stdout, fs::read(&file).unwrap());
    fs::remove_file(file).unwrap();
    out.stdout
}

#[test]
fn c4_files_and_pipes_preserve_aliases_and_render_annotations() {
    let json: serde_json::Value =
        serde_json::from_slice(&compare_outputs("diagram.puml", "json")).unwrap();
    let nodes = json["nodes"].as_array().unwrap();
    let groups = json["groups"].as_array().unwrap();
    let edges = json["edges"].as_array().unwrap();
    assert_eq!(json["version"], 1);
    assert_eq!((nodes.len(), groups.len(), edges.len()), (5, 2, 4));
    assert_eq!(edges[1]["source"], "b");
    assert_eq!(
        edges[0]["label"]["text"],
        serde_json::json!(["Read, write", "HTTP"])
    );
    assert!(edges[0]["label"]["anchor"].is_array());
    assert_eq!(edges[1]["target"], "c");
    assert_eq!(edges[2]["target"], "d");
    let axis = |node: &serde_json::Value, key: &str| node[key].as_f64().unwrap();
    assert!(axis(&nodes[1], "x") < axis(&nodes[2], "x"));
    assert!(axis(&nodes[2], "y") < axis(&nodes[3], "y"));
    for (parent, child) in [(&groups[0], &groups[1]), (&groups[1], &nodes[1])] {
        for (pos, size) in [("x", "width"), ("y", "height")] {
            assert!(axis(parent, pos) < axis(child, pos));
            assert!(axis(parent, pos) + axis(parent, size) > axis(child, pos) + axis(child, size));
        }
    }

    let svg = String::from_utf8(compare_outputs("diagram.puml", "svg")).unwrap();
    for edge in edges {
        assert_transparent_label(&svg, &edge["label"]);
    }
    for text in [
        "Example &amp; &lt;Diagram&gt;",
        "First line",
        "Second line",
        "f(x, y)",
        "Read, write",
        "HTTP",
        "Passes \"value\"",
        "Outer system",
        "Inner container",
        "Diagram legend",
        "External note",
    ] {
        assert!(svg.contains(text), "{text}");
    }
    assert_eq!(svg.matches("marker-end=").count(), 4);
    let png =
        resvg::tiny_skia::Pixmap::decode_png(&compare_outputs("diagram.puml", "png")).unwrap();
    assert!(svg.contains(&format!("viewBox=\"0 0 {} {}\"", png.width(), png.height())));
}

#[test]
fn unsupported_plantuml_reports_its_line_and_preserves_the_output() {
    let file = std::env::temp_dir().join(format!("topolayout-{}-invalid.svg", std::process::id()));
    fs::write(&file, "previous").unwrap();
    let mut child = command()
        .arg("--output")
        .arg(&file)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"@startuml\n!include other.puml\n@enduml\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(!out.status.success());
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("PUML line 2")
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), "previous");
    fs::remove_file(file).unwrap();
}

#[test]
fn horizontal_alignment_survives_compaction_with_return_and_parallel_edges() {
    let json: serde_json::Value =
        serde_json::from_slice(&compare_outputs("rows.puml", "json")).unwrap();
    let nodes = json["nodes"].as_array().unwrap();
    assert_eq!(json["edges"].as_array().unwrap().len(), 6);
    let jumps = json["jumps"].as_array().unwrap();
    assert!(jumps.iter().any(|jump| jump["style"] == "arc"));
    let svg = String::from_utf8(compare_outputs("rows.puml", "svg")).unwrap();
    let arcs: usize = svg
        .lines()
        .filter(|line| line.contains("marker-end="))
        .map(|line| line.matches(" A").count())
        .sum();
    let bridges = jumps.iter().filter(|j| j["style"] == "arc").count();
    assert!(arcs > bridges);
    let halo = svg
        .lines()
        .find(|line| line.contains("stroke=\"white\""))
        .unwrap();
    assert_eq!(halo.matches(" A").count(), bridges);
    assert_eq!(nodes[3]["y"], nodes[2]["y"]);
    assert!(
        nodes[3]["x"].as_f64().unwrap() + nodes[3]["width"].as_f64().unwrap()
            <= nodes[2]["x"].as_f64().unwrap()
    );
}
