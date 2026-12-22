use super::*;
use ::markdown::{ParseOptions, mdast::Node, to_mdast};
use std::ops::Range;

mod paint;

// TextView's inline code highlight fills the line box. Keep the whole paragraph
// in one shaped text layout so a padded, rounded span can wrap with its prose.
#[derive(Default)]
struct Prose {
    text: String,
    spans: Vec<(usize, HighlightStyle)>,
    code: Vec<Range<usize>>,
    links: Vec<(Range<usize>, String)>,
}

impl Prose {
    fn parse(source: &str) -> Option<Self> {
        let Node::Root(root) = to_mdast(source, &ParseOptions::gfm()).ok()? else {
            return None;
        };
        let [Node::Paragraph(p)] = root.children.as_slice() else {
            return None;
        };
        let mut prose = Self::default();
        for node in &p.children {
            prose.push(node, HighlightStyle::default())?;
        }
        Some(prose)
    }

    fn push(&mut self, node: &Node, mut style: HighlightStyle) -> Option<()> {
        let start = self.text.len();
        match node {
            Node::Text(s) => self.text.push_str(&s.value.replace('\n', " ")),
            Node::Break(_) => self.text.push('\n'),
            Node::InlineCode(s) => {
                self.text.push('\u{a0}');
                self.text.push_str(&s.value.replace('\n', " "));
                self.text.push('\u{a0}');
                self.code.push(start..self.text.len());
            }
            Node::Strong(_) => style.font_weight = Some(FontWeight::SEMIBOLD),
            Node::Emphasis(_) => style.font_style = Some(FontStyle::Italic),
            Node::Delete(_) => {
                style.strikethrough = Some(StrikethroughStyle {
                    thickness: px(1.),
                    ..Default::default()
                })
            }
            Node::Link(link)
                if link.url.starts_with("https://") || link.url.starts_with("http://") =>
            {
                style.underline = Some(UnderlineStyle {
                    thickness: px(1.),
                    ..Default::default()
                });
            }
            _ => return None,
        }
        if let Some(children) = node.children() {
            for child in children {
                self.push(child, style)?;
            }
            if let Node::Link(link) = node {
                self.links.push((start..self.text.len(), link.url.clone()));
            }
        } else {
            self.spans.push((self.text.len() - start, style));
        }
        Some(())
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
        result.trim_start_matches('\u{200b}').to_owned()
    }
}

struct State {
    source: SharedString,
    parsed: Result<Rc<Prose>, SharedString>,
    focus: FocusHandle,
    anchor: usize,
    end: usize,
}

pub(super) fn render(source: &SharedString, origin: Origin, w: &mut Window, cx: &mut App) -> Div {
    let init = |cx: &App| State {
        source: source.clone(),
        parsed: Prose::parse(source).map(Rc::new).ok_or_else(|| {
            if origin == Origin::Chat {
                project::Message::display_fragment(source).into()
            } else {
                source.clone()
            }
        }),
        focus: cx.focus_handle(),
        anchor: 0,
        end: 0,
    };
    let state = w.use_keyed_state("inline", cx, |_, cx| init(cx));
    if state.read(cx).source != *source {
        state.update(cx, |v, cx| *v = init(cx));
    }
    match state.read(cx).parsed.clone() {
        Ok(prose) => div().w_full().child(Paragraph {
            prose,
            state,
            origin,
        }),
        Err(text) => div().w_full().child(
            TextView::markdown("prose", text, w, cx)
                .style(TextViewStyle::default().paragraph_gap(rems(0.85)))
                .h_auto()
                .selectable(origin == Origin::Chat),
        ),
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
    prose: Rc<Prose>,
    state: Entity<State>,
    origin: Origin,
}

impl RenderOnce for Paragraph {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            prose,
            state,
            origin,
        } = self;
        let base = w.text_style();
        let mono = Theme::global(cx).mono_font_family.clone();
        let mut start = 0;
        let mut code = prose.code.iter().peekable();
        let runs = prose
            .spans
            .iter()
            .map(|&(len, hl)| {
                let mut style = base.clone().highlight(hl);
                if hl.underline.is_some() {
                    style.color = tone(LINK).into();
                }
                if code.next_if(|r| r.start == start).is_some() {
                    style.font_family = mono.clone();
                }
                start += len;
                style.to_run(len)
            })
            .collect();
        let text = StyledText::new(prose.text.clone()).with_runs(runs);
        let layout = text.layout().clone();
        let mut text = InteractiveText::new("text", text);
        if !prose.links.is_empty() {
            let (ranges, urls): (Vec<_>, Vec<_>) = prose.links.iter().cloned().unzip();
            text = text.on_click(ranges, move |ix, _, cx| {
                cx.stop_propagation();
                cx.open_url(&urls[ix]);
            });
        }
        let current = state.read(cx);
        let focus = current.focus.clone();
        let selection = current.anchor.min(current.end)..current.anchor.max(current.end);
        let selected = (!selection.is_empty() && focus.is_focused(w)).then_some(selection.clone());
        let background = (!prose.code.is_empty() || selected.is_some())
            .then(|| paint::background(layout.clone(), prose.clone(), selected));
        div()
            .id("paragraph")
            .debug_selector(|| "prose".into())
            .relative()
            .children(background)
            .child(text)
            .when(origin == Origin::Chat, |d| {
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
