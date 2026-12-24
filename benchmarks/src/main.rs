//! Single-case worker. The controller supplies identical process limits for each engine.
mod input;
#[cfg(feature = "memory")]
mod memory;
use input::Input;
use merman_layout_shoal as s;
use std::{hint::black_box, time::Instant};
use topolayout::{LayoutOptions, LayoutSession};

fn samples<T>(mut f: impl FnMut() -> T) {
    for _ in 0..3 {
        black_box(f());
    }
    for _ in 0..21 {
        let start = Instant::now();
        let v = black_box(f());
        let ns = start.elapsed().as_nanos();
        drop(v);
        print!("{ns} ");
    }
    println!()
}

fn bench<G, T, E: std::fmt::Debug>(
    build: impl Fn() -> G,
    run: impl Fn(&G) -> Result<T, E>,
    convert: impl Fn(&T) -> Vec<(f64, f64)>,
) {
    let g = build();
    let r = run(&g).unwrap();
    #[cfg(feature = "memory")]
    {
        let (n, total, peak) = memory::measure(|| run(&g).unwrap());
        println!("{n} {total} {peak}");
        let _ = convert(&r);
    }
    #[cfg(not(feature = "memory"))]
    {
        samples(build);
        samples(|| run(&g).unwrap());
        samples(|| convert(&r));
    }
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args[1] == "crossings" {
        // Override the jump mode before measuring the prepared example.
        let mut input: serde_json::Value =
            serde_json::from_slice(include_bytes!("../../examples/input-json/15-crossings.json")).unwrap();
        input["options"]["line_jump"] = args[2].clone().into();
        let request =
            topolayout_json::PreparedRequest::parse(&serde_json::to_vec(&input).unwrap()).unwrap();
        samples(|| request.layout().unwrap());
        return;
    }
    if args[1] == "session" {
        // Flip a single leaf in a forest of twenty independent trees.
        let mut g = topolayout::Graph::new();
        for i in 0..500 {
            g.add_node(i.to_string(), 96., 40.).unwrap();
            if i % 25 != 0 {
                g.add_edge(&(i - i % 25 + (i % 25 - 1) / 2).to_string(), &i.to_string())
                    .unwrap();
            }
        }
        let mut session = LayoutSession::new();
        let mut width = 96.;
        samples(|| {
            width = 200. - width;
            g.resize("24", width, 40.).unwrap();
            if args[2] == "cached" {
                session.layout(&g, &LayoutOptions::default()).unwrap()
            } else {
                g.layout().unwrap()
            }
        });
        return;
    }
    let d = Input::generated(args[3].parse().unwrap(), &args[2]);
    println!("{}", d.pairs.len());
    let bus = args.get(4).is_some_and(|s| s == "auto");
    let options = LayoutOptions::default().bundling(if bus {
        topolayout::Bundling::Auto
    } else {
        topolayout::Bundling::Off
    });
    match args[1].as_str() {
        "topolayout" => bench(
            || d.topo(),
            |g| g.layout_with(&options),
            |r| {
                r.nodes
                    .iter()
                    .map(|v| (v.bounds.x, v.bounds.y))
                    .chain(
                        r.edges
                            .iter()
                            .flat_map(|e| e.points.iter().map(|p| (p.x, p.y))),
                    )
                    .collect()
            },
        ),
        "shoal" => {
            let mut opt = s::Options::default();
            opt.spacing.node = 60.;
            opt.spacing.rank = 72.;
            opt.spacing.edge = 16.;
            opt.routing = s::RoutingStyle::Orthogonal;
            opt.bus_routing = bus;
            bench(
                || d.shoal(),
                |g| s::layout(g, &opt),
                |r| {
                    r.nodes
                        .iter()
                        .map(|v| (v.x, v.y))
                        .chain(
                            r.edges
                                .iter()
                                .flat_map(|e| e.points.iter().map(|p| (p.x, p.y))),
                        )
                        .collect()
                },
            )
        }
        _ => panic!("unknown engine"),
    }
}
