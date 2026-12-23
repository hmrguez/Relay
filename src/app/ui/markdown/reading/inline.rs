use super::*;
use ::markdown::{ParseOptions, mdast::Node, to_mdast};
use std::ops::Range;

mod literal;
pub(super) use literal::literal;
mod paint;
mod parse;
mod source;

// TextView's inline code highlight fills the line box. Keep the whole paragraph
// in one shaped text layout so a padded, rounded span can wrap with its prose.
#[derive(Default)]
pub(super) struct Prose {
    pub(super) text: String,
    map: source::Map,
    spans: Vec<(usize, HighlightStyle)>,
    code: Vec<Range<usize>>,
    links: Vec<(Range<usize>, String)>,
}

impl Prose {
    pub(super) fn runs(&self, base: &TextStyle, mono: &SharedString) -> Vec<TextRun> {
        let mut start = 0;
        let mut code = self.code.iter().peekable();
        self.spans
            .iter()
            .map(|&(len, hl)| {
                let mut style = base.clone().highlight(hl);
                if hl.font_weight.is_some() && base.font_weight >= FontWeight::SEMIBOLD {
                    style.font_weight = FontWeight::BOLD;
                }
                if hl.underline.is_some() {
                    style.color = tone(LINK).into();
                }
                if code.next_if(|r| r.start == start).is_some() {
                    style.font_family = mono.clone();
                }
                start += len;
                style.to_run(len)
            })
            .collect()
    }

    fn copy(&self, range: Range<usize>) -> String {
        let mut result = String::new();
        let mut at = range.start;
        for span in &self.code {
            for pad in [span.start, span.end - '\u{a0}'.len_utf8()] {
                if range.contains(&pad) {
                    result.push_str(&self.text[at..pad]);
                    at = pad + '\u{a0}'.len_utf8();
                }
            }
        }
        result.push_str(&self.text[at..range.end]);
        result
    }
}

struct State {
    prose: Arc<Prose>,
    focus: FocusHandle,
    anchor: usize,
    end: usize,
}

pub(super) type Content = Result<Arc<Prose>, SharedString>;

pub(super) fn content(prose: Option<Prose>, source: &str, origin: Origin) -> Content {
    prose.map(Arc::new).ok_or_else(|| {
        if origin == Origin::Chat {
            project::Message::display_fragment(source).into()
        } else {
            source.to_owned().into()
        }
    })
}

pub(super) fn render(source: &str, preview: Option<Preview>, w: &mut Window, cx: &mut App) -> Div {
    let origin = origin(&preview);
    let parse = || {
        let parsed = content(Prose::parse(source, origin), source, origin);
        (source.to_owned(), parsed)
    };
    let cache = w.use_keyed_state(("inline", (origin == Origin::Chat) as usize), cx, |_, _| {
        parse()
    });
    if cache.read(cx).0 != source {
        cache.update(cx, |v, _| *v = parse());
    }
    render_content(cache.read(cx).1.clone(), preview, w, cx)
}

pub(super) fn render_content(
    content: Content,
    preview: Option<Preview>,
    w: &mut Window,
    cx: &mut App,
) -> Div {
    let origin = origin(&preview);
    match content {
        Ok(prose) => {
            let init = |cx: &App| State {
                prose: prose.clone(),
                focus: cx.focus_handle(),
                anchor: 0,
                end: 0,
            };
            let state = w.use_keyed_state("selection", cx, |_, cx| init(cx));
            if !Arc::ptr_eq(&state.read(cx).prose, &prose) {
                state.update(cx, |v, cx| *v = init(cx));
            }
            div().w_full().child(Paragraph {
                prose,
                state,
                preview,
            })
        }
        Err(text) => {
            let len = text.len();
            div()
                .relative()
                .w_full()
                .when_some(preview, |d, view| view.atomic(d, len))
                .child(
                    TextView::markdown("prose", text, w, cx)
                        .style(TextViewStyle::default().paragraph_gap(rems(0.85)))
                        .h_auto()
                        .selectable(origin == Origin::Chat),
                )
        }
    }
    .when(origin == Origin::Editor && !wrap_preview(cx), |content| {
        div().w_full().child(
            div()
                .id("prose-scroll")
                .w_full()
                .flex()
                .overflow_x_scroll()
                .whitespace_nowrap()
                .child(content.w_auto().min_w_full().flex_none()),
        )
    })
}

#[derive(IntoElement)]
struct Paragraph {
    prose: Arc<Prose>,
    state: Entity<State>,
    preview: Option<Preview>,
}

impl RenderOnce for Paragraph {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            prose,
            state,
            preview,
        } = self;
        let base = w.text_style();
        let mono = Theme::global(cx).mono_font_family.clone();
        let runs = prose.runs(&base, &mono);
        let text = StyledText::new(prose.text.clone()).with_runs(runs);
        let layout = text.layout().clone();
        let mut text = InteractiveText::new("text", text);
        if !prose.links.is_empty() {
            let (ranges, urls): (Vec<_>, Vec<_>) = prose.links.iter().cloned().unzip();
            let selection = state.clone();
            let dragged = preview.as_ref().map(|p| p.dragged.clone());
            text = text.on_click(ranges, move |ix, _, cx| {
                let s = selection.read(cx);
                if s.anchor != s.end || dragged.as_ref().is_some_and(|d| d.get()) {
                    return;
                }
                cx.stop_propagation();
                cx.open_url(&urls[ix]);
            });
        }
        let current = state.read(cx);
        let focus = current.focus.clone();
        let selection = current.anchor.min(current.end)..current.anchor.max(current.end);
        let selected = if let Some(view) = &preview {
            let range = view.range(prose.text.len());
            (!range.is_empty()).then_some(range)
        } else {
            (!selection.is_empty() && focus.is_focused(w)).then_some(selection.clone())
        };
        let background = (!prose.code.is_empty() || selected.is_some())
            .then(|| paint::background(layout.clone(), prose.clone(), selected));
        div()
            .id("paragraph")
            .debug_selector(|| "prose".into())
            .relative()
            .when_some(preview.clone(), |d, view| {
                d.child(source::register(view, layout.clone(), prose.clone()))
            })
            .children(background)
            .child(text)
            .when(preview.is_none(), |d| {
                let down = state.clone();
                let first = layout.clone();
                d.key_context("TextView")
                    .track_focus(&focus)
                    .cursor_text()
                    .on_mouse_down(MouseButton::Left, move |ev, w, cx| {
                        w.focus(&focus);
                        let i = first.index_for_position(ev.position).unwrap_or_else(|i| i);
                        down.update(cx, |s, cx| {
                            s.anchor = i;
                            s.end = i;
                            cx.notify();
                        });
                    })
                    .on_mouse_move(move |ev, w, cx| {
                        if ev.dragging()
                            && state.read(cx).focus.is_focused(w)
                            && ev.pressed_button == Some(MouseButton::Left)
                        {
                            let end = layout.index_for_position(ev.position).unwrap_or_else(|i| i);
                            state.update(cx, |s, cx| {
                                s.end = end;
                                cx.notify();
                            });
                        }
                    })
                    .on_action(move |_: &gpui_component::input::Copy, _, cx| {
                        if !selection.is_empty() {
                            cx.write_to_clipboard(ClipboardItem::new_string(
                                prose.copy(selection.clone()),
                            ));
                        }
                    })
            })
    }
}

#[cfg(test)]
mod tests;
