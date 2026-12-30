use super::*;
mod copy;
mod gestures;
use std::{
    cell::{Cell, OnceCell, RefCell},
    ops::Range,
};

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Position {
    message: usize,
    block: usize,
    cell: usize,
    byte: usize,
}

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
pub(in crate::app) struct Selection {
    focus: OnceCell<FocusHandle>,
    regions: RefCell<Vec<Region>>,
    endpoints: RefCell<Option<(Hit, Hit)>>,
    press: Cell<Option<Point<Pixels>>>,
    dragged: Cell<bool>,
}

#[derive(Clone)]
pub(in crate::app::ui) struct Preview {
    selection: Rc<Selection>,
    pub(super) origin: reading::Origin,
    message: usize,
    block: usize,
    pub cell: usize,
    pub last_cell: bool,
    pub(super) source_offset: isize,
    selected: Range<Position>,
}

impl Preview {
    pub fn dragged(&self) -> bool {
        self.selection.dragged.get()
    }

    pub fn range(&self, len: usize) -> Range<usize> {
        let start = Position {
            message: self.message,
            block: self.block,
            cell: self.cell,
            byte: 0,
        };
        let local = |pos: Position| pos.clamp(start, Position { byte: len, ..start }).byte;
        local(self.selected.start)..local(self.selected.end)
    }

    pub fn register(
        &self,
        bounds: Bounds<Pixels>,
        displayed_len: usize,
        index: impl Fn(Point<Pixels>) -> usize + 'static,
        source: impl Fn(Range<usize>) -> Range<usize> + 'static,
    ) {
        let message = self.message;
        let (block, cell, offset) = (self.block, self.cell, self.source_offset);
        let last_cell = self.last_cell;
        let source = Rc::new(move |range| {
            let raw = source(range);
            raw.start.saturating_add_signed(offset)..raw.end.saturating_add_signed(offset)
        });
        self.selection.regions.borrow_mut().push(Region {
            bounds,
            hit: Box::new(move |p| Hit {
                position: Position {
                    message,
                    block,
                    cell,
                    byte: index(p),
                },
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

    fn extend(&self, p: Point<Pixels>) -> bool {
        let Some(start) = self.press.get() else {
            return false;
        };
        if !self.dragged.get() && (p - start).magnitude() < 3. {
            return false;
        }
        self.dragged.set(true);
        if let Some(hit) = self.hit(p)
            && let Some((_, head)) = &mut *self.endpoints.borrow_mut()
            && hit.position != head.position
        {
            *head = hit;
            return true;
        }
        false
    }

    fn ordered(&self) -> Option<(Hit, Hit)> {
        let (a, b) = self.endpoints.borrow().clone()?;
        Some(if a.position <= b.position {
            (a, b)
        } else {
            (b, a)
        })
    }

    // A replacement may change both the source maps and the block indices.
    pub(in crate::app) fn invalidate_from(&self, message: usize, block: usize) {
        if let Some((_, end)) = self.ordered()
            && (end.position.message, end.position.block) >= (message, block)
        {
            self.endpoints.take();
            self.press.set(None);
        }
    }

    pub(in crate::app::ui) fn preview(
        self: &Rc<Self>,
        message: Option<usize>,
        i: usize,
        block: &Block,
        w: &Window,
    ) -> Preview {
        Preview {
            selection: self.clone(),
            origin: if message.is_some() {
                reading::Origin::Chat
            } else {
                reading::Origin::Editor
            },
            message: message.unwrap_or_default(),
            block: i,
            cell: 0,
            last_cell: false,
            source_offset: if matches!(block.kind, Kind::Heading(_)) {
                -(block.prefix.len() as isize)
            } else {
                0
            },
            selected: self
                .focus
                .get()
                .filter(|f| f.is_focused(w))
                .and_then(|_| self.ordered())
                .map(|(a, b)| a.position..b.position)
                .unwrap_or_default(),
        }
    }

    pub(in crate::app::ui) fn press(&self, p: Point<Pixels>, w: &mut Window, cx: &App) {
        self.dragged.set(false);
        self.press.set(Some(p));
        self.endpoints.replace(self.hit(p).map(|a| (a.clone(), a)));
        w.focus(self.focus.get_or_init(|| cx.focus_handle()));
    }
}

impl Markdown {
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
                .borrow()
                .as_ref()
                .filter(|(hit, _)| hit.position.block == i)
                .map_or(usize::MAX, |(hit, _)| {
                    (hit.source)(hit.position.byte..hit.position.byte).start
                });
            self.edit(i, offset, w, cx);
        }
    }
}
