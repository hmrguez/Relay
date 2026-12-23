use super::*;

impl Markdown {
    pub(in super::super) fn scroll_selection(&mut self, w: &Window, cx: &mut ContextMd) {
        if self.selection.press.is_none()
            || !self.selection.dragged.get()
            || !self.focus.is_focused(w)
        {
            return;
        }
        let p = w.mouse_position();
        let viewport = self.list.viewport_bounds();
        let delta = (p.y - viewport.bottom() + px(12.)).max(px(0.))
            + (p.y - viewport.top() - px(12.)).min(px(0.));
        let current = -self.list.scroll_px_offset_for_scrollbar().y;
        let max = self.list.max_offset_for_scrollbar().height;
        let next = (current + delta.clamp(px(-24.), px(24.))).clamp(px(0.), max);
        if next != current {
            self.list.scroll_by(next - current);
        }
        if self.selection.extend(p) || next != current {
            cx.notify();
        }
    }

    pub(in super::super) fn gestures(&self, cx: &ContextMd) -> Div {
        let regions = self.selection.regions.clone();
        let view = cx.weak_entity();
        let dragging = self.selection.press.is_some() && self.selection.dragged.get();
        let events = canvas(
            |_, _, _| (),
            move |_, _, w, _| {
                regions.borrow_mut().clear();
                if dragging {
                    let scroll = view.clone();
                    w.on_next_frame(move |w, cx| {
                        let _ = scroll.update(cx, |v, cx| v.scroll_selection(w, cx));
                    });
                }
                let moving = view.clone();
                w.on_mouse_event(move |ev: &MouseMoveEvent, phase, _, cx| {
                    if phase.capture() && ev.pressed_button == Some(MouseButton::Left) {
                        let _ = moving.update(cx, |v, cx| {
                            if v.selection.press.is_some() {
                                v.selection.extend(ev.position);
                                cx.notify();
                            }
                        });
                    }
                });
                w.on_mouse_event(move |ev: &MouseUpEvent, phase, _, cx| {
                    if phase.capture() && ev.button == MouseButton::Left {
                        let _ = view.update(cx, |v, cx| {
                            if v.selection.extend(ev.position) {
                                cx.notify();
                            }
                            v.selection.press = None;
                        });
                    }
                });
            },
        );
        div()
            .track_focus(&self.focus)
            .key_context("TextView")
            .on_action(cx.listener(|v, _: &gpui_component::input::Copy, w, cx| {
                if v.focus.is_focused(w)
                    && let Some(text) = v.selection.copy(&v.doc)
                {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                } else {
                    cx.propagate();
                }
            }))
            .child(events.absolute().inset_0())
    }
}

// TextView owns layout for complex Markdown (e.g. nested lists and images).
// Treat that content as a unit without replacing its rendered representation.
impl Preview {
    pub(in super::super) fn atomic(self, d: Div, len: usize) -> Div {
        d.when(!self.range(1).is_empty(), |d| d.bg(tone(SELECTION)))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, _, _| {
                        self.register(
                            bounds,
                            1,
                            move |p| {
                                let after = p.y > bounds.bottom()
                                    || (p.y >= bounds.top() && p.x >= bounds.center().x);
                                usize::from(after)
                            },
                            move |r| r.start.min(1) * len..r.end.min(1) * len,
                        );
                    },
                )
                .absolute()
                .inset_0(),
            )
    }
}
