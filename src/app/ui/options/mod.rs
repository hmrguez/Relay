pub(in crate::app) mod appearance;
mod page;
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

mod search;
use actions::{SHORTCUTS, display};
use preferences::{SETTINGS, Section, Setting};
pub(crate) use search::search_index_len;
use search::{Target, search_index};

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
    button_control(row().id(id))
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
fn description(id: &'static str, help: &'static str) -> Div {
    col()
        .gap(px(2.))
        .child(div().font_weight(FontWeight::MEDIUM).child(id))
        .child(
            div()
                .debug_selector(move || format!("help-{id}"))
                .text_size(px(12.))
                .whitespace_normal()
                .text_color(tone(MUTED))
                .child(help),
        )
}
fn toggle(
    id: &'static str,
    on: bool,
    enabled: bool,
    help: &'static str,
    cx: &Cx,
    change: impl Fn(&mut Preferences) + 'static,
) -> Stateful<Div> {
    let switch = if enabled {
        control(id, cx, move |v, _, _| change(&mut v.options.draft))
    } else {
        row().id(id)
    };
    let on = enabled && on;
    switch
        .min_h(px(66.))
        .rounded_none()
        .gap(px(14.))
        .px(px(20.))
        .py(px(10.))
        .child(description(id, help).flex_1())
        .child(
            row()
                .debug_selector(move || format!("toggle-{id}-{on}"))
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
            rows = rows.child(toggle(label, enabled, true, name, cx, move |p| {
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
}
#[cfg(test)]
mod search_tests {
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
            assert!(
                search_index(query, &super::Preferences::default())
                    .iter()
                    .any(|(name, _)| *name == label)
            );
        }
    }
}

#[cfg(test)]
mod tests;
