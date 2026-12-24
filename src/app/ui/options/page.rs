use super::*;

// Keep each heading and setting a direct scroll child so search can jump
// precisely to a row even when the help text wraps at smaller window sizes.
pub(super) fn rows(section: Section) -> Vec<Option<usize>> {
    let mut groups = Vec::new();
    let mut rows = Vec::new();
    for s in SETTINGS.iter().filter(|s| s.section == section) {
        if groups.contains(&s.group) {
            continue;
        }
        groups.push(s.group);
        rows.push(None);
        rows.extend(
            SETTINGS
                .iter()
                .enumerate()
                .filter(|(_, other)| other.section == section && other.group == s.group)
                .map(|(i, _)| Some(i)),
        );
    }
    rows
}

impl Ide {
    pub(super) fn settings_page(&self, section: Section, cx: &Cx) -> Div {
        let o = &self.options;
        let modified = SETTINGS
            .iter()
            .any(|s| s.section == section && s.enabled(&o.draft) && s.modified(&o.draft));
        let header = row()
            .flex_none()
            .h(px(32.))
            .mr(px(26.))
            .child(title(section.label()))
            .child(spacer())
            .when(modified, |d| {
                d.child(
                    control("reset-section", cx, move |v, w, _| {
                        for s in SETTINGS.iter().filter(|s| s.section == section) {
                            (s.set)(&mut v.options.draft, s.default);
                        }
                        w.focus(&v.options.focus);
                    })
                    .debug_selector(|| "reset-section".into())
                    .gap(px(5.))
                    .px(px(8.))
                    .h(px(26.))
                    .text_size(px(12.))
                    .text_color(tone(MUTED))
                    .child(icon("undo-2").size(px(13.)))
                    .child("Reset section"),
                )
            });
        let mut list = col()
            .id(("settings-page", section as usize))
            .flex_1()
            .pr(px(14.))
            .pb(px(4.));
        let entries = rows(section);
        for (pos, entry) in entries.iter().enumerate() {
            let Some(i) = *entry else {
                let label = SETTINGS[entries[pos + 1].unwrap()].group;
                list = list.child(
                    heading(label)
                        .flex_none()
                        .mt(px(if pos == 0 { 4. } else { 22. }))
                        .mb(px(8.))
                        .pl(px(2.)),
                );
                continue;
            };
            let first = entries[pos - 1].is_none();
            let last = entries.get(pos + 1).is_none_or(Option::is_none);
            let s = &SETTINGS[i];
            let enabled = s.enabled(&o.draft);
            let value = (s.get)(&o.draft);
            let item = if !s.choices.is_empty() {
                let segments = s.choices.iter().enumerate().map(|(index, &label)| {
                    let selected = value as usize == index;
                    plain_control(("choice-setting", 3 * i + index), cx, move |v, _, _| {
                        (s.set)(&mut v.options.draft, index as u16)
                    })
                    .map(|d| o.page_targets[3 * i + index].track(d))
                    .debug_selector(move || format!("setting-{}-{label}", s.label))
                    .flex_1()
                    .h(px(28.))
                    .justify_center()
                    .when(selected, |d| {
                        d.bg(tone(SELECTED)).font_weight(FontWeight::MEDIUM)
                    })
                    .when(!selected, |d| {
                        d.text_color(tone(MUTED)).hover(|d| d.bg(tone(HOVER)))
                    })
                    .child(label)
                });
                col()
                    .px(px(20.))
                    .py(px(14.))
                    .gap(px(10.))
                    .child(description(s.label, s.help).flex_none())
                    .child(
                        row()
                            .bg(tone(RAISED))
                            .border_1()
                            .border_color(tone(EDGE))
                            .rounded(px(9.))
                            .p(px(2.))
                            .children(segments),
                    )
                    .into_any_element()
            } else if s.values.is_empty() {
                toggle(s.label, value != 0, enabled, s.help, cx, move |p| {
                    (s.set)(p, 1 - value)
                })
                .when(enabled, |d| o.page_targets[3 * i].track(d))
                .debug_selector(move || format!("switch-{}", s.label))
                .into_any_element()
            } else {
                row()
                    .min_h(px(66.))
                    .px(px(20.))
                    .py(px(10.))
                    .gap(px(10.))
                    .child(description(s.label, s.help).flex_1())
                    .when(enabled && s.modified(&o.draft), |d| {
                        d.child(
                            control(("reset-setting", i), cx, move |v, w, _| {
                                (s.set)(&mut v.options.draft, s.default);
                                w.focus(&v.options.page_targets[3 * i].focus);
                            })
                            .map(|d| o.page_targets[3 * i + 2].track(d))
                            .p(px(5.))
                            .child(icon("undo-2").size(px(13.)))
                            .tooltip(move |w, cx| {
                                Tooltip::new(format!("Restore {}", s.display(s.default)))
                                    .build(w, cx)
                            }),
                        )
                    })
                    .child(self.stepper(i, s, value, cx))
                    .into_any_element()
            };
            list = list.child(
                col()
                    .flex_none()
                    .bg(tone(MENU))
                    .border_color(tone(EDGE))
                    .border_x_1()
                    .border_t_1()
                    .when(first, |d| d.rounded_t(px(11.)))
                    .when(last, |d| d.rounded_b(px(11.)).border_b_1())
                    .overflow_hidden()
                    .when(!enabled, |d| d.opacity(0.52))
                    .child(item),
            );
        }
        let note = match section {
            Section::Layout | Section::Sessions => {
                Some("Saved pane sizes take priority. Double-click a divider to use its default.")
            }
            Section::Saving => Some("Save All and closing the window still save pending edits."),
            _ => None,
        };
        col()
            .flex_1()
            .gap(px(12.))
            .child(header)
            .when_some(note, |d, text| {
                d.child(
                    div()
                        .flex_none()
                        .whitespace_normal()
                        .text_color(tone(MUTED))
                        .child(text),
                )
            })
            .child(scrolling(list, &o.page_scroll).mr(px(-14.)))
    }

    fn stepper(&self, i: usize, s: &'static Setting, value: u16, cx: &Cx) -> Div {
        let at = s.values.iter().position(|&n| n == value).unwrap();
        let step = |up: bool| {
            let next = if up {
                (at + 1).min(s.values.len() - 1)
            } else {
                at.saturating_sub(1)
            };
            let icon_name = if up { "plus" } else { "minus" };
            let index = 3 * i + up as usize;
            let button = if s.enabled(&self.options.draft) {
                control(("step", index), cx, move |v, _, _| {
                    (s.set)(&mut v.options.draft, s.values[next])
                })
                .on_key_down(cx.listener(move |v, e: &KeyDownEvent, w, cx| {
                    let next = match e.keystroke.key.as_str() {
                        "left" | "down" => at.saturating_sub(1),
                        "right" | "up" => (at + 1).min(s.values.len() - 1),
                        _ => return,
                    };
                    (s.set)(&mut v.options.draft, s.values[next]);
                    w.prevent_default();
                    cx.stop_propagation();
                    cx.notify();
                }))
                .map(|d| self.options.page_targets[index].track(d))
                .tooltip(move |w, cx| {
                    Tooltip::new(format!(
                        "{} {}",
                        if up { "Increase" } else { "Decrease" },
                        s.label
                    ))
                    .build(w, cx)
                })
            } else {
                row().id(("step", index))
            };
            button
                .debug_selector(move || format!("{icon_name}-{}", s.label))
                .size(px(26.))
                .justify_center()
                .when(next == at, |d| d.opacity(0.35).cursor_default())
                .child(icon(icon_name).size(px(13.)))
        };
        row()
            .flex_none()
            .rounded(px(7.))
            .bg(tone(RAISED))
            .border_1()
            .border_color(tone(EDGE))
            .child(step(false))
            .child(
                div()
                    .w(px(66.))
                    .text_size(px(12.))
                    .text_center()
                    .child(s.display(value)),
            )
            .child(step(true))
    }
}
