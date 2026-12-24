//! Run one JSON example in a Rust engine and return the final geometry and elapsed time.
#[cfg(feature = "shoal")]
mod shoal;
mod topolayout;

use std::{
    env,
    hint::black_box,
    io::{self, Read},
    num::NonZeroUsize,
    time::{Duration, Instant},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// Time the engine calls only. Drop all but the last output outside the interval.
fn measure<T, E>(
    repeat: NonZeroUsize,
    mut solve: impl FnMut() -> std::result::Result<T, E>,
) -> std::result::Result<(T, Duration), E> {
    let mut total = Duration::ZERO;
    let mut once = || {
        let start = Instant::now();
        let output = black_box(solve()?);
        total += start.elapsed();
        Ok(output)
    };
    let mut last = once()?;
    for _ in 1..repeat.get() {
        drop(last);
        last = once()?;
    }
    Ok((last, total))
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let engine = args.next().ok_or("expected engine name")?;
    let repeat = args.next().ok_or("expected repeat count")?.parse()?;
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input)?;
    let (drawing, elapsed) = match engine.as_str() {
        "topolayout" => topolayout::run(&input, repeat)?,
        #[cfg(feature = "shoal")]
        "shoal" => shoal::run(&input, repeat)?,
        _ => return Err(format!("unknown engine {engine}").into()),
    };
    println!(
        r#"{{"elapsedNs":{},"layout":{}}}"#,
        elapsed.as_nanos(),
        drawing
    );
    Ok(())
}
