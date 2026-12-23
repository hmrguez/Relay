use super::*;
use editor::markdown::{Block, Document, Kind};
use gpui_component::scroll::ScrollableElement;
mod commands;
mod history;
#[cfg(test)]
mod interaction;
mod popup;
pub(super) mod reading;
pub(in crate::app) use reading::Prepared;
mod selection;
mod view;

type ContextMd<'a> = Context<'a, Markdown>;
struct Editing {
    index: usize,
    input: Field,
    _sub: Subscription,
    _selection: Subscription,
    selected: bool,
}

pub(in crate::app) struct Markdown {
    pub(super) compact: std::cell::Cell<bool>,
    focus: FocusHandle,
    selection: selection::Selection,
    raw: Field,
    doc: Document,
    list: ListState,
    editing: Option<Editing>,
    menu: Option<usize>,
    slash: bool,
    undo: Vec<String>,
    redo: Vec<String>,
    typing: Option<Instant>,
}

fn wrap_preview(cx: &App) -> bool {
    cx.try_global::<Preferences>()
        .is_none_or(|p| p.behavior.wrap_markdown)
}

impl Markdown {
    pub(in crate::app) fn new(raw: Field, cx: &mut App) -> Entity<Self> {
        let doc = Document::parse(&raw.read(cx).value());
        cx.new(|cx| Self {
            focus: cx.focus_handle(),
            selection: Default::default(),
            compact: Default::default(),
            raw,
            list: ListState::new(doc.blocks.len() + 1, ListAlignment::Top, px(350.)),
            doc,
            editing: None,
            menu: None,
            slash: false,
            undo: vec![],
            redo: vec![],
            typing: None,
        })
    }

    pub(in crate::app) fn set_wrap(&mut self, wrap: bool, w: &mut Window, cx: &mut ContextMd) {
        if let Some(edit) = &self.editing {
            edit.input.update(cx, |s, cx| s.set_soft_wrap(wrap, w, cx));
        }
        let top = self.list.logical_scroll_top();
        self.list.reset(self.list.item_count());
        self.list.clone().measure_all();
        self.list.scroll_to(ListOffset {
            item_ix: top.item_ix,
            offset_in_item: px(0.),
        });
        cx.notify();
    }

    fn is_title(&self, i: usize) -> bool {
        self.doc.blocks[i].kind == Kind::Heading(1)
            && (i == 0 || (i == 1 && self.doc.blocks[0].kind == Kind::Metadata))
    }

    fn edit(&mut self, i: usize, offset: usize, w: &mut Window, cx: &mut ContextMd) {
        self.selection = Default::default();
        let block = &self.doc.blocks[i];
        let input = cx.new(|cx| {
            InputState::new(w, cx)
                .auto_grow(1, 60)
                .soft_wrap(wrap_preview(cx))
                .placeholder(if self.is_title(i) {
                    "Untitled"
                } else if block.kind == Kind::Metadata {
                    "Metadata"
                } else {
                    "Type '/' for commands"
                })
                .default_value(block.body.clone())
        });
        let sub = cx.subscribe_in(&input, w, move |v, input, event: &InputEvent, w, cx| {
            if v.editing.as_ref().is_none_or(|e| e.input != *input) {
                return;
            }
            match event {
                InputEvent::Change => {
                    let body = input.read(cx).value();
                    let b = &mut v.doc.blocks[i];
                    v.slash = (b.body.is_empty() || v.slash)
                        && body.starts_with('/')
                        && !body.contains('\n')
                        && !b.kind.literal();
                    // Adjacent fences share a newline until the first field is added.
                    if b.kind == Kind::Metadata
                        && !body.is_empty()
                        && !b.suffix.starts_with(['\r', '\n'])
                    {
                        b.suffix.insert_str(0, v.doc.nl);
                    }
                    b.body = body.to_string();
                    v.menu = v.slash.then_some(0);
                    if let Some(kind) = commands::shortcut(&body)
                        && (b.kind == Kind::Text
                            || (b.kind == Kind::Bullet && kind == Kind::Task(false)))
                    {
                        b.body.clear();
                        v.choose(commands::Command::Turn(kind), w, cx);
                        return;
                    }
                    v.sync(true, w, cx);
                }
                InputEvent::Blur => {
                    v.raw.update(cx, |_, cx| cx.emit(InputEvent::Blur));
                    v.finish(cx);
                }
                _ => {}
            }
        });
        self.slash = false;
        self.menu = None;
        self.typing = None;
        input.update(cx, |state, cx| {
            let pos = state
                .text()
                .offset_to_position(offset.min(block.body.len()));
            state.set_cursor_position(pos, w, cx);
        });
        let selection = cx.observe_in(&input, w, |v, input, w, cx| {
            let Some(edit) = &mut v.editing else { return };
            if edit.input != input {
                return;
            }
            let selected = input.update(cx, |s, cx| {
                s.selected_text_range(false, w, cx)
                    .is_some_and(|r| !r.range.is_empty())
            });
            if edit.selected != selected {
                edit.selected = selected;
                cx.notify();
            }
        });
        self.editing = Some(Editing {
            _selection: selection,
            selected: false,
            index: i,
            input,
            _sub: sub,
        });
        self.reveal(i, w, cx);
        cx.notify();
    }

    fn reveal(&self, i: usize, w: &mut Window, cx: &mut ContextMd) {
        let weak = cx.weak_entity();
        w.on_next_frame(move |_, cx| {
            let _ = weak.update(cx, |v, cx| {
                if v.editing.as_ref().is_some_and(|e| e.index == i) {
                    v.list.scroll_to_reveal_item(i);
                    cx.notify();
                }
            });
        });
    }

    fn finish(&mut self, cx: &mut ContextMd) {
        self.slash = false;
        self.menu = None;
        self.editing = None;
        self.typing = None;
        cx.notify();
    }

    fn insert(&mut self, after: usize, w: &mut Window, cx: &mut ContextMd) {
        self.doc.insert(after + 1, Block::text(""));
        self.sync(false, w, cx);
        self.edit(after + 1, 0, w, cx);
    }

    fn reorder(&mut self, from: usize, to: usize, w: &mut Window, cx: &mut ContextMd) {
        if from == to || from >= self.doc.blocks.len() {
            return;
        }
        self.finish(cx);
        self.doc.move_to(from, to);
        self.sync(false, w, cx);
    }

    fn check(&mut self, i: usize, w: &mut Window, cx: &mut ContextMd) {
        let block = &mut self.doc.blocks[i];
        if let Kind::Task(checked) = block.kind {
            block.kind = Kind::Task(!checked);
            let mark = block.prefix.len() - 3;
            block
                .prefix
                .replace_range(mark..mark + 1, if checked { " " } else { "x" });
            self.sync(false, w, cx);
        }
    }
}

impl Render for Markdown {
    fn render(&mut self, _: &mut Window, cx: &mut ContextMd) -> impl IntoElement {
        let render = cx.processor(|v, i, w, cx| v.block(i, w, cx).into_any_element());
        let state = self.list.clone();
        // GPUI discards block heights on width changes. Request a full measurement
        // before the list's first prepaint at each width, including initial load.
        let measure = canvas(
            move |bounds, _, _| {
                if bounds.size.width != state.viewport_bounds().size.width {
                    state.measure_all();
                }
            },
            |_, _, _, _| {},
        );
        self.gestures(cx)
            .size_full()
            .relative()
            .child(measure.absolute().inset_0())
            .child(list(self.list.clone(), render).size_full())
            .vertical_scrollbar(&self.list)
    }
}

#[cfg(test)]
mod wrap_test;
