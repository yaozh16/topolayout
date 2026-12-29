//! Run Topolayout with the same graph and view preparation as the CLI and C library.
use super::{Duration, NonZeroUsize, Result, measure};
use topolayout::json::PreparedRequest;

pub fn run(input: &[u8], repeat: NonZeroUsize) -> Result<(String, Duration)> {
    let request = PreparedRequest::parse(input)?;
    let (drawing, elapsed) = measure(repeat, || request.layout())?;
    Ok((String::from_utf8(drawing.to_json()?)?, elapsed))
}
