//! Built-in line icons, drawn in a 20 by 20 coordinate system.
use std::str::FromStr;

// Keep the Rust variant, JSON spelling and SVG path in one catalog.
macro_rules! icons {
    ($($variant:ident, $name:literal, $path:literal;)+) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[non_exhaustive]
        pub enum Icon { $($variant,)+ }

        impl Icon {
            pub(crate) const VIEW_BOX_SIZE: f64 = 20.;
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

            pub fn name(self) -> &'static str {
                match self { $(Self::$variant => $name,)+ }
            }

            /// Path data for a custom renderer. Use a round stroke with no fill.
            pub fn path(self) -> &'static str {
                match self { $(Self::$variant => $path,)+ }
            }
        }

        impl FromStr for Icon {
            type Err = String;

            fn from_str(name: &str) -> Result<Self, Self::Err> {
                match name {
                    $($name => Ok(Self::$variant),)+
                    _ => Err(format!("unknown icon {name:?}")),
                }
            }
        }
    };
}

icons! {
    Cpu, "cpu", "M3 3h14v14H3zM7 7h6v6H7zM7 0v3m6-3v3m4 4h3m-3 6h3M7 17v3m6-3v3M0 7h3m-3 6h3";
    Gpu, "gpu", "M1 4h18v11H1zM4 15v2h9v-2M10 9.5a3 3 0 1 1-6 0 3 3 0 1 1 6 0M13 8h3m-3 3h3";
    Npu, "npu", "M2 2h16v16H2zM6 14V6l8 8V6M6 1v1m8-1v1M6 18v1m8-1v1";
    Memory, "memory", "M1 5h18v9H1zM5 8v3m5-3v3m5-3v3M4 14v2m4-2v2m4-2v2m4-2v2";
    Pcie, "pcie", "M8 1h4v4H8zM2 15h4v4H2zM14 15h4v4h-4zM10 5v5m-6 5v-5h12v5";
    Nic, "nic", "M2 3h16v11h-4v3H6v-3H2zM6 3v5M10 3v5m4-5v5";
    Disk, "disk", "M1 12l3-8h12l3 8v5H1zM1 12h18m-4 2.5h.1";
    Server, "server", "M2 2h16v6H2zM2 12h16v6H2zM5 5h2m-2 10h2";
    Switch, "switch", "M1 5h18v10H1zM4 9h2m2 0h2m2 0h2m-10 3h2m2 0h2m2 0h2";
    Router, "router", "M10 1v18M1 10h18M7 4l3-3 3 3M7 16l3 3 3-3M4 7l-3 3 3 3M16 7l3 3-3 3";
    Gateway, "gateway", "M19 10a9 9 0 1 1-18 0 9 9 0 1 1 18 0M14 10a4 9 0 1 1-8 0 4 9 0 1 1 8 0M1 10h18";
    Cloud, "cloud", "M5 16a4 4 0 0 1-1-8 6 6 0 0 1 12 1 3.5 3.5 0 0 1 0 7Z";
    Fabric, "fabric", "M1 6h18v9H1zM5 9v2m3-2v2m3-2v2m3-2v2";
    Service, "service", "M10 1l8 4v10l-8 4-8-4V5zM14 10a4 4 0 1 1-8 0 4 4 0 1 1 8 0";
    Api, "api", "M6 5l-5 5 5 5m8-10 5 5-5 5M12 3L8 17";
    Database, "database", "M3 5a7 3 0 1 0 14 0 7 3 0 1 0-14 0v10a7 3 0 0 0 14 0V5M3 10a7 3 0 0 0 14 0";
    Cache, "cache", "M12 1L3 12h6l-1 7 9-11h-6z";
    Queue, "queue", "M2 4h16M2 10h16M2 16h16";
    Container, "container", "M1 4h18v12H1zM5 7v6m5-6v6m5-6v6";
    Scheduler, "scheduler", "M2 2h6v6H2zM12 2h6v6h-6zM2 12h6v6H2zM12 12h6v6h-6z";
    Commit, "commit", "M1 10h4m10 0h4M15 10a5 5 0 1 1-10 0 5 5 0 1 1 10 0";
    Build, "build", "M2 6l8-4 8 4v9l-8 4-8-4zM2 6l8 4 8-4M10 10v9";
    Test, "test", "M7 2h6m-5 0v6L2 18h16L12 8V2M6 12h8";
    Deploy, "deploy", "M10 13V1M5 6l5-5 5 5M2 12v6h16v-6";
    Monitor, "monitor", "M1 3h18v12H1zM7 19h6m-3-4v4M4 10h3l2-4 3 6 2-3h2";
    Canary, "canary", "M3 14l3-5 4 4 4-7 3 3M2 18h16";
    E2e, "e2e", "M1 2h18v16H1zM1 7h18M4 4.5h.1m3 0h.1M6 12l3 3 5-5";
    Scan, "scan", "M10 1l8 3v5q0 7-8 10Q2 16 2 9V4zM6 10l3 3 5-6";
    Live, "live", "M2 10l5 5L18 4";
    User, "user", "M14 6a4 4 0 1 1-8 0 4 4 0 1 1 8 0M3 18a7 6 0 0 1 14 0";
    System, "system", "M1 3h18v14H1zM1 8h18M6 8v9";
    Group, "group", "M1 6V2h5m8 0h5v4M1 14v4h5m8 0h5v-4M5 8h3v4H5zm7 0h3v4h-3z";
    Storage, "storage", "M1 6l9-4 9 4-9 4zM1 10l9 4 9-4M1 14l9 4 9-4";
}
