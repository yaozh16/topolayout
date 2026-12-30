//! Check that automatic layout preserves font size through CLI image exports.
use super::styles::export;
use serde_json::{Value, json};

fn font_size(svg: &str, text: &str) -> f64 {
    let line = svg
        .lines()
        .find(|l| l.ends_with(&format!(">{text}</text>")))
        .unwrap();
    line.split("font-size=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

#[test]
fn automatic_nodes_keep_the_requested_font_and_explicit_boxes_still_fit() {
    let mut request = json!({"nodes":[
        {"id":"short","text":"OK"},
        {"id":"long","text":"A much longer node title"},
        {"id":"large","text":"Large font","text_layout":{"font_size":24}},
        {"id":"wrapped","text":"自动换行节点","width":64}
    ]});
    let svg = String::from_utf8(export(&request, "svg")).unwrap();
    for text in ["OK", "A much longer node title", "自动", "换行", "节点"] {
        assert_eq!(font_size(&svg, text), 15.);
    }
    assert_eq!(font_size(&svg, "Large font"), 24.);
    let png = export(&request, "png");
    assert_eq!(png, topolayout::render::svg_to_png(svg.as_bytes()).unwrap());
    request["nodes"][1]["width"] = json!(96);
    request["nodes"][1]["height"] = json!(40);
    let fixed = String::from_utf8(export(&request, "svg")).unwrap();
    assert!(font_size(&fixed, "A much longer node title") < 15.);
}

#[test]
fn aggregate_and_collapsed_titles_are_measured_before_rendering() {
    let mut request = json!({
        "node_defaults":{"width":60,"height":24},
        "groups":[{"id":"g","text":"Collapsed service title"}],
        "nodes":[{"id":"a"},{"id":"b"},{"id":"c","parent":"g"}],
        "edges":[{"source":"a","target":"c"}],
        "view":{
            "aggregates":[{"id":"pool","text":"Aggregate service title","members":["a","b"]}],
            "collapsed_groups":["g"]
        }
    });
    let geometry: Value = serde_json::from_slice(&export(&request, "json")).unwrap();
    for node in geometry["nodes"].as_array().unwrap() {
        assert!(node["width"].as_f64().unwrap() > 96.);
        assert_eq!(node["height"], 36.);
    }
    let svg = String::from_utf8(export(&request, "svg")).unwrap();
    assert_eq!(font_size(&svg, "Aggregate service title"), 15.);
    assert_eq!(font_size(&svg, "Collapsed service title"), 15.);
    request["view"]["aggregates"][0]["width"] = json!(64);
    request["view"]["aggregates"][0]["height"] = json!("auto");
    request["view"]["aggregates"][0]["text"] = json!("汇总节点标题");
    request["view"]["aggregates"][0]["text_layout"] = json!({"font_size":20});
    let svg = String::from_utf8(export(&request, "svg")).unwrap();
    for text in ["汇总", "节点", "标题"] {
        assert_eq!(font_size(&svg, text), 20.);
    }
    request["view"]["aggregates"][0]["show_members"] = json!(true);
    let detailed = String::from_utf8(export(&request, "svg")).unwrap();
    for text in ["汇总", "节点", "标题"] {
        assert_eq!(font_size(&detailed, text), 20.);
    }
    assert!(detailed.contains(">a</text>") && detailed.contains(">b</text>"));
    let geometry: Value = serde_json::from_slice(&export(&request, "json")).unwrap();
    let pool = geometry["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["id"] == "pool")
        .unwrap();
    assert_eq!(pool["height"], 182.);
}
