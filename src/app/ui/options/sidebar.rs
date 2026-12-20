use super::*;
impl Ide {
    pub(super) fn settings_sidebar(&self, width: f32, height: f32, cx: &Cx) -> Div {
        let o = &self.options;
        let sidebar = col()
            .w(px(width * 0.23))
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
            nav = nav.child(
                div()
                    .child("Preferences")
                    .text_color(tone(MUTED))
                    .text_size(px(12.))
                    .ml(px(10.))
                    .mb(px(8.)),
            );
            for (section, label, n) in [
                (Section::General, "General", "settings-2"),
                (Section::Appearance, "Appearance", "palette"),
                (Section::Languages, "Languages", "book-open"),
                (Section::Keys, "Shortcuts", "keyboard"),
            ] {
                nav = nav.child(
                    plain_control(label, cx, move |v, _, _| {
                        v.options.recording = None;
                        v.options.message.clear();
                        v.options.section = section;
                    })
                    .h(px(30.))
                    .when(section != o.section, |d| d.hover(|h| h.bg(tone(HOVER))))
                    .px(px(10.))
                    .gap(px(9.))
                    .when(section == o.section, |d| d.bg(tone(SELECTED)))
                    .text_color(tone(if section == o.section { INK } else { MUTED }))
                    .child(icon(n))
                    .child(label),
                )
            }
            if o.section == Section::Appearance {
                nav = nav.child(
                    div()
                        .text_size(px(12.))
                        .text_color(tone(MUTED))
                        .ml(px(10.))
                        .mt(px(24.))
                        .mb(px(8.))
                        .child("Colors"),
                );
                for (key, n) in [
                    (ACCENT, "layout-dashboard"),
                    (EDITOR, "file"),
                    (KEYWORD, "frame"),
                    (ADDED, "branch"),
                    (REACT, "folder"),
                    (TERM_BG, "square-terminal"),
                ] {
                    let selected = o.color.selected.group() == key.group();
                    nav = nav.child(
                        control(key.group(), cx, move |v, w, cx| {
                            v.options.color_scroll.scroll_to_item(0);
                            v.options.color.selected = key;
                            v.options.color.sync(w, cx);
                        })
                        .h(px(30.))
                        .px(px(10.))
                        .gap(px(9.))
                        .when(selected, |d| d.bg(tone(HOVER)))
                        .text_color(tone(if selected { INK } else { MUTED }))
                        .child(icon(n))
                        .child(key.group()),
                    )
                }
            }
        } else {
            let hits = search_index(&q);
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
                    Target::Page(_) => icon("settings-2"),
                    Target::Color(k) => icon("palette").text_color(tone(k)),
                    Target::Key(_) => icon("keyboard"),
                };
                nav = nav.child(
                    control(("setting", i), cx, move |v, w, cx| {
                        let opts = &mut v.options;
                        opts.recording = None;
                        opts.message.clear();
                        opts.index.update(cx, |f, cx| f.set_value("", w, cx));
                        opts.section = match target {
                            Target::Page(s) => s,
                            Target::Color(k) => {
                                opts.color.selected = k;
                                opts.color.sync(w, cx);
                                let row = palette::ALL
                                    .iter()
                                    .filter(|c| c.group() == k.group())
                                    .position(|c| *c == k)
                                    .unwrap_or_default();
                                opts.color_scroll.scroll_to_item(row);
                                opts.appearance_scroll.scroll_to_item(3);
                                Section::Appearance
                            }
                            Target::Key(name) => {
                                opts.search.update(cx, |f, cx| f.set_value(name, w, cx));
                                Section::Keys
                            }
                        };
                        w.focus(&opts.focus);
                    })
                    .map(|d| o.index_targets[i].track(d))
                    .h(px(30.))
                    .flex_none()
                    .gap(px(8.))
                    .px(px(8.))
                    .child(symbol)
                    .child(div().truncate().child(label))
                    .tooltip(move |w, cx| Tooltip::new(label).build(w, cx)),
                );
            }
        }
        sidebar.child(scrolling(nav, &o.index_scroll))
    }
}
