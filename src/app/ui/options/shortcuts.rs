use super::*;
impl Ide {
    pub(super) fn shortcuts(&self, cx: &Cx) -> Div {
        let o = &self.options;
        use preferences::BindingRow::*;
        let count = self.bindings(cx).rows.len();
        let mut list = col().relative().flex_1().pr(px(12.)).mr(px(-12.));
        if count == 0 {
            list = list.child(dim("No matching shortcuts").mt(px(14.)));
        } else {
            let rows = virtual_rows("bindings", count, cx, move |v, pos, cx| {
                let rows = &v.bindings(cx).rows;
                let i = match rows[pos] {
                    Header(label) => {
                        return row()
                            .w_full()
                            .h(px(45.))
                            .pl(px(6.))
                            .pt(px(6.))
                            .child(heading(label));
                    }
                    Command(i) => i,
                };
                let first = matches!(rows[pos - 1], Header(_));
                let last = !matches!(rows.get(pos + 1), Some(Command(_)));
                let o = &v.options;
                let (_, label, default, value) = v.binding(i);
                let name = display(value);
                let editing = o.recording == Some(i);
                row()
                    .px(px(15.))
                    .w_full()
                    .h(px(45.))
                    .bg(tone(MENU))
                    .border_x_1()
                    .border_t_1()
                    .border_color(tone(EDGE))
                    .when(first, |d| d.rounded_t(px(11.)))
                    .when(last, |d| d.rounded_b(px(11.)).border_b_1())
                    .gap(px(8.))
                    .child(div().min_w_0().truncate().child(label.to_owned()))
                    .child(spacer())
                    .when(
                        i >= SHORTCUTS.len() && o.draft.check_key(None, value).is_err(),
                        |d| d.child(dim("In use").text_color(tone(WARNING))),
                    )
                    .when(value != default, |d| {
                        d.child(
                            control(("restore", i), cx, move |v, w, cx| {
                                w.focus(v.options.key_focus(2 * i, cx));
                                v.set_key(i, default.into())
                            })
                            .track_focus(o.key_focus(2 * i + 1, cx))
                            .p(px(5.))
                            .child(icon("undo-2"))
                            .tooltip(|w, cx| Tooltip::new("Restore default").build(w, cx)),
                        )
                    })
                    .child(
                        control(("record", i), cx, move |v, _, _| {
                            v.options.message.clear();
                            v.options.recording = Some(i);
                        })
                        .track_focus(o.key_focus(2 * i, cx))
                        .debug_selector(|| {
                            if editing {
                                "recording-key".into()
                            } else {
                                format!("binding-{i}")
                            }
                        })
                        .flex_none()
                        .px(px(10.))
                        .h(px(27.))
                        .bg(tone(RAISED))
                        .border_1()
                        .border_color(tone(if editing { LINK } else { EDGE }))
                        .text_color(tone(if editing {
                            LINK
                        } else if name.is_empty() {
                            MUTED
                        } else {
                            INK
                        }))
                        .child(if editing {
                            "Press keys…".into()
                        } else if name.is_empty() {
                            "Add shortcut".into()
                        } else {
                            name
                        }),
                    )
            })
            .track_scroll(o.key_scroll.clone());
            list = list
                .child(rows)
                .child(Scrollbar::vertical(&o.key_scroll).scrollbar_show(ScrollbarShow::Always));
        }
        col()
            .flex_1()
            .gap(px(12.))
            .child(
                row()
                    .child(title("Keyboard shortcuts"))
                    .child(spacer())
                    .child(
                        control("reset-keys", cx, |v, _, _| {
                            v.options.draft.reset_keys();
                            v.options.bindings.take();
                            v.options.run_keys.clear();
                            v.options.recording = None;
                            v.options.message.clear()
                        })
                        .p(px(6.))
                        .child(dim("Reset all")),
                    ),
            )
            .child(div().text_color(tone(MUTED)).whitespace_normal().child(
                "Select a shortcut and press new keys. Delete clears it. Esc cancels recording.",
            ))
            .child(
                row()
                    .h(px(32.))
                    .flex_none()
                    .bg(tone(MENU))
                    .rounded(px(9.))
                    .px(px(10.))
                    .gap(px(8.))
                    .border_1()
                    .border_color(tone(EDGE))
                    .in_focus(|d| d.border_color(tone(LINK)))
                    .child(icon("search"))
                    .child(
                        div().flex_1().child(
                            Input::new(&o.search)
                                .appearance(false)
                                .p_0()
                                .bordered(false)
                                .text_size(px(13.)),
                        ),
                    ),
            )
            .child(list)
    }
}
