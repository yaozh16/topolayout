//! Read one graph and write the layout or an image. Diagnostics go to stderr.
mod mermaid;
mod puml;
mod renderer;

use clap::{Args, Parser, ValueEnum};
use std::{
    fs,
    io::{self, Read, Write},
    path::PathBuf,
    process::ExitCode,
};
use topolayout::json::PreparedRequest;

/// Compute graph layouts from JSON, C4-PlantUML or Mermaid C4 and flowcharts.
#[derive(Parser)]
#[command(name = "topolayout", version)]
enum Cli {
    /// Lay out one graph and export JSON, SVG or PNG.
    Layout(Layout),
    /// Print built-in icon names and 20 × 20 SVG path data as JSON.
    Icons,
}

#[derive(Args)]
struct Layout {
    /// Read JSON, C4-PlantUML (.puml) or Mermaid (.mmd, .mermaid) from a file or stdin (-).
    #[arg(default_value = "-")]
    input: PathBuf,

    /// Write the result to this file or to standard output (-).
    #[arg(short, long, default_value = "-")]
    output: PathBuf,

    /// Override the output format inferred from .svg or .png (otherwise JSON).
    #[arg(short, long, value_enum)]
    format: Option<Format>,
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Json,
    Svg,
    Png,
}

impl Layout {
    fn output_format(&self) -> Format {
        self.format
            .or_else(|| Format::from_str(self.output.extension()?.to_str()?, true).ok())
            .unwrap_or(Format::Json)
    }

    fn run(self) -> Result<(), Box<dyn std::error::Error>> {
        let format = self.output_format();
        let data = if self.input.as_os_str() == "-" {
            let mut data = Vec::new();
            io::stdin().read_to_end(&mut data)?;
            data
        } else {
            fs::read(&self.input)?
        };

        // Finish encoding before opening the output file so errors leave it intact.
        let input = data.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&data);
        let is_puml = self
            .input
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("puml"))
            || input
                .split(|&c| c == b'\n')
                .map(<[u8]>::trim_ascii_start)
                .find(|line| !line.is_empty() && !line.starts_with(b"'"))
                .is_some_and(|line| line.starts_with(b"@startuml"));
        let bytes = if is_puml {
            let diagram = puml::Diagram::parse(std::str::from_utf8(input)?)?;
            diagram.export(format)?
        } else if mermaid::recognizes(&self.input, input) {
            mermaid::export(std::str::from_utf8(input)?, format)?
        } else {
            let request = PreparedRequest::parse(&data)?;
            let drawing = request.layout()?;
            format.encode(|| drawing.to_json(), || renderer::svg(&drawing, &data))?
        };
        if self.output.as_os_str() == "-" {
            io::stdout().write_all(&bytes)?;
        } else {
            fs::write(self.output, bytes)?;
        }
        Ok(())
    }
}

impl Format {
    fn encode(
        self,
        json: impl FnOnce() -> Result<Vec<u8>, String>,
        svg: impl FnOnce() -> Result<Vec<u8>, Box<dyn std::error::Error>>,
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        match self {
            Self::Json => {
                let mut json = json()?;
                json.push(b'\n');
                Ok(json)
            }
            Self::Svg => svg(),
            Self::Png => Ok(topolayout::render::svg_to_png(&svg()?)?),
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    match Cli::parse() {
        Cli::Layout(layout) => layout.run(),
        Cli::Icons => {
            let icons: std::collections::BTreeMap<_, _> = topolayout::render::Icon::ALL
                .iter()
                .map(|icon| (icon.name(), icon.path()))
                .collect();
            let mut out = io::stdout().lock();
            serde_json::to_writer_pretty(&mut out, &icons)?;
            writeln!(out)?;
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("topolayout: {e}");
            ExitCode::FAILURE
        }
    }
}
