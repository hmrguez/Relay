pub(in crate::app) mod appearance;
mod shortcuts;
mod sidebar;
mod view;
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
        ("Language servers (LSP)", Section::Languages),
        ("Keyboard shortcuts", Section::Keys),
    ];
    let matches = |s: &str| s.to_lowercase().contains(query);
    names
        .into_iter()
        .filter(|(name, _)| matches(name))
        .map(|(name, section)| (name, Target::Page(section)))
        .chain(
            language::SERVERS
                .iter()
                .copied()
                .filter(|(label, name)| matches(label) || matches(name))
                .map(|(label, _)| (label, Target::Page(Section::Languages))),
        )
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
    plain_control(id, cx, action)
        .hover(|d| d.bg(tone(HOVER)))
        .active(|d| d.opacity(0.8))
}
fn plain_control(
    id: impl Into<ElementId>,
    cx: &Cx,
    action: impl Fn(&mut Ide, &mut Window, &mut Cx) + 'static,
) -> Stateful<Div> {
    keyboard_control(row().id(id))
        .cursor_pointer()
        .rounded(px(7.))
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
    change: impl Fn(&mut Preferences) + 'static,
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
fn rule(inset: f32) -> Div {
    div().mx(px(inset)).h(px(1.)).bg(tone(EDGE)).flex_none()
}

impl Ide {
    fn languages(&self, cx: &Cx) -> Div {
        let mut rows = group();
        for (i, &(label, name)) in language::SERVERS.iter().enumerate() {
            if i > 0 {
                rows = rows.child(rule(20.));
            }
            let enabled = !self.options.draft.disabled_servers.contains(name);
            rows = rows.child(toggle(label, enabled, name, cx, move |p| {
                p.toggle_server(name)
            }));
        }
        col()
            .flex_1()
            .gap(px(18.))
            .child(col().gap(px(5.)).child(title("Language servers")).child(
                div().whitespace_normal().text_color(tone(MUTED)).child(
                    "Enable documentation, definitions and usages. Syntax highlighting stays on.",
                ),
            ))
            .child(rows)
    }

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
                .child(rule(20.))
                .child(toggle(
                    "Double Shift",
                    !d.disable_double_shift,
                    "Press Shift twice to search for a file.",
                    cx,
                    |p| p.disable_double_shift ^= true,
                ))
                .child(rule(20.))
                .child(toggle(
                    "Reduce motion",
                    d.reduce_motion,
                    "Skip animations for panels, menus and folders.",
                    cx,
                    |p| p.reduce_motion ^= true,
                )),
        )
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
            ("lsp", "Language servers (LSP)"),
            ("pyright", "Python"),
            ("jdtls", "Java"),
            ("rust-analyzer", "Rust"),
        ] {
            assert!(search_index(query).iter().any(|(name, _)| *name == label));
        }
    }
}
