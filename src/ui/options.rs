use super::*;
use gpui_component::scroll::{Scrollbar, ScrollbarShow};

pub(super) fn scrolling(list: Stateful<Div>, handle: &ScrollHandle) -> Div {
    col()
        .relative()
        .flex_1()
        .child(list.track_scroll(handle).overflow_y_scroll())
        .child(Scrollbar::vertical(handle).scrollbar_show(ScrollbarShow::Always))
}

#[derive(Clone, Copy)]
enum Target {
    Page(Section),
    Color(Token),
    Key(&'static str),
}

pub(crate) fn search_index_len() -> usize {
    search_index("").len()
}
fn search_index(query: &str) -> Vec<(&'static str, Target)> {
    let names = [
        ("General", Section::General),
        ("Terminal on startup", Section::General),
        ("Double Shift", Section::General),
        ("Reduce motion", Section::General),
        ("Appearance", Section::Appearance),
        ("Code font", Section::Appearance),
        ("Keyboard shortcuts", Section::Keys),
    ];
    let matches = |s: &str| s.to_lowercase().contains(query);
    names
        .into_iter()
        .filter(|(name, _)| matches(name))
        .map(|(name, section)| (name, Target::Page(section)))
        .chain(
            palette::ALL
                .iter()
                .copied()
                .filter(|k| matches(k.name()) || matches(k.group()))
                .map(|k| (k.name(), Target::Color(k))),
        )
        .chain(
            SHORTCUTS
                .iter()
                .filter(|s| matches(s.name) || matches(s.group))
                .map(|s| (s.name, Target::Key(s.name))),
        )
        .collect()
}

use actions::{SHORTCUTS, display};
use preferences::Section;

pub(super) fn control(
    id: impl Into<ElementId>,
    cx: &Cx,
    action: impl Fn(&mut Ide, &mut Window, &mut Cx) + 'static,
) -> Stateful<Div> {
    keyboard_control(row().id(id))
        .cursor_pointer()
        .rounded(px(7.))
        .hover(|d| d.bg(tone(SELECTED)))
        .active(|d| d.opacity(0.7))
        .on_click(cx.listener(move |v, _, w, cx| {
            cx.stop_propagation();
            action(v, w, cx);
            cx.notify()
        }))
}
fn group() -> Div {
    col()
        .flex_none()
        .overflow_hidden()
        .rounded(px(11.))
        .border_1()
        .border_color(tone(EDGE))
        .bg(tone(MENU))
}
pub(super) fn title(label: &'static str) -> Div {
    heading(label)
        .text_size(px(23.))
        .line_height(px(32.))
        .font_weight(FontWeight::MEDIUM)
}
fn toggle(
    id: &'static str,
    on: bool,
    help: &'static str,
    cx: &Cx,
    change: fn(&mut Preferences),
) -> Stateful<Div> {
    control(id, cx, move |v, _, _| change(&mut v.options.draft))
        .min_h(px(66.))
        .rounded_none()
        .gap(px(14.))
        .px(px(20.))
        .py(px(10.))
        .child(
            col()
                .flex_1()
                .gap(px(2.))
                .child(div().font_weight(FontWeight::MEDIUM).child(id))
                .child(
                    div()
                        .text_size(px(12.))
                        .whitespace_normal()
                        .text_color(tone(MUTED))
                        .child(help),
                ),
        )
        .child(
            row()
                .w(px(30.))
                .h(px(20.))
                .flex_none()
                .px(px(3.))
                .rounded_full()
                .bg(tone(if on { ACCENT } else { MUTED }))
                .when(on, |d| d.justify_end())
                .child(div().size(px(14.)).rounded_full().bg(tone(ON_ACCENT))),
        )
}
fn rule() -> Div {
    div().mx(px(15.)).h(px(1.)).bg(tone(EDGE)).flex_none()
}

impl Ide {
    fn general(&self, cx: &Cx) -> Div {
        let d = &self.options.draft;
        col().flex_1().gap(px(26.)).child(title("General")).child(
            group()
                .child(toggle(
                    "Terminal on startup",
                    d.open_shell,
                    "Start a local shell when opening a project.",
                    cx,
                    |p| p.open_shell ^= true,
                ))
                .child(rule())
                .child(toggle(
                    "Double Shift",
                    !d.disable_double_shift,
                    "Press Shift twice to search for a file.",
                    cx,
                    |p| p.disable_double_shift ^= true,
                ))
                .child(rule())
                .child(toggle(
                    "Reduce motion",
                    d.reduce_motion,
                    "Skip animations for panels, menus and folders.",
                    cx,
                    |p| p.reduce_motion ^= true,
                )),
        )
    }
    fn shortcuts(&self, cx: &Cx) -> Div {
        let o = &self.options;
        let q = o.search.read(cx).value().trim().to_lowercase();
        let mut list = col().id("bindings").flex_1().gap(px(10.)).pr(px(12.));
        let mut last = "";
        let mut items = group();
        for (i, s) in SHORTCUTS.iter().enumerate() {
            let value = o.draft.key(s);
            let name = display(value);
            if !format!("{} {} {} {}", s.name, s.group, name, value)
                .to_lowercase()
                .contains(&q)
            {
                continue;
            }
            if last != s.group {
                if !last.is_empty() {
                    list = list.child(items);
                    items = group()
                }
                last = s.group;
                list = list.child(heading(last).mt(px(12.)).ml(px(6.)).flex_none());
            } else {
                items = items.child(rule())
            }
            let editing = o.recording == Some(i);
            items = items.child(
                row()
                    .px(px(15.))
                    .h(px(44.))
                    .gap(px(8.))
                    .child(div().truncate().child(s.name))
                    .child(spacer())
                    .when(value != s.default, |d| {
                        d.child(
                            control(("restore", i), cx, move |v, w, _| {
                                w.focus(&v.options.key_targets[2 * i].focus);
                                v.options.set_key(i, s.default.into())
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
                        .map(|d| o.key_targets[2 * i].track(d))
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
            .child(scrolling(list, &o.key_scroll))
    }
    pub(super) fn options_view(&self, w: &Window, cx: &Cx) -> Div {
        let o = &self.options;
        let width = (f32::from(w.viewport_size().width) - 44.).min(1020.);
        let height = (f32::from(w.viewport_size().height) - 68.).min(802.);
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
                (Section::Keys, "Shortcuts", "keyboard"),
            ] {
                nav = nav.child(
                    control(label, cx, move |v, _, _| {
                        v.options.recording = None;
                        v.options.message.clear();
                        v.options.section = section;
                    })
                    .h(px(30.))
                    .px(px(10.))
                    .gap(px(9.))
                    .when(section == o.section, |d| d.bg(tone(HOVER)))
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
        let nav = sidebar.child(scrolling(nav, &o.index_scroll));
        let content = match o.section {
            Section::Appearance => self.appearance(height, cx),
            Section::General => self.general(cx),
            Section::Keys => self.shortcuts(cx),
        };
        let body = col()
            .h_full()
            .flex_1()
            .px(px(if width > 900. { 54. } else { 25. }))
            .pt(px(if height < 790. { 32. } else { 48. }))
            .child(content)
            .child(
                row()
                    .h(px(if height < 670. { 54. } else { 68. }))
                    .flex_none()
                    .gap(px(9.))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(12.))
                            .whitespace_normal()
                            .text_color(tone(WARNING))
                            .child(if o.section == Section::Appearance && !o.color.valid(cx) {
                                "Enter a six-digit hex color.".into()
                            } else {
                                o.message.clone()
                            }),
                    )
                    .child(
                        control("discard", cx, |v, w, cx| v.options_close(false, w, cx))
                            .h(px(30.))
                            .px(px(12.))
                            .child("Cancel"),
                    )
                    .child(
                        control("apply", cx, |v, w, cx| v.options_close(true, w, cx))
                            .h(px(30.))
                            .px(px(14.))
                            .bg(tone(ACCENT))
                            .text_color(tone(ON_ACCENT))
                            .child("Save changes"),
                    ),
            );
        let dialog = row()
            .relative()
            .tab_group()
            .track_focus(&o.focus)
            .w(px(width))
            .h(px(height))
            .rounded(px(13.))
            .border_1()
            .border_color(tone(EDGE))
            .bg(tone(RAISED))
            .overflow_hidden()
            .shadow_lg()
            .child(nav)
            .child(body)
            .child(
                control("close-settings", cx, |v, w, cx| {
                    v.options_close(false, w, cx)
                })
                .track_focus(&o.close_focus)
                .absolute()
                .top(px(12.))
                .right(px(12.))
                .p(px(6.))
                .child(icon("close")),
            );
        backdrop().child(appear(cx, "preferences", dialog))
    }
}

#[cfg(test)]
mod tests {
    use super::search_index;
    #[test]
    fn search_includes_individual_colors_commands_and_options() {
        for (query, label) in [
            ("keyw", "Keywords"),
            ("syntax", "Functions"),
            ("motion", "Reduce motion"),
            ("sql", "Run SQL query"),
        ] {
            assert!(search_index(query).iter().any(|(name, _)| *name == label));
        }
    }
}
