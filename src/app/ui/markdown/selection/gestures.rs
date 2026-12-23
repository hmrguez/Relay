use super::*;

impl Selection {
    pub(in crate::app) fn scroll_selection(&self, list: &ListState, w: &Window) -> bool {
        if self.press.get().is_none()
            || !self.dragged.get()
            || !self.focus.get().is_some_and(|f| f.is_focused(w))
        {
            return false;
        }
        let p = w.mouse_position();
        let viewport = list.viewport_bounds();
        let delta = (p.y - viewport.bottom() + px(12.)).max(px(0.))
            + (p.y - viewport.top() - px(12.)).min(px(0.));
        // A bottom-aligned transcript reports the end of the last row while pinned.
        let max = list.max_offset_for_scrollbar().height;
        let current = (-list.scroll_px_offset_for_scrollbar().y).min(max);
        let next = (current + delta.clamp(px(-24.), px(24.))).clamp(px(0.), max);
        if next != current {
            list.set_offset_from_scrollbar(point(px(0.), -next));
        }
        self.extend(p) || next != current
    }

    pub(in crate::app::ui) fn gestures<T: 'static>(
        self: &Rc<Self>,
        list: &ListState,
        cx: &Context<T>,
        copy: impl Fn(&T) -> Option<String> + 'static,
    ) -> Div {
        let selection = self.clone();
        let owner = cx.entity_id();
        let list = list.clone();
        let events = canvas(
            |_, _, _| (),
            move |_, _, w, _| {
                selection.regions.borrow_mut().clear();
                if selection.press.get().is_some() && selection.dragged.get() {
                    let scroll = selection.clone();
                    w.on_next_frame(move |w, cx| {
                        if scroll.scroll_selection(&list, w) {
                            cx.notify(owner);
                        }
                    });
                }
                let moving = selection.clone();
                w.on_mouse_event(move |ev: &MouseMoveEvent, phase, _, cx| {
                    if phase.capture()
                        && ev.pressed_button == Some(MouseButton::Left)
                        && moving.press.get().is_some()
                    {
                        moving.extend(ev.position);
                        cx.notify(owner);
                    }
                });
                w.on_mouse_event(move |ev: &MouseUpEvent, phase, _, cx| {
                    if phase.capture() && ev.button == MouseButton::Left {
                        if selection.extend(ev.position) {
                            cx.notify(owner);
                        }
                        selection.press.set(None);
                    }
                });
            },
        );
        let focus = self.focus.get_or_init(|| cx.focus_handle()).clone();
        div()
            .track_focus(&focus)
            .key_context("TextView")
            .on_action(
                cx.listener(move |v, _: &gpui_component::input::Copy, w, cx| {
                    if focus.is_focused(w)
                        && let Some(text) = copy(v)
                    {
                        cx.write_to_clipboard(ClipboardItem::new_string(text));
                    } else {
                        cx.propagate();
                    }
                }),
            )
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
