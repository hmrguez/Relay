use super::*;
use editor::markdown::{Block, Document, Kind};
use gpui_component::{input::Rope, scroll::ScrollableElement};
mod commands;
mod history;
#[cfg(test)]
mod interaction;
mod layout;
mod load;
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
    prepared: load::Cache,
    list: ListState,
    remeasure: bool,
    editing: Option<Editing>,
    menu: Option<usize>,
    slash: bool,
    undo: Vec<Rope>,
    redo: Vec<Rope>,
    typing: Option<Instant>,
}

fn wrap_preview(cx: &App) -> bool {
    cx.try_global::<Preferences>()
        .is_none_or(|p| p.behavior.wrap_markdown)
}

impl Markdown {
    pub(in crate::app) fn new(raw: Field, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            Self::load(&raw, cx);
            Self {
                focus: cx.focus_handle(),
                selection: Default::default(),
                compact: Default::default(),
                raw,
                list: ListState::new(0, ListAlignment::Top, px(350.)),
                remeasure: true,
                doc: Document::default(),
                prepared: Default::default(),
                editing: None,
                menu: None,
                slash: false,
                undo: vec![],
                redo: vec![],
                typing: None,
            }
        })
    }

    pub(in crate::app) fn set_wrap(&mut self, wrap: bool, w: &mut Window, cx: &mut ContextMd) {
        if let Some(edit) = &self.editing {
            edit.input.update(cx, |s, cx| s.set_soft_wrap(wrap, w, cx));
        }
        let top = self.list.logical_scroll_top();
        self.list.reset(self.list.item_count());
        self.remeasure = true;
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
        // Structural changes reopen the editor. Within a typing session
        // the block starts at a fixed byte offset in the raw buffer.
        let start = self.doc.blocks[..i]
            .iter()
            .map(|b| b.before.len() + b.prefix.len() + b.body.len() + b.suffix.len())
            .sum::<usize>()
            + block.before.len();
        let sub = cx.subscribe_in(&input, w, move |v, input, event: &InputEvent, w, cx| {
            if v.editing.as_ref().is_none_or(|e| e.input != *input) {
                return;
            }
            match event {
                InputEvent::Change => {
                    let body = input.read(cx).value();
                    let b = &mut v.doc.blocks[i];
                    let old = b.source();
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
                    let new = b.source();
                    v.sync(Some((start, old, new)), w, cx);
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
        self.sync(None, w, cx);
        self.edit(after + 1, 0, w, cx);
    }

    fn reorder(&mut self, from: usize, to: usize, w: &mut Window, cx: &mut ContextMd) {
        if from == to || from >= self.doc.blocks.len() {
            return;
        }
        self.finish(cx);
        self.doc.move_to(from, to);
        self.sync(None, w, cx);
    }

    fn check(&mut self, i: usize, w: &mut Window, cx: &mut ContextMd) {
        let block = &mut self.doc.blocks[i];
        if let Kind::Task(checked) = block.kind {
            block.kind = Kind::Task(!checked);
            let mark = block.prefix.len() - 3;
            block
                .prefix
                .replace_range(mark..mark + 1, if checked { " " } else { "x" });
            self.sync(None, w, cx);
        }
    }
}

#[cfg(test)]
mod wrap_test;
