use super::*;
mod gestures;
use std::{
    cell::{Cell, RefCell},
    ops::Range,
};

type Position = (usize, usize, usize); // block, table cell, displayed byte

// Keep the endpoint's source map alive when its row scrolls out of view.
#[derive(Clone)]
struct Hit {
    position: Position,
    displayed_len: usize,
    last_cell: bool,
    source: Rc<dyn Fn(Range<usize>) -> Range<usize>>,
}

struct Region {
    bounds: Bounds<Pixels>,
    hit: Box<dyn Fn(Point<Pixels>) -> Hit>,
}

#[derive(Default)]
pub(super) struct Selection {
    regions: Rc<RefCell<Vec<Region>>>,
    endpoints: Option<(Hit, Hit)>,
    press: Option<Point<Pixels>>,
    dragged: Rc<Cell<bool>>,
}

#[derive(Clone)]
pub(super) struct Preview {
    regions: Rc<RefCell<Vec<Region>>>,
    pub dragged: Rc<Cell<bool>>,
    block: usize,
    pub cell: usize,
    pub last_cell: bool,
    prefix: usize,
    selected: Range<Position>,
}

impl Preview {
    pub fn range(&self, len: usize) -> Range<usize> {
        let local = |pos: Position| {
            if pos < (self.block, self.cell, 0) {
                0
            } else if pos > (self.block, self.cell, len) {
                len
            } else {
                pos.2
            }
        };
        local(self.selected.start)..local(self.selected.end)
    }

    pub fn register(
        &self,
        bounds: Bounds<Pixels>,
        displayed_len: usize,
        index: impl Fn(Point<Pixels>) -> usize + 'static,
        source: impl Fn(Range<usize>) -> Range<usize> + 'static,
    ) {
        let (block, cell, prefix) = (self.block, self.cell, self.prefix);
        let last_cell = self.last_cell;
        let source = Rc::new(move |range| {
            let raw = source(range);
            raw.start.saturating_sub(prefix)..raw.end.saturating_sub(prefix)
        });
        self.regions.borrow_mut().push(Region {
            bounds,
            hit: Box::new(move |p| Hit {
                position: (block, cell, index(p)),
                displayed_len,
                last_cell,
                source: source.clone(),
            }),
        });
    }
}

impl Selection {
    fn hit(&self, p: Point<Pixels>) -> Option<Hit> {
        // Only painted layouts are registered. Prefer the closest line, then
        // the nearest cell on that line, even in the gaps between blocks.
        self.regions
            .borrow()
            .iter()
            .min_by_key(|r| {
                let b = r.bounds;
                (
                    (b.top() - p.y).max(p.y - b.bottom()).max(px(0.)),
                    (b.left() - p.x).max(p.x - b.right()).max(px(0.)),
                )
            })
            .map(|r| (r.hit)(p))
    }

    fn extend(&mut self, p: Point<Pixels>) -> bool {
        let Some(start) = self.press else {
            return false;
        };
        if !self.dragged.get() && (p - start).magnitude() < 3. {
            return false;
        }
        self.dragged.set(true);
        if let Some(hit) = self.hit(p)
            && let Some((_, head)) = &mut self.endpoints
            && hit.position != head.position
        {
            *head = hit;
            return true;
        }
        false
    }

    fn ordered(&self) -> Option<(&Hit, &Hit)> {
        let (a, b) = self.endpoints.as_ref()?;
        Some(if a.position <= b.position {
            (a, b)
        } else {
            (b, a)
        })
    }

    fn copy(&self, doc: &Document) -> Option<String> {
        let (a, b) = self.ordered()?;
        if a.position == b.position {
            return None;
        }
        let (first, last) = if a.position.0 == b.position.0 && a.position.1 == b.position.1 {
            let raw = (a.source)(a.position.2..b.position.2);
            (raw.start, raw.end)
        } else {
            // Keep the outer pipes when a selection includes the whole table.
            let start = if a.position.1 == 0 && a.position.2 == 0 {
                0
            } else {
                (a.source)(a.position.2..a.displayed_len).start
            };
            let end = if b.last_cell && b.position.2 == b.displayed_len {
                doc.blocks.get(b.position.0)?.body.len()
            } else {
                (b.source)(0..b.position.2).end
            };
            (start, end)
        };
        let mut text = String::new();
        for i in a.position.0..=b.position.0 {
            let block = doc.blocks.get(i)?;
            let start = if i == a.position.0 { first } else { 0 };
            let end = if i == b.position.0 {
                last
            } else {
                block.body.len()
            };
            if i != a.position.0 {
                text.push_str(&block.before);
            }
            let whole = start == 0 && end == block.body.len();
            if whole || (i != a.position.0 && end > 0) {
                text.push_str(&block.prefix);
            }
            text.push_str(block.body.get(start..end)?);
            if whole || (i != b.position.0 && start < block.body.len()) {
                text.push_str(&block.suffix);
            }
        }
        Some(text)
    }
}

impl Markdown {
    pub(super) fn preview(&self, i: usize, w: &Window) -> Preview {
        let block = &self.doc.blocks[i];
        Preview {
            regions: self.selection.regions.clone(),
            dragged: self.selection.dragged.clone(),
            block: i,
            cell: 0,
            last_cell: false,
            prefix: if matches!(block.kind, Kind::Heading(_)) {
                block.prefix.len()
            } else {
                0
            },
            selected: if self.focus.is_focused(w) {
                self.selection
                    .ordered()
                    .map(|(a, b)| a.position..b.position)
                    .unwrap_or_default()
            } else {
                (0, 0, 0)..(0, 0, 0)
            },
        }
    }

    pub(super) fn press(&mut self, p: Point<Pixels>, w: &mut Window, cx: &mut ContextMd) {
        let s = &mut self.selection;
        s.dragged.set(false);
        s.press = Some(p);
        s.endpoints = s.hit(p).map(|a| (a.clone(), a));
        w.focus(&self.focus);
        cx.notify();
    }

    pub(super) fn click(&mut self, i: usize, w: &mut Window, cx: &mut ContextMd) {
        if self.selection.dragged.get() {
            return;
        }
        if self.doc.blocks[i].kind == Kind::Divider {
            self.insert(i, w, cx);
        } else {
            let offset = self
                .selection
                .endpoints
                .as_ref()
                .filter(|(hit, _)| hit.position.0 == i)
                .map_or(usize::MAX, |(hit, _)| {
                    (hit.source)(hit.position.2..hit.position.2).start
                });
            self.edit(i, offset, w, cx);
        }
    }
}
