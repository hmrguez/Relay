use super::*;
impl Ide {
    pub(super) fn settings_sidebar(&self, width: f32, height: f32, cx: &Cx) -> Div {
        let o = &self.options;
        let sidebar = col()
            .w(px((width * 0.24).max(190.)))
            .flex_none()
            .h_full()
            .bg(tone(BG))
            .rounded_l(px(12.))
            .px(px(15.))
            .pt(px(if height < 560. { 25. } else { 40. }))
            .border_r_1()
            .border_color(tone(LINE))
            .child(
                row()
                    .flex_none()
                    .h(px(30.))
                    .rounded_full()
                    .bg(tone(MENU))
                    .border_1()
                    .border_color(tone(EDGE))
                    .gap(px(7.))
                    .px(px(10.))
                    .mb(px(16.))
                    .in_focus(|d| d.border_color(tone(LINK)))
                    // GPUI activates focused buttons on release. Move focus only
                    // then so Return cannot also toggle the matched setting.
                    .on_key_up(cx.listener(|v, e: &KeyUpEvent, w, cx| {
                        if actions::chord(&e.keystroke) == "enter"
                            && v.options.index.focus_handle(cx).is_focused(w)
                        {
                            v.first_setting(w, cx);
                            cx.stop_propagation();
                            cx.notify();
                        }
                    }))
                    .child(icon("search").size(px(14.)))
                    .child(
                        div().flex_1().child(
                            Input::new(&o.index)
                                .appearance(false)
                                .p_0()
                                .bordered(false)
                                .text_size(px(13.)),
                        ),
                    )
                    .when(!o.index.read(cx).value().is_empty(), |d| {
                        d.child(
                            control("clear-index", cx, |v, w, cx| {
                                v.options.index.update(cx, |f, cx| f.set_value("", w, cx));
                            })
                            .child(icon("close").size(px(13.))),
                        )
                    }),
            );
        let q = o.index.read(cx).value().trim().to_lowercase();
        let mut nav = col().id("options-index").flex_1().pb(px(12.));
        if q.is_empty() {
            for (i, &(section, label, n)) in Section::ALL.iter().enumerate() {
                if let Some(group) = match section {
                    Section::General => Some("Preferences"),
                    Section::Editor => Some("Editing"),
                    Section::Sessions => Some("Tools"),
                    _ => None,
                } {
                    nav = nav.child(
                        div()
                            .flex_none()
                            .child(group)
                            .text_color(tone(MUTED))
                            .text_size(px(12.))
                            .ml(px(10.))
                            .mt(px(if i == 0 { 0. } else { 17. }))
                            .mb(px(6.)),
                    );
                }
                nav = nav.child(
                    plain_control(label, cx, move |v, _, _| {
                        v.options.recording = None;
                        v.options.message.clear();
                        v.options.section = section;
                        v.options.page_scroll.scroll_to_item(0);
                    })
                    .map(|d| o.index_targets[i].track(d))
                    .debug_selector(move || format!("nav-{label}"))
                    .h(px(30.))
                    .flex_none()
                    .when(section != o.section, |d| d.hover(|h| h.bg(tone(HOVER))))
                    .px(px(10.))
                    .gap(px(9.))
                    .when(section == o.section, |d| d.bg(tone(SELECTED)))
                    .text_color(tone(if section == o.section { INK } else { MUTED }))
                    .child(icon(n))
                    .child(label)
                    .when(
                        SETTINGS
                            .iter()
                            .any(|s| s.section == section && s.modified(&o.draft)),
                        |d| {
                            d.child(spacer())
                                .child(div().size(px(5.)).rounded_full().bg(tone(LINK)))
                        },
                    ),
                );
                if o.section == Section::Appearance && section == Section::Appearance {
                    nav = nav.child(
                        div()
                            .text_size(px(12.))
                            .text_color(tone(MUTED))
                            .ml(px(10.))
                            .mt(px(8.))
                            .mb(px(8.))
                            .flex_none()
                            .child("Colors"),
                    );
                    for (i, (key, n)) in [
                        (ACCENT, "layout-dashboard"),
                        (EDITOR, "file"),
                        (KEYWORD, "code"),
                        (ADDED, "branch"),
                        (REACT, "folder"),
                        (TERM_BG, "square-terminal"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let selected = o.color.selected.group() == key.group();
                        nav = nav.child(
                            control(("color-section", i), cx, move |v, w, cx| {
                                v.options.color_scroll.scroll_to_item(0);
                                v.options.color.selected = key;
                                v.options.color.sync(w, cx);
                            })
                            .map(|d| o.index_targets[Section::ALL.len() + i].track(d))
                            .h(px(30.))
                            .flex_none()
                            .pl(px(22.))
                            .gap(px(7.))
                            .when(selected, |d| d.bg(tone(HOVER)))
                            .text_color(tone(if selected { INK } else { MUTED }))
                            .child(icon(n))
                            .child(key.group()),
                        )
                    }
                }
            }
        } else {
            let hits = search_index(&q, &o.draft);
            if hits.is_empty() {
                nav = nav.child(
                    div()
                        .child("No matching settings")
                        .text_color(tone(MUTED))
                        .whitespace_normal()
                        .ml(px(8.)),
                );
            }
            for (i, (label, target)) in hits.into_iter().enumerate() {
                let symbol = match target {
                    Target::Page(_) | Target::Setting(_) => icon("settings-2"),
                    Target::Color(k) => icon("palette").text_color(tone(k)),
                    Target::Key(_) => icon("keyboard"),
                };
                nav = nav.child(
                    control(("setting", i), cx, move |v, w, cx| {
                        v.select_setting(target, w, cx);
                    })
                    .map(|d| o.index_targets[i].track(d))
                    .debug_selector(move || format!("hit-{label}"))
                    .h(px(if matches!(target, Target::Setting(_)) {
                        43.
                    } else {
                        30.
                    }))
                    .flex_none()
                    .gap(px(8.))
                    .px(px(8.))
                    .child(symbol)
                    .child(
                        col()
                            .flex_1()
                            .child(div().truncate().child(label))
                            .map(|d| {
                                if let Target::Setting(i) = target {
                                    d.child(
                                        dim(SETTINGS[i].section.label())
                                            .text_size(px(11.))
                                            .line_height(px(14.)),
                                    )
                                } else {
                                    d
                                }
                            }),
                    )
                    .tooltip(move |w, cx| Tooltip::new(label).build(w, cx)),
                );
            }
        }
        sidebar.child(scrolling(nav, &o.index_scroll))
    }
}
