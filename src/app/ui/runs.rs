use super::*;
use RunAction as Run;
mod highlight;
use highlight::highlight;

fn label_with_key(label: &str, a: &A, cx: &Cx) -> String {
    format!("{label}   {}", hint(a, cx)).trim_end().into()
}

impl Ide {
    pub(super) fn run_controls(&self, run_width: f32, ax: &accessibility::Toolbar, cx: &Cx) -> Div {
        let id = self.settings.selected_run.as_deref();
        let config = id.and_then(|id| self.configuration(id));
        let running = id
            .and_then(|id| self.run_tab(id))
            .map(|i| self.shells.tabs[i].term.read(cx))
            .filter(|t| !t.ended());
        let title = config.map_or("Run", |c| c.name.as_str());
        let (action, label, glyph, color) = match running {
            Some(t) if t.stopping() => (Run::Stop, "Force stop", "stop", DANGER),
            Some(_) => (Run::Stop, "Stop", "stop", DANGER),
            None => (Run::Start, "Run", "play", SUCCESS),
        };
        let a = A::Run(action);
        let tooltip = label_with_key(
            &config.map_or_else(
                || "Choose run configuration".to_string(),
                |c| format!("{label} {}", c.name),
            ),
            &a,
            cx,
        );
        let pick = A::Pick(Picker::Runs);
        let choose = label_with_key("Choose run configuration", &pick, cx);
        row()
            .flex_none()
            .child(
                ax.item(
                    click("run-selected", a.clone(), cx),
                    tooltip.clone(),
                    a,
                    None,
                )
                .debug_selector(|| "run-tool".into())
                .size(px(28.))
                .justify_center()
                .child(icon(glyph).text_color(tone(color)))
                .tooltip(move |w, cx| Tooltip::new(tooltip.clone()).build(w, cx)),
            )
            .child(
                ax.item(
                    click("choose-run", pick.clone(), cx),
                    "Choose run configuration",
                    pick,
                    None,
                )
                .h(px(28.))
                .gap(px(5.))
                .px(px(4.))
                .when(self.picker.mode == Some(Picker::Runs), |d| {
                    d.bg(tone(SELECTED))
                })
                .when(run_width > 0., |d| {
                    d.child(
                        row()
                            .w(px(run_width))
                            .child(fitted(title.to_owned(), false)),
                    )
                })
                .child(down())
                .tooltip(move |w, cx| Tooltip::new(choose.clone()).build(w, cx)),
            )
    }

    pub(super) fn run_picker(&self, w: &Window, cx: &Cx) -> Div {
        let choices = self.choices(cx);
        let q = self.picker.filter.read(cx).value().trim().to_lowercase();
        let pinned = choices
            .last()
            .is_some_and(|(_, _, a)| matches!(a, A::Run(Run::New)));
        let count = choices.len().saturating_sub(pinned as usize);
        let render = move |v: &Ide, i: usize, cx: &Cx| {
            let (name, command, a) = choices[i].clone();
            let item = list_item(("run-choice", i), a.clone(), cx)
                .px(px(8.))
                .gap(px(8.))
                .flex_none()
                .when(i == v.picker.selected, |d| d.bg(tone(SELECTED)))
                .on_mouse_move(cx.listener(move |v, _, _, cx| {
                    if v.picker.selected != i {
                        v.picker.selected = i;
                        cx.notify();
                    }
                }));
            let A::Run(Run::Select(id)) = a else {
                return item
                    .debug_selector(|| "new-run".into())
                    .h(px(if pinned { 34. } else { 48. }))
                    .child(icon("plus"))
                    .child(highlight(name, &q));
            };
            let current = v.settings.selected_run.as_ref() == Some(&id);
            let active = v
                .run_tab(&id)
                .is_some_and(|j| !v.shells.tabs[j].term.read(cx).ended());
            let script = id.starts_with("script:");
            let key = v.run_shortcut_hint(&id, cx);
            let tip = if active {
                "Show output"
            } else {
                "Run   ⌘↵"
            };
            let edit = if script {
                "Customize as a saved configuration"
            } else {
                "Edit configuration"
            };
            item.h(px(48.))
                .child(
                    div()
                        .w(px(15.))
                        .when(current, |d| d.child(icon("check").text_color(tone(LINK)))),
                )
                .child(
                    col()
                        .flex_1()
                        .child(div().truncate().child(highlight(name, &q)))
                        .child(
                            div()
                                .truncate()
                                .text_color(tone(MUTED))
                                .child(highlight(command, &q))
                                .text_size(px(12.)),
                        ),
                )
                .when(active, |d| {
                    d.child(dim("Running").text_color(tone(SUCCESS)).text_size(px(12.)))
                })
                .child(
                    list_item(("run-key", i), A::Run(Run::Shortcut(id.clone())), cx)
                        .debug_selector(move || format!("run-key-{i}"))
                        .h(px(26.))
                        .min_w(px(26.))
                        .justify_center()
                        .map(|d| match key {
                            Some(key) => d.child(keycap(key)),
                            None => d.child(icon("keyboard")),
                        })
                        .tooltip(|w, cx| Tooltip::new("Assign shortcut").build(w, cx)),
                )
                .child(
                    list_item(("edit-run", i), A::Run(Run::Edit(id.clone())), cx)
                        .size(px(26.))
                        .justify_center()
                        .child(icon(if script { "copy" } else { "compose" }))
                        .tooltip(move |w, cx| Tooltip::new(edit).build(w, cx)),
                )
                .child(
                    list_item(("launch-run", i), A::Run(Run::Launch(id)), cx)
                        .size(px(26.))
                        .justify_center()
                        .child(
                            icon(if active { "square-terminal" } else { "play" })
                                .text_color(tone(SUCCESS)),
                        )
                        .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx)),
                )
        };
        let footer = pinned.then(|| render(self, count, cx).mx(px(5.)));
        let height = (w.viewport_size().height - px(180.))
            .min(px(336.))
            .min(px(48.) * count);
        let rows = col()
            .h(height)
            .px(px(5.))
            .when(count > 7, |d| d.pr(px(13.)))
            .child(
                virtual_rows("run-choices", count, cx, move |v, i, cx| {
                    render(v, i, cx).w_full()
                })
                .track_scroll(self.picker.results_scroll.clone()),
            );
        let menu = panel()
            .w(px(418.))
            .bg(tone(MENU))
            .border_color(tone(EDGE))
            .shadow_lg()
            .pb(px(5.))
            .gap(px(5.))
            .child(
                row()
                    .h(px(40.))
                    .gap(px(8.))
                    .px(px(12.))
                    .border_b_1()
                    .border_color(tone(EDGE))
                    .child(icon("search"))
                    .child(
                        div().flex_1().child(
                            Input::new(&self.picker.filter)
                                .appearance(false)
                                .bordered(false)
                                .text_size(px(13.)),
                        ),
                    )
                    .child(keycap("esc")),
            )
            .when(!self.status.is_empty(), |d| {
                d.child(dim(self.status.clone()).px(px(12.)))
            })
            .when(count > 0, |d| {
                d.child(col().relative().child(rows).when(count > 7, |d| {
                    use gpui_component::scroll::{Scrollbar, ScrollbarShow};
                    d.child(
                        Scrollbar::vertical(&self.picker.results_scroll)
                            .scrollbar_show(ScrollbarShow::Always),
                    )
                }))
            })
            .children(footer)
            .on_mouse_down_out(cx.listener(|v, _, w, cx| {
                v.picker.mode = None;
                v.focus_page(w, cx);
                cx.notify()
            }));
        div().absolute().inset_0().occlude().child(
            div()
                .absolute()
                .top(px(42.))
                .right(px(174.))
                .child(appear(cx, "run-picker", menu)),
        )
    }
}
