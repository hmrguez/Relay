use super::*;
impl Ide {
    pub(super) fn shortcuts(&self, cx: &Cx) -> Div {
        let o = &self.options;
        let q = o.search.read(cx).value().trim().to_lowercase();
        let exact = q.strip_prefix('"').and_then(|s| s.strip_suffix('"'));
        let mut list = col().id("bindings").flex_1().gap(px(10.)).pr(px(12.));
        let mut last = "";
        let mut items = group();
        let commands = SHORTCUTS
            .iter()
            .map(|s| (s.group, s.label(&o.draft), s.default, o.draft.key(s)));
        let runs = self.configurations().map(|c| {
            let group = if c.script() {
                "Run package scripts · This project"
            } else {
                "Run configurations · This project"
            };
            let value = o.run_keys.get(&c.id).map_or("", String::as_str);
            (group, Some(c.name.as_str()), "", value)
        });
        for (i, (section, label, default, value)) in commands.chain(runs).enumerate() {
            let Some(label) = label else { continue };
            let name = display(value);
            let matches = match exact {
                Some(target) => label.to_lowercase() == target,
                None => format!("{label} {section} {name} {value}")
                    .to_lowercase()
                    .contains(&q),
            };
            if !matches {
                continue;
            }
            if last != section {
                if !last.is_empty() {
                    list = list.child(items);
                    items = group()
                }
                last = section;
                list = list.child(heading(last).mt(px(12.)).ml(px(6.)).flex_none());
            } else {
                items = items.child(rule(15.))
            }
            let editing = o.recording == Some(i);
            items = items.child(
                row()
                    .px(px(15.))
                    .h(px(44.))
                    .gap(px(8.))
                    .child(div().min_w_0().truncate().child(label.to_owned()))
                    .child(spacer())
                    .when(
                        i >= SHORTCUTS.len() && o.draft.check_key(None, value).is_err(),
                        |d| d.child(dim("In use").text_color(tone(WARNING))),
                    )
                    .when(value != default, |d| {
                        d.child(
                            control(("restore", i), cx, move |v, w, _| {
                                w.focus(&v.options.key_targets[2 * i].focus);
                                v.set_key(i, default.into())
                            })
                            .map(|d| o.key_targets[2 * i + 1].track(d))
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
                        .when(editing, |d| d.debug_selector(|| "recording-key".into()))
                        .map(|d| o.key_targets[2 * i].track(d))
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
                    ),
            );
        }
        if last.is_empty() {
            list = list.child(dim("No matching shortcuts").mt(px(14.)))
        } else {
            list = list.child(items)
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
            .child(scrolling(list, &o.key_scroll).mr(px(-12.)))
    }
}
