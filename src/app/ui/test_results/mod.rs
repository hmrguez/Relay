use super::*;
use crate::app::runs::results::TestResults;
use options::control;
use project::results::{Runner, Status};

#[cfg(test)]
mod tests;
mod tree;

fn style(status: Status) -> (&'static str, Token, &'static str) {
    match status {
        Status::Failed => ("circle-x", DANGER, "Failed"),
        Status::Passed => ("check", SUCCESS, "Passed"),
        Status::Skipped => ("minus", MUTED, "Skipped"),
    }
}

impl Ide {
    fn results_mut(&mut self) -> Option<&mut TestResults> {
        self.shells
            .tabs
            .get_mut(self.shells.selected)?
            .results
            .as_mut()
    }

    pub(super) fn test_switch(&self, results: &TestResults, cx: &Cx) -> Div {
        row().flex_none().gap(px(2.)).children(
            [(false, "Tests"), (true, "Output")]
                .into_iter()
                .map(|(raw, label)| {
                    control(label, cx, move |v, w, cx| {
                        if let Some(r) = v.results_mut() {
                            r.raw = raw;
                            w.focus(&v.shells.tabs[v.shells.selected].term.read(cx).focus);
                        }
                    })
                    .debug_selector(move || format!("show-{label}"))
                    .h(px(26.))
                    .px(px(9.))
                    .text_size(px(12.))
                    .text_color(tone(if results.raw == raw { INK } else { MUTED }))
                    .when(results.raw == raw, |d| d.bg(tone(SELECTED)))
                    .child(label)
                }),
        )
    }

    pub(super) fn test_panel(&self, r: &TestResults, cx: &Cx) -> Div {
        let tab = &self.shells.tabs[self.shells.selected];
        let mut counts = [0usize; 4];
        for case in r.suites.iter().flat_map(|s| &s.cases) {
            counts[0] += 1;
            counts[match case.status {
                Status::Failed => 1,
                Status::Passed => 2,
                Status::Skipped => 3,
            }] += 1;
        }
        let mut bar = row()
            .h(px(38.))
            .flex_none()
            .px(px(10.))
            .gap(px(4.))
            .border_b_1()
            .border_color(tone(LINE))
            .child(heading("Tests").mr(px(8.)));
        for (i, filter) in [
            None,
            Some(Status::Failed),
            Some(Status::Passed),
            Some(Status::Skipped),
        ]
        .into_iter()
        .enumerate()
        {
            let (glyph, color, label) = filter.map(style).unwrap_or(("check", INK, "All"));
            bar = bar.child(
                control(("test-filter", i), cx, move |v, _, _| {
                    if let Some(r) = v.results_mut() {
                        r.filter = filter;
                        r.selected = None;
                        r.collapsed.clear();
                        r.scroll = UniformListScrollHandle::new();
                    }
                })
                .debug_selector(move || format!("tests-{label}"))
                .h(px(26.))
                .px(px(8.))
                .gap(px(5.))
                .text_size(px(12.))
                .when(r.filter == filter, |d| d.bg(tone(SELECTED)))
                .when(filter.is_some(), |d| {
                    d.child(icon(glyph).text_color(tone(color)))
                })
                .child(label)
                .child(div().text_color(tone(color)).child(counts[i].to_string())),
            );
        }
        bar = bar.child(spacer());
        if !r.complete {
            bar = bar.child(dim(if tab.term.read(cx).stopping() {
                "Stopping…"
            } else {
                "Running…"
            }));
        } else if counts[1] > 0
            && let Some(run) = &tab.run
            && self.configuration(&run.id).is_some()
        {
            let label = if r.runner == Runner::Cypress {
                "Rerun failed specs"
            } else {
                "Rerun failed"
            };
            bar = bar.child(
                button(
                    "rerun-failed",
                    label,
                    A::Run(RunAction::RerunFailed(run.id.clone())),
                    cx,
                )
                .debug_selector(|| "rerun-failed".into())
                .h(px(26.))
                .text_size(px(12.)),
            );
        }
        let mut body = div().flex().flex_1().min_h_0().min_w_0();
        if counts[0] == 0 {
            let msg = if r.complete {
                "No results reported. Check Output for details."
            } else {
                "Waiting for the first suite… Open Output to see the running command."
            };
            body = body.child(dim(msg).p(px(14.)));
        } else {
            body = body.child(self.test_tree(r, cx));
            if let Some((i, j)) = r.selected {
                body = body.child(self.test_detail(r, i, j, cx));
            }
        }
        col().flex_1().child(bar).child(body)
    }

    fn test_detail(&self, r: &TestResults, i: usize, j: usize, cx: &Cx) -> Div {
        let suite = &r.suites[i];
        let case = &suite.cases[j];
        let (glyph, color, label) = style(case.status);
        let location = case
            .line
            .map(|line| Position::new(line.saturating_sub(1), 0));
        let path = suite.file.strip_prefix(&self.root).unwrap_or(&suite.file);
        let mut target = path.display().to_string();
        if let Some(line) = case.line {
            target.push_str(&format!(":{line}"));
        }
        let header = row()
            .gap(px(6.))
            .flex_none()
            .h(px(30.))
            .child(icon(glyph).text_color(tone(color)))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(tone(color))
                    .child(label),
            )
            .child(
                click(
                    "test-source",
                    A::Editor(EditorAction::Open(suite.file.clone(), location)),
                    cx,
                )
                .debug_selector(|| "test-source".into())
                .flex_1()
                .h(px(24.))
                .px(px(4.))
                .gap(px(4.))
                .child(
                    fitted(target, true)
                        .text_color(tone(LINK))
                        .text_size(px(12.)),
                ),
            )
            .child(
                control("close-test", cx, |v, _, _| {
                    if let Some(r) = v.results_mut() {
                        r.selected = None;
                    }
                })
                .size(px(24.))
                .justify_center()
                .child(icon("close")),
            );
        let body = col()
            .id("test-message")
            .flex_1()
            .overflow_y_scroll()
            .track_scroll(&r.detail)
            .gap(px(8.))
            .pb(px(10.))
            .pr(px(10.))
            .child(
                div()
                    .flex_none()
                    .whitespace_normal()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(case.name.clone()),
            )
            .when(!case.error.is_empty(), |d| {
                d.child(
                    div()
                        .debug_selector(|| "assertion-error".into())
                        .flex_none()
                        .font_family(Theme::global(cx).mono_font_family.clone())
                        .text_size(px(12.))
                        .line_height(px(18.))
                        .whitespace_normal()
                        .child(case.error.clone()),
                )
            });
        col()
            .w(relative(0.54))
            .flex_none()
            .border_l_1()
            .border_color(tone(EDGE))
            .pl(px(12.))
            .pr(px(6.))
            .gap(px(4.))
            .child(header)
            .child(body)
    }
}
