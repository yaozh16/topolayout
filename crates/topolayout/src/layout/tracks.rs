//! Intrinsic track sizes and cell placement shared by grids and one-axis flex layouts.
use crate::{Align, Cell, Gaps, Rect, Size};

#[derive(Default)]
struct Track {
    start: f64,
    span: f64,
    labels: Vec<(usize, f64)>,
}

#[derive(Default)]
pub(crate) struct Tracks {
    columns: Vec<Track>,
    rows: Vec<Track>,
}
fn measure(tracks: &mut Vec<Track>, index: usize, length: f64) {
    if index >= tracks.len() {
        tracks.resize_with(index + 1, Track::default);
    }
    tracks[index].span = tracks[index].span.max(length);
}

fn position(tracks: &mut [Track], gaps: Option<&Gaps>, default: f64) -> f64 {
    let mut end = 0.;
    for i in 0..tracks.len() {
        if i > 0 {
            end += gaps.map_or(default, |g| g.at(i - 1, default));
        }
        // A long caption can use all intervening tracks and gaps. Reserve
        // only the shortfall at the last boundary of its span.
        for &(from, length) in &tracks[i].labels {
            end = end.max(tracks[from].start + tracks[from].span + length);
        }
        tracks[i].start = end;
        end += tracks[i].span;
    }
    end
}

fn fit(track: &Track, span: f64, align: Align, stretch: bool) -> (f64, f64) {
    let length = if stretch { track.span } else { span };
    let offset = match align {
        Align::Start => 0.,
        Align::Center => (track.span - length) / 2.,
        Align::End => track.span - length,
    };
    (track.start + offset, length)
}

impl Tracks {
    pub fn add(&mut self, col: usize, row: usize, size: Size) {
        measure(&mut self.columns, col, size.width);
        measure(&mut self.rows, row, size.height);
    }

    pub fn reserve(&mut self, horizontal: bool, a: usize, b: usize, length: f64) {
        let tracks = if horizontal {
            &mut self.columns
        } else {
            &mut self.rows
        };
        tracks[a.max(b)].labels.push((a.min(b), length));
    }

    pub fn place(&mut self, columns: Option<&Gaps>, rows: Option<&Gaps>, dx: f64, dy: f64) -> Size {
        Size {
            width: position(&mut self.columns, columns, dx),
            height: position(&mut self.rows, rows, dy),
        }
    }

    // A stretched container passes its extra space down to its tracks.
    pub fn expand(&mut self, dx: f64, dy: f64) {
        for (tracks, spare) in [(&mut self.columns, dx), (&mut self.rows, dy)] {
            if spare > 0. {
                let share = spare / tracks.len() as f64;
                for (index, track) in tracks.iter_mut().enumerate() {
                    track.start += share * index as f64;
                    track.span += share;
                }
            }
        }
    }

    pub fn cell(&self, col: usize, row: usize, size: Size, cell: Cell) -> Rect {
        let (x, width) = fit(&self.columns[col], size.width, cell.align_x, cell.stretch_x);
        let (y, height) = fit(&self.rows[row], size.height, cell.align_y, cell.stretch_y);
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    pub fn grid(
        sizes: &[Size],
        columns: usize,
        gaps: &crate::GridGaps,
        dx: f64,
        dy: f64,
    ) -> (Size, Vec<Rect>) {
        let mut tracks = Self::default();
        for (i, &size) in sizes.iter().enumerate() {
            tracks.add(i % columns, i / columns, size);
        }
        let size = tracks.place(gaps.column_gaps.as_ref(), gaps.row_gaps.as_ref(), dx, dy);
        let cells = sizes
            .iter()
            .enumerate()
            .map(|(i, &s)| tracks.cell(i % columns, i / columns, s, Cell::default()))
            .collect();
        (size, cells)
    }

    pub fn pair(a: Size, b: Size, horizontal: bool, gap: f64) -> (Size, Rect, Rect) {
        let (x, y) = if horizontal { (1, 0) } else { (0, 1) };
        let mut tracks = Self::default();
        tracks.add(0, 0, a);
        tracks.add(x, y, b);
        let size = tracks.place(None, None, gap, gap);
        (
            size,
            tracks.cell(0, 0, a, Cell::default()),
            tracks.cell(x, y, b, Cell::default()),
        )
    }
}
