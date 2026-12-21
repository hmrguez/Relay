use super::{Console, DataView, Rc, ScrollHandle, database::Grid};
use std::{cell::OnceCell, ops::Range};

/// One layout per query result or table page, shared by headers and rows.
#[derive(Default)]
pub(in crate::app) struct Columns {
    pub scroll: ScrollHandle,
    edges: OnceCell<Rc<[f32]>>,
}

impl Console {
    pub(in crate::app) fn columns(&self) -> &Columns {
        match &self.view {
            DataView::Table(t) => &t.layout,
            _ => &self.layout,
        }
    }
}

impl Columns {
    pub fn edges(&self, grid: &Grid) -> Rc<[f32]> {
        if grid.columns.is_empty() {
            return Rc::from([0.]);
        }
        self.edges
            .get_or_init(|| {
                let mut edges = vec![0.];
                let mut x = 0.;
                for (i, name) in grid.columns.iter().enumerate() {
                    let longest = grid
                        .rows
                        .iter()
                        .take(80)
                        .filter_map(|row| row.get(i))
                        .map(|s| s.chars().take(40).count())
                        .max()
                        .unwrap_or_default();
                    x += (longest.max(name.chars().count()) as f32 * 7.8 + 28.).clamp(54., 320.);
                    edges.push(x);
                }
                edges.into()
            })
            .clone()
    }

    pub fn visible(&self, edges: &[f32], gutter: f32, viewport: f32) -> Range<usize> {
        let n = edges.len() - 1;
        let x = -f32::from(self.scroll.offset().x);
        let left = x.clamp(0., (edges[n] + gutter - viewport).max(0.)) - gutter;
        let right = left + viewport;
        // Keep one spare column on either side while the viewport resizes.
        let start = edges.partition_point(|&x| x <= left).saturating_sub(2);
        let end = (edges.partition_point(|&x| x < right) + 1).min(n);
        start..end
    }
}
