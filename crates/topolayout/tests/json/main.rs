//! The wire contract links visible geometry back to the original request.
use serde_json::{Value, json};
use topolayout::json::PreparedRequest;
mod sizing;

fn layout(doc: &Value) -> Value {
    let bytes = topolayout::json::compute(&serde_json::to_vec(doc).unwrap()).unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[test]
fn edge_ports_fix_the_contacts_on_both_nodes() {
    let mut doc = json!({
        "nodes": [
            {"id":"a","width":80,"height":40},
            {"id":"b","width":80,"height":40}
        ],
        "edges": [{
            "source":"a", "target":"b",
            "from_port":{"side":"bottom","offset":0.25},
            "to_port":{"side":"top","offset":0.75}
        }]
    });
    let drawing = layout(&doc);
    let points = drawing["edges"][0]["points"].as_array().unwrap();
    let source = &drawing["nodes"][0];
    let target = &drawing["nodes"][1];
    assert_eq!(
        points[0],
        json!([
            source["x"].as_f64().unwrap() + 20.,
            source["y"].as_f64().unwrap() + 40.
        ])
    );
    assert_eq!(
        points.last().unwrap(),
        &json!([target["x"].as_f64().unwrap() + 60., target["y"]])
    );

    let edge = doc["edges"][0].as_object_mut().unwrap();
    for (old, new) in [("from", "from_port"), ("to", "to_port")] {
        let port = edge.remove(new).unwrap();
        edge.insert(old.into(), port);
    }
    assert_eq!(layout(&doc), drawing);
}

#[test]
fn inherited_node_sizes_preserve_bounds_and_routes() {
    let mut doc = json!({
        "nodes": [
            {"id":"a","width":96,"height":40},
            {"id":"b","width":120,"height":40},
            {"id":"c","width":96,"height":60}
        ],
        "edges": [{"source":"a","target":"b"}, {"source":"a","target":"c"}]
    });
    let explicit = layout(&doc);
    doc["node_defaults"] = json!({"width":96,"height":40});
    doc["nodes"] = json!([{"id":"a"}, {"id":"b","width":120}, {"id":"c","height":60}]);
    assert_eq!(layout(&doc), explicit);

    doc["node_defaults"] = json!({"width":120,"height":60});
    doc["nodes"] = json!([
        {"id":"a","width":96,"height":40}, {"id":"b","height":40}, {"id":"c","width":96}
    ]);
    assert_eq!(layout(&doc), explicit);
}

#[test]
fn aggregate_and_collapsed_group_dimensions_default_independently() {
    let mut doc = json!({
        "groups": [{"id":"worker"}],
        "node_defaults": {"width":80,"height":30},
        "nodes": [
            {"id":"a"},
            {"id":"b"},
            {"id":"c","parent":"worker"}
        ],
        "edges": [{"source":"a","target":"c"}]
    });
    for dimensions in [
        json!({}),
        json!({"width":"auto","height":"auto"}),
        json!({"width":100}),
        json!({"height":20}),
        json!({"width":112,"height":48}),
    ] {
        let mut group = dimensions.clone();
        group["id"] = json!("worker");
        let mut pair = dimensions.clone();
        pair["id"] = json!("pair");
        pair["members"] = json!(["a", "b"]);
        doc["view"] = json!({"aggregates":[pair],"collapsed_groups":[group]});
        let drawing = layout(&doc);
        let nodes = drawing["nodes"].as_array().unwrap();
        assert_eq!(nodes.len(), 2);
        for node in nodes {
            use topolayout::{Dimension, TextConfig, TextLayout};
            let config = TextConfig {
                width: dimensions["width"]
                    .as_f64()
                    .map_or(Dimension::Auto, Dimension::Fixed),
                height: dimensions["height"]
                    .as_f64()
                    .map_or(Dimension::Auto, Dimension::Fixed),
                ..TextConfig::node()
            };
            let measured = TextLayout::measure(node["id"].as_str().unwrap(), &config).unwrap();
            assert_eq!(node["width"], measured.size.width);
            assert_eq!(node["height"], measured.size.height);
        }
        assert_eq!(drawing["edges"][0]["source"], "pair");
        assert_eq!(drawing["edges"][0]["target"], "worker");
    }
}

#[test]
fn display_text_follows_visible_ids_through_collapse_and_aggregation() {
    let doc = json!({
        "groups": [
            {"id":"nested","text":"hidden","parent":"right_worker"},
            {"id":"right_worker","text":"worker","parent":"right"},
            {"id":"left","text":"original"},
            {"id":"right","text":"summary"},
            {"id":"left_worker","text":"worker","parent":"left"}
        ],
        "nodes": [
            {"id":"left_input","text":"input","parent":"left","width":80,"height":40},
            {"id":"right_input","text":"input","parent":"right","width":80,"height":40},
            {"id":"a","text":"original a","parent":"right","width":60,"height":40},
            {"id":"b","parent":"nested","width":60,"height":40}
        ],
        "edges":[{"source":"right_input","target":"a"},{"source":"a","target":"b"}],
        "constraints":[
            {"type":"equal_size","items":["left","right"]},
            {"type":"align","axis":"y","items":["left","right"]}
        ],
        "view":{
            "aggregates":[{"id":"pair","members":["a"],"width":90,"height":40}],
            "collapsed_groups":["right_worker"]
        }
    });
    let result = layout(&doc);
    let nodes = result["nodes"].as_array().unwrap();
    let node = |id: &str| nodes.iter().find(|n| n["id"] == id).unwrap();
    assert_eq!(node("left_input")["text"], "input");
    assert_eq!(node("right_input")["text"], "input");
    assert_eq!(node("right_worker")["text"], "worker");
    assert!(node("pair").get("text").is_none());
    assert_eq!(result["edges"][0]["source"], "right_input");
    assert_eq!(result["edges"][1]["source"], "pair");
    assert_eq!(result["edges"][1]["target"], "right_worker");
    let groups = &result["groups"];
    assert_eq!(groups[0]["text"], "original");
    assert_eq!(groups[1]["text"], "summary");
    assert_eq!(groups[2]["text"], "worker");
    for field in ["width", "height", "y"] {
        assert_eq!(groups[0][field], groups[1][field]);
    }
}

#[test]
fn edge_labels_are_measured_and_projected_with_their_edges() {
    let mut doc = json!({
        "nodes": [
            {"id":"cli","width":96,"height":40},
            {"id":"engine","width":96,"height":40},
            {"id":"worker","width":96,"height":40}
        ],
        "edges": [
            {"source":"cli","target":"engine","label":{"text":["hello","line2","line3"]}},
            {"source":"cli","target":"worker","label":{"text":"hello\nline2\nline3"}},
            {"source":"cli","target":"engine","label":{"text":["返回"],"width":120}},
            {"source":"engine","target":"worker","label":{"text":["internal"],"height":36}}
        ]
    });
    let plain = layout(&doc);
    let edges = &plain["edges"];
    let first = &edges[0]["label"];
    assert_eq!(first["text"], doc["edges"][0]["label"]["text"]);
    assert_eq!(first["text"], edges[1]["label"]["text"]);
    assert!(first["width"].as_f64().unwrap() > 0.);
    assert!(first["height"].as_f64().unwrap() > edges[2]["label"]["height"].as_f64().unwrap());
    assert_eq!(edges[2]["label"]["width"], 120.);
    assert_eq!(edges[3]["label"]["height"], 36.);
    doc["view"] = json!({"aggregates":[
        {"id":"pair","members":["engine","worker"],"width":110,"height":44}
    ]});
    let folded = layout(&doc);
    assert_eq!(folded["view"]["origins"]["edges"], json!([[0, 1], [2]]));
    assert_eq!(folded["edges"][0]["label"]["text"], first["text"]);
    assert_eq!(folded["edges"][1]["label"]["text"], json!(["返回"]));
    assert_eq!(folded["edges"][1]["label"]["width"], 120.);
    assert_eq!(folded["view"]["origins"]["edge_map"][3], json!({"node":1}));
}

#[test]
fn aggregate_preserves_classes_and_internal_edges() {
    // The first two edges merge. The third has the same visible endpoints but a different class.
    let mut doc = json!({
        "groups": [{"id": "group"}],
        "nodes": [
            {"id": "input", "width": 96, "height": 40},
            {"id": "a", "width": 96, "height": 40},
            {"id": "b", "width": 96, "height": 40},
            {"id": "c", "width": 96, "height": 40, "parent": "group"},
            {"id": "d", "width": 96, "height": 40, "parent": "group"}
        ],
        "edges": [
            {"source": "input", "target": "a", "class": "x"},
            {"source": "input", "target": "b", "class": "x"},
            {"source": "input", "target": "a", "class": "y"},
            {"source": "a", "target": "c"},
            {"source": "b", "target": "d"},
            {"source": "c", "target": "d"}
        ],
        "view": {
            "aggregates": [{"id": "pair", "members": ["a", "b"], "width": 112, "height": 44}],
            "collapsed_groups": [{"id": "group", "width": 116, "height": 48}]
        }
    });
    let folded = layout(&doc);
    let map = &folded["view"]["origins"];
    assert_eq!(map["edges"], json!([[0, 1], [2], [3, 4]]));
    assert_eq!(map["edge_map"][5], json!({"node":0}));
    assert_eq!(map["internal_edges"][0], json!([5]));
    assert_eq!(map["collapsed_groups"][0], json!([0]));
    assert_eq!(folded["nodes"][0]["id"], "group");
    assert_eq!(folded["edges"][0]["target"], "pair");

    // An empty view exposes the original IDs. Omitting the view omits the mappings.
    doc["view"] = json!({});
    let full = layout(&doc);
    assert_eq!(full["edges"].as_array().unwrap().len(), 6);
    assert_eq!(full["view"]["origins"]["edges"][5], json!([5]));
    doc.as_object_mut().unwrap().remove("view");
    let ordinary = layout(&doc);
    assert!(ordinary.get("view").is_none());
    for key in ["nodes", "groups", "edges"] {
        assert_eq!(ordinary[key], full[key]);
    }
}

#[test]
fn repeated_encoding_preserves_region_names_and_bundles() {
    let source = "input \"A\"";
    let input = json!({
        "nodes": [
            {"id": source, "width": 48, "height": 28},
            {"id": "B", "width": 48, "height": 28},
            {"id": "sink", "width": 60, "height": 28}
        ],
        "edges": [
            {"source": source, "target": "sink"},
            {"source": "B", "target": "sink"}
        ],
        "view": {"memberships": [{"id": "区域", "members": [source, "B"]}]}
    });
    let request = PreparedRequest::parse(&serde_json::to_vec(&input).unwrap()).unwrap();
    let drawing = request.layout().unwrap();
    let bytes = drawing.to_json().unwrap();
    assert_eq!(bytes, drawing.to_json().unwrap());
    let result: Value = serde_json::from_slice(&bytes).unwrap();
    // The original JSON v1 encoder wrote compact objects in sorted key order.
    assert_eq!(bytes, serde_json::to_vec(&result).unwrap());
    assert_eq!(result["jumps"], json!([]));
    assert_eq!(result["edges"][0]["source"], source);
    let view = &result["view"];
    assert_eq!(view["bundles"][0]["edges"], json!([0, 1]));
    let region = &view["regions"][0];
    assert_eq!(region["id"], "区域");
    assert_eq!(region["members"], json!([source, "B"]));
    assert_eq!(region.get("anchor"), Some(&Value::Null));
    let area = region["areas"][0].as_object().unwrap();
    assert_eq!(area.len(), 4);
    assert!(!area.contains_key("id"));
}

#[test]
fn line_jumps_encode_visible_edge_ids_and_segment_coordinates() {
    let mut doc = json!({
        "nodes": [
            {"id": "a", "width": 96, "height": 40},
            {"id": "b", "width": 96, "height": 40},
            {"id": "c", "width": 96, "height": 40},
            {"id": "d", "width": 96, "height": 40}
        ],
        "edges": [
            {"source": "a", "target": "c"}, {"source": "a", "target": "d"},
            {"source": "b", "target": "c"}, {"source": "b", "target": "d"}
        ]
    });
    let default = layout(&doc);
    doc["options"] = json!({"line_jump":"none"});
    let plain = layout(&doc);
    assert!(plain.get("jumps").is_none());

    // Compare the wire fields with the SDK result for a graph and an identity view.
    for (style, with_view) in [("arc", false), ("gap", true)] {
        doc["options"] = json!({"line_jump": style});
        if with_view {
            doc["view"] = json!({});
        }
        let request = PreparedRequest::parse(&serde_json::to_vec(&doc).unwrap()).unwrap();
        let drawing = request.layout().unwrap();
        let bytes = drawing.to_json().unwrap();
        let result: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(bytes, serde_json::to_vec(&result).unwrap());
        if style == "arc" {
            assert_eq!(result, default);
        }
        assert_eq!(result["edges"], plain["edges"]);
        let jumps = result["jumps"].as_array().unwrap();
        let native = &drawing.geometry().jumps;
        assert!(!jumps.is_empty());
        assert_eq!(jumps.len(), native.len());
        for (encoded, jump) in jumps.iter().zip(native) {
            assert_eq!(encoded["style"], style);
            assert_eq!(encoded["edge"], jump.edge);
            assert_eq!(encoded["segment"], jump.segment);
            assert_eq!(encoded["radius"], jump.radius);
            assert_eq!(encoded["center"], json!([jump.center.x, jump.center.y]));
            if with_view {
                assert_eq!(
                    result["view"]["origins"]["edges"][jump.edge],
                    json!([jump.edge])
                );
            }
        }
    }
}

#[test]
fn automatic_text_sizes_inherit_metrics_and_keep_the_source_text() {
    let mut doc = json!({
        "node_defaults":{"width":44,"height":"auto","text_layout":{
            "font_size":10,"padding_x":2,"padding_y":3,"line_height":14
        }},
        "nodes":[
            {"id":"u","text":"中文换行测试\n\nEND"},
            {"id":"v","width":"auto","text":"输入","text_layout":{"padding_x":5}}
        ],
        "edges":[{"source":"u","target":"v","label":{
            "text":["控制信号","OK"],"width":40,"height":"auto"
        }}]
    });
    let result = layout(&doc);
    let nodes = &result["nodes"];
    assert_eq!(nodes[0]["text"], doc["nodes"][0]["text"]);
    assert_eq!(nodes[0]["lines"], json!(["中文换行", "测试", "", "END"]));
    assert_eq!(nodes[0]["height"], 62.);
    assert_eq!(nodes[1]["width"], 30.);
    assert_eq!(nodes[1]["height"], 20.);
    assert!(nodes[1].get("lines").is_none());
    let label = &result["edges"][0]["label"];
    assert_eq!(label["text"], doc["edges"][0]["label"]["text"]);
    assert_eq!(label["lines"], json!(["控制", "信号", "OK"]));
    assert_eq!(label["height"], 59.);
    doc["style"] = json!([{"nodes":["u"], "icon":"cpu", "color":"#123456"}]);
    assert_eq!(layout(&doc), result);

    // A width alone has always kept the hard lines.
    doc["edges"][0]["label"]
        .as_object_mut()
        .unwrap()
        .remove("height");
    let legacy = layout(&doc);
    assert_eq!(legacy["edges"][0]["label"]["height"], 40.);
    assert!(legacy["edges"][0]["label"].get("lines").is_none());
}

#[test]
fn projected_labels_use_the_requested_segment_and_end_gaps() {
    let result = layout(&json!({
        "nodes":[{"id":"a"},{"id":"b"}],
        "edges":[{"source":"a","target":"b","label":{"text":"query","width":120}}],
        "options":{"direction":"LR","edge_label_gap":2,"edge_label_end_gap":18},
        "view":{}
    }));
    let edge = &result["edges"][0];
    let points = edge["points"].as_array().unwrap();
    let length = points.last().unwrap()[0].as_f64().unwrap() - points[0][0].as_f64().unwrap();
    assert_eq!(length, 120. + 2. * 18.);
    let label = &edge["label"];
    let bottom = label["y"].as_f64().unwrap() + label["height"].as_f64().unwrap();
    assert_eq!(label["anchor"][1].as_f64().unwrap() - bottom, 2.);
    assert!(label.get("leader").is_none());
}

#[test]
fn projected_lines_follow_origins_and_skip_hidden_members() {
    let result = layout(&json!({
        "node_defaults":{"width":56, "height":"auto"},
        "nodes":[{"id":"a","text":"内部成员"},{"id":"b"},{"id":"c","text":"可见节点"}],
        "edges":[
            {"source":"a","target":"b","label":{"text":"hidden"}},
            {"source":"b","target":"c","label":{"text":"输出内容","width":40,"height":"auto"}}
        ],
        "view":{"aggregates":[{"id":"pool","members":["a","b"]}]}
    }));
    let nodes = result["nodes"].as_array().unwrap();
    let node = |name| nodes.iter().find(|n| n["id"] == name).unwrap();
    assert!(node("pool").get("lines").is_none());
    assert_eq!(node("c")["lines"], json!(["可见", "节点"]));
    assert_eq!(
        result["edges"][0]["label"]["lines"],
        json!(["输出", "内容"])
    );
}

#[test]
fn existing_geometry_can_be_encoded_without_solving_again() {
    let data = br#"{"nodes":[{"id":"a","parent":"g"},{"id":"b"}],"groups":[{"id":"g"}],
        "edges":[{"source":"a","target":"b"}],"options":{"line_jump":"none"}}"#;
    let input = PreparedRequest::parse(data).unwrap();
    assert!(input.view_spec().is_none());
    let geometry = input.graph().layout_with(input.options()).unwrap();
    let bytes = topolayout::json::encode(&geometry, input.options(), &["a", "b"], &["g"]).unwrap();
    assert_eq!(bytes, topolayout::json::compute(data).unwrap());
}
