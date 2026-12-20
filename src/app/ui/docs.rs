use super::*;
use gpui_component::{
    input::{HoverProvider, Rope},
    text::{TextView, TextViewStyle},
};
use lsp_types::{Hover, HoverContents, MarkedString};
use std::cell::Cell;

fn markdown(hover: Hover) -> String {
    fn marked(value: MarkedString) -> String {
        match value {
            MarkedString::String(s) => s,
            MarkedString::LanguageString(s) => format!("```{}\n{}\n```", s.language, s.value),
        }
    }
    match hover.contents {
        HoverContents::Markup(m) => m.value,
        HoverContents::Scalar(s) => marked(s),
        HoverContents::Array(items) => items
            .into_iter()
            .map(marked)
            .collect::<Vec<_>>()
            .join("\n\n"),
    }
}

#[derive(Default)]
pub(crate) struct Documentation {
    version: Rc<Cell<u64>>,
    card: Option<Card>,
}
struct Card {
    body: SharedString,
    path: PathBuf,
    origin: Point<Pixels>,
    pinned: bool,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    scroll: ScrollHandle,
}

impl Documentation {
    pub fn provider(
        &self,
        document: Rc<language::Document>,
        path: PathBuf,
        owner: WeakEntity<Ide>,
    ) -> Rc<dyn HoverProvider> {
        Rc::new(Provider {
            document,
            path,
            owner,
            version: self.version.clone(),
        })
    }

    pub fn dismiss(&mut self, cx: &mut Cx) -> bool {
        self.version.set(self.version.get().wrapping_add(1));
        if self.card.take().is_some() {
            cx.notify();
            return true;
        }
        false
    }

    pub fn moved(&mut self, position: Point<Pixels>, cx: &mut Cx) {
        let Some(card) = &self.card else { return };
        let delta = position - card.origin;
        if !card.pinned
            && !card.bounds.get().dilate(px(5.)).contains(&position)
            && (delta.x.abs() > px(28.) || delta.y.abs() > px(19.))
        {
            self.dismiss(cx);
        }
    }

    pub fn key(&mut self, key: &Keystroke, cx: &mut Cx) -> bool {
        if let Some(card) = &mut self.card
            && actions::SHORTCUTS.iter().any(|s| {
                s.action == A::Documentation
                    && cx.global::<Preferences>().key(s) == actions::chord(key)
            })
        {
            if card.pinned {
                self.dismiss(cx);
            } else {
                card.pinned = true;
                cx.notify();
            }
            return true;
        }
        if let Some(card) = &self.card
            && card.pinned
            && !key.modifiers.modified()
        {
            let dy = match key.key.as_str() {
                "down" => -22.,
                "up" => 22.,
                "pagedown" => -210.,
                "pageup" => 210.,
                _ => 0.,
            };
            if dy != 0. {
                card.scroll
                    .set_offset(card.scroll.offset() + point(px(0.), px(dy)));
                cx.notify();
                return true;
            }
        }
        self.dismiss(cx) && key.key == "escape"
    }

    pub(super) fn view(
        &self,
        window: &mut Window,
        cx: &mut Cx,
    ) -> Option<impl IntoElement + use<>> {
        let card = self.card.as_ref()?;
        let up = card.origin.y > window.viewport_size().height / 2.;
        let pos = card.origin + point(px(-12.), px(if up { -16. } else { 16. }));
        let body = TextView::markdown("doc-body", card.body.clone(), window, cx)
            .style(
                TextViewStyle::default()
                    .paragraph_gap(rems(0.65))
                    .heading_font_size(|_, _| px(16.))
                    .code_block(
                        StyleRefinement::default()
                            .rounded(px(7.))
                            .bg(tone(EDITOR))
                            .p(px(10.))
                            .font_family(Theme::global(cx).mono_font_family.clone())
                            .text_size(px(14.))
                            .line_height(px(22.)),
                    ),
            )
            .selectable(true);
        let bounds = card.bounds.clone();
        let popup = col()
            .w(px(518.))
            .rounded(px(12.))
            .bg(tone(MENU))
            .shadow_lg()
            .border_1()
            .border_color(tone(EDGE))
            .occlude()
            .child(
                canvas(move |b, _, _| bounds.set(b), |_, _, _, _| {})
                    .absolute()
                    .inset_0(),
            )
            .child(
                row()
                    .px(px(14.))
                    .h(px(38.))
                    .gap(px(8.))
                    .flex_none()
                    .border_b_1()
                    .border_color(tone(EDGE))
                    .child(file_icon(&card.path))
                    .child(heading("Documentation"))
                    .child(spacer())
                    .map(|d| {
                        let key = if card.pinned {
                            "esc".into()
                        } else {
                            hint(&A::Documentation, cx)
                        };
                        d.when(!key.is_empty(), |d| d.child(keycap(key)))
                    }),
            )
            .child(
                div()
                    .id("doc-scroll")
                    .max_h(px(
                        (f32::from(window.viewport_size().height) * 0.43 - 38.).min(370.)
                    ))
                    .overflow_y_scroll()
                    .track_scroll(&card.scroll)
                    .px(px(15.))
                    .py(px(12.))
                    .whitespace_normal()
                    .text_size(px(14.))
                    .line_height(px(22.))
                    .text_color(tone(INK))
                    .child(body),
            )
            .on_mouse_down_out(cx.listener(|v, _, _, cx| {
                v.editor.docs.dismiss(cx);
            }));
        Some(
            anchored()
                .anchor(if up {
                    Corner::BottomLeft
                } else {
                    Corner::TopLeft
                })
                .position(pos)
                .snap_to_window_with_margin(px(10.))
                .child(appear(cx, "docs", popup)),
        )
    }
}

// InputState supplies exact text offsets, including horizontal scroll, folding
// and Unicode. Return None to suppress its fixed-size built-in hover view.
struct Provider {
    document: Rc<language::Document>,
    path: PathBuf,
    owner: WeakEntity<Ide>,
    version: Rc<Cell<u64>>,
}
impl HoverProvider for Provider {
    fn hover(
        &self,
        text: &Rope,
        offset: usize,
        w: &mut Window,
        cx: &mut App,
    ) -> Task<anyhow::Result<Option<Hover>>> {
        let origin = w.mouse_position();
        let weak = self.owner.clone();
        let path = self.path.clone();
        let version = self.version.clone();
        let stamp = version.get();
        let params = self.document.hover_params(text, offset);
        let doc = self.document.clone();
        w.spawn(cx, async move |cx| {
            Timer::after(Duration::from_millis(220)).await;
            if version.get() != stamp {
                return Ok(None);
            }
            let result = doc.documentation(params).await?;
            let _ = weak.update_in(cx, |v, w, cx| {
                if w.mouse_position() == origin
                    && !v.editor.docs.card.as_ref().is_some_and(|c| c.pinned)
                {
                    v.show_docs(path, stamp, origin, false, result, cx);
                }
            });
            Ok(None)
        })
    }
}
impl Ide {
    fn show_docs(
        &mut self,
        path: PathBuf,
        stamp: u64,
        origin: Point<Pixels>,
        pinned: bool,
        result: Option<Hover>,
        cx: &mut Cx,
    ) {
        if self.editor.docs.version.get() != stamp
            || self.page != Page::File(path.clone())
            || self.picker.mode.is_some()
            || self.data.form.is_some()
            || self.vcs.menu.is_some()
            || self.dialog.is_some()
            || self.options.open
        {
            return;
        }
        let text = result.map(markdown).unwrap_or_default();
        if text.trim().is_empty() {
            if pinned {
                self.status = "No documentation at the cursor".into();
            }
        } else {
            self.editor.docs.card = Some(Card {
                path,
                origin,
                pinned,
                body: text.into(),
                bounds: Default::default(),
                scroll: ScrollHandle::new(),
            });
        }
        cx.notify();
    }
    pub(crate) fn documentation(&mut self, cx: &mut Cx) {
        let Page::File(path) = &self.page else { return };
        let b = &self.editor.buffers[path];
        let Some(doc) = &b.doc else {
            self.status = "Documentation is unavailable for this file".into();
            return;
        };
        let input = b.input.read(cx);
        let request = doc.documentation(doc.hover_params(input.text(), input.cursor()));
        let path = path.clone();
        let origin = self.editor.origin + point(px(56.), px(10.));
        let stamp = self.editor.docs.version.get();
        cx.spawn(async move |weak, cx| {
            let result = request.await;
            let _ = weak.update(cx, |v, cx| {
                v.show_docs(path, stamp, origin, true, result.ok().flatten(), cx)
            });
        })
        .detach();
    }
}
