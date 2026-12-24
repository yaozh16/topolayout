//! Shared measured graphs and seeded workloads.
use merman_layout_shoal as s;

pub struct Input {
    pub sizes: Vec<(f64, f64)>,
    pub pairs: Vec<(usize, usize)>,
}
impl Input {
    pub fn generated(n: usize, kind: &str) -> Self {
        if matches!(kind, "socket_fanout" | "socket_fanin" | "socket_mixed") {
            let mut pairs = vec![];
            for i in 2..n + 2 {
                for (a, b) in [(0, i), (1, i), (i, 1)] {
                    pairs.push(if kind == "socket_fanin" {
                        (b, a)
                    } else {
                        (a, b)
                    });
                }
                if kind == "socket_mixed" && i % 7 == 0 {
                    pairs.extend([(0, i), (i, 0)]);
                }
            }
            return Self {
                sizes: vec![(96., 40.); n + 2],
                pairs,
            };
        }
        let mut seed = 42u64;
        let mut rand = |limit: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 32) as usize % limit
        };
        let mut pairs = vec![];
        for i in 1..n {
            let a = if kind == "tree" { (i - 1) / 2 } else { rand(i) };
            pairs.push((a, i));
            if kind == "fan" && i > 2 {
                pairs.push((rand(i), i))
            }
            if kind == "cycle" && i % 5 == 0 {
                pairs.push((i, a))
            }
        }
        Self {
            sizes: vec![(96., 40.); n],
            pairs,
        }
    }
    pub fn topo(&self) -> topolayout::Graph {
        let mut g = topolayout::Graph::new();
        for (i, &(w, h)) in self.sizes.iter().enumerate() {
            g.add_node(i.to_string(), w, h).unwrap();
        }
        for &(a, b) in &self.pairs {
            g.add_edge_by_id(a, b).unwrap();
        }
        g
    }
    pub fn shoal(&self) -> s::Graph {
        let mut g = s::Graph::default();
        g.direction = s::Direction::Down;
        for (i, &(width, height)) in self.sizes.iter().enumerate() {
            g.nodes
                .push(s::NodeSpec::new(s::Size { width, height }, i as u32))
        }
        for &(a, b) in &self.pairs {
            g.edges.push(s::EdgeSpec::new(
                s::NodeId(a as u32).into(),
                s::NodeId(b as u32).into(),
            ))
        }
        g
    }
}
