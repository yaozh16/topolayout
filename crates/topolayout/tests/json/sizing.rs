//! Check automatic dimensions on original, aggregate and collapsed nodes.
use super::layout;
use serde_json::json;

#[test]
fn omitted_dimensions_fit_text_and_numeric_defaults_keep_fixed_boxes() {
    let mut doc = json!({"nodes":[
        {"id":"short","text":"A"},
        {"id":"long","text":"A longer service display name"},
        {"id":"multiline","text":"First\nSecond"}
    ]});
    let result = layout(&doc);
    assert!(result["nodes"][0]["width"].as_f64().unwrap() < 96.);
    assert!(result["nodes"][1]["width"].as_f64().unwrap() > 96.);
    assert_eq!(result["nodes"][0]["height"], 36.);
    assert_eq!(result["nodes"][1]["height"], 36.);
    assert_eq!(result["nodes"][2]["height"], 56.);
    doc["node_defaults"] = json!({"width":"auto","height":"auto"});
    assert_eq!(layout(&doc), result);
    doc["node_defaults"] = json!({"width":96,"height":40});
    for node in layout(&doc)["nodes"].as_array().unwrap() {
        assert_eq!(node["width"], 96.);
        assert_eq!(node["height"], 40.);
    }
}

#[test]
fn proxy_titles_wrap_and_retain_their_visible_ids_and_original_edges() {
    let doc = json!({
        "node_defaults":{"width":30,"height":20},
        "groups":[{"id":"storage","text":"持久化存储服务"}],
        "nodes":[{"id":"a"},{"id":"b"},{"id":"db","parent":"storage"}],
        "edges":[{"source":"a","target":"db"},{"source":"b","target":"db"}],
        "view":{
            "aggregates":[{"id":"pool","text":"汇总节点标题", "members":["a","b"],
                "width":64,"height":"auto","text_layout":{"font_size":20}}],
            "collapsed_groups":[{"id":"storage","width":60,"height":"auto",
                "text_layout":{"font_size":18}}]
        }
    });
    let result = layout(&doc);
    for (id, text, width, lines, height) in [
        (
            "pool",
            "汇总节点标题",
            64.,
            json!(["汇总", "节点", "标题"]),
            91.,
        ),
        (
            "storage",
            "持久化存储服务",
            60.,
            json!(["持久", "化存", "储服", "务"]),
            108.,
        ),
    ] {
        let node = result["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["id"] == id)
            .unwrap();
        assert_eq!(node["text"], text);
        assert_eq!(node["width"], width);
        assert_eq!(node["height"], height);
        assert_eq!(node["lines"], lines);
    }
    assert_eq!(result["edges"].as_array().unwrap().len(), 1);
    assert_eq!(result["edges"][0]["source"], "pool");
    assert_eq!(result["edges"][0]["target"], "storage");
    assert_eq!(result["view"]["origins"]["edges"][0], json!([0, 1]));
}
