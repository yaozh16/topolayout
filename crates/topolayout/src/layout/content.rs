//! Measure proxy titles and member grids before routing. Fixed frames retain their size.
use super::tracks::Tracks;
use crate::*;

pub(crate) struct ContentConfig {
    pub icon_size: f64,
    pub icon_gap: f64,
    pub member_grid: GridGaps,
    pub member_header_ratio: f64,
    pub member_header_max: f64,
    pub member_width_ratio: f64,
    pub member_height_ratio: f64,
}

impl Default for ContentConfig {
    fn default() -> Self {
        Self {
            icon_size: 20.,
            icon_gap: 8.,
            member_grid: GridGaps::default(),
            member_header_ratio: 0.36,
            member_header_max: 40.,
            member_width_ratio: 0.88,
            member_height_ratio: 0.90,
        }
    }
}

pub(crate) const MEMBER_DX: f64 = 4.;
pub(crate) const MEMBER_DY: f64 = 6.;

pub(crate) struct MemberText<'a> {
    pub text: &'a str,
    pub config: TextConfig,
    pub horizontal_icon: Option<bool>,
}
pub(crate) struct Members {
    pub layout: LayoutResult,
    pub text: Vec<TextLayout>,
}

impl ContentConfig {
    pub fn measure(&self, item: &MemberText<'_>) -> Result<TextLayout, LayoutError> {
        let icon = item
            .horizontal_icon
            .map(|horizontal| (horizontal, self.icon_size, self.icon_gap));
        TextLayout::with_icon(item.text, &item.config, icon)
    }

    pub fn members(
        &self,
        items: &mut [MemberText<'_>],
        width: Dimension,
    ) -> Result<Members, LayoutError> {
        let columns = (items.len() as f64).sqrt().ceil() as usize;
        let mut text = items
            .iter()
            .map(|item| self.measure(item))
            .collect::<Result<Vec<_>, _>>()?;
        if let Dimension::Fixed(width) = width {
            let mut spans = vec![0_f64; columns];
            for (i, t) in text.iter().enumerate() {
                spans[i % columns] = spans[i % columns].max(t.size.width);
            }
            // Release unused space from narrow columns before wrapping wider ones.
            spans.sort_by(f64::total_cmp);
            let gaps = (1..columns)
                .map(|i| {
                    self.member_grid
                        .column_gaps
                        .as_ref()
                        .map_or(MEMBER_DX, |g| g.at(i - 1, MEMBER_DX))
                })
                .sum::<f64>();
            let mut available = width * self.member_width_ratio - gaps;
            for (i, span) in spans.into_iter().enumerate() {
                let share = available / (columns - i) as f64;
                if share < span {
                    for (item, layout) in items.iter_mut().zip(&mut text) {
                        if layout.size.width > share {
                            item.config.width = Dimension::Fixed(share.max(1.));
                            *layout = self.measure(item)?;
                        }
                    }
                    break;
                }
                available -= span;
            }
        }
        let sizes: Vec<_> = text.iter().map(|v| v.size).collect();
        let (size, rects) = Tracks::grid(&sizes, columns, &self.member_grid, MEMBER_DX, MEMBER_DY);
        let layout = LayoutResult {
            width: size.width,
            height: size.height,
            nodes: rects
                .into_iter()
                .enumerate()
                .map(|(id, bounds)| NodeLayout { id, bounds })
                .collect(),
            ..LayoutResult::default()
        };
        Ok(Members { layout, text })
    }

    #[cfg(feature = "json")]
    pub fn proxy_size(&self, title: &TextLayout, grid: &LayoutResult) -> Size {
        let mut size = title.size;
        if title.config.width == Dimension::Auto {
            size.width = size.width.max(grid.width / self.member_width_ratio);
        }
        if title.config.height == Dimension::Auto {
            let body = Size {
                width: size.width,
                height: grid.height / self.member_height_ratio,
            };
            // Solve H >= max(title, min(H * ratio, cap)) + body at the two breakpoints.
            let header = (body.height * self.member_header_ratio
                / (1. - self.member_header_ratio).max(0.))
            .min(self.member_header_max)
            .max(title.size.height);
            let title = Size {
                width: size.width,
                height: header,
            };
            size.height = Tracks::pair(title, body, false, 0.).0.height.ceil();
        }
        size
    }
}
