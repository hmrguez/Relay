use super::pulls::pr;
use super::*;
use vcs::pulls::{Action as P, Tab};
mod gutter;
mod rows;
impl Ide {
    pub(in crate::app::ui) fn diff_view(&self, cx: &Cx) -> Div {
        let g = &self.vcs;
        let diff = &g.diff;
        let opening_pull = diff.loading && diff.path.is_empty();
        let pull_number = if opening_pull {
            g.pulls.current().map(|p| p.number)
        } else {
            g.pull_source().map(|s| s.number)
        };
        let unified = g.unified;
        // Keep stack navigation available with the sidebar closed or on the PR list.
        let stack = g
            .pulls
            .current()
            .filter(|p| Some(p.number) == pull_number)
            .filter(|_| self.panel != Panel::Pulls || g.pulls.browsing || self.zoom.is_some())
            .and_then(|p| p.stack.as_ref());
        let expanded = g.expanded;
        let path = diff.path.clone();
        let header = |rev: &str| {
            row()
                .flex_1()
                .gap(px(7.))
                .overflow_hidden()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(rev.to_owned()),
                )
                .when(!path.is_empty(), |d| d.child(file_icon(Path::new(&path))))
                .child(fitted(path.clone(), true).text_color(tone(MUTED)))
        };
        let mut view = panel()
            .flex_1()
            .child(
                strip()
                    .px(px(8.))
                    .gap(px(1.))
                    .child(tool(
                        "arrow-up",
                        "Previous Difference",
                        A::Git(GitAction::Next(false)),
                        cx,
                    ))
                    .child(tool(
                        "arrow-down",
                        "Next Difference",
                        A::Git(GitAction::Next(true)),
                        cx,
                    ))
                    .when_some(pull_number, |d, number| {
                        d.child(tool_with_hint(
                            "chevron-left",
                            "Previous File",
                            pr(P::Step(false)),
                            "[".into(),
                            cx,
                        ))
                        .child(tool_with_hint(
                            "chevron-right",
                            "Next File",
                            pr(P::Step(true)),
                            "]".into(),
                            cx,
                        ))
                        .child(
                            click("pr-id", pr(P::Tab(Tab::Files)), cx)
                                .debug_selector(|| "pr-id".into())
                                .px(px(5.))
                                .h(px(26.))
                                .gap(px(4.))
                                .text_color(tone(LINK))
                                .child(format!("#{number}")),
                        )
                        .child(tool(
                            "messages",
                            "Pull Request Discussion",
                            pr(P::Tab(Tab::Comments)),
                            cx,
                        ))
                    })
                    .when(
                        g.pull_source().is_none()
                            && !path.is_empty()
                            && self.root.join(&path).is_file(),
                        |d| {
                            d.child(tool(
                                "external-link",
                                "Open File",
                                A::Editor(EditorAction::Open(self.root.join(&path), None)),
                                cx,
                            ))
                        },
                    )
                    .child(spacer())
                    .map(|d| {
                        if !diff.loading {
                            d.child(dim(format!(
                                "{} / {}",
                                (g.hunk + 1).min(diff.hunks.len()),
                                diff.hunks.len()
                            )))
                        } else if opening_pull && self.panel == Panel::Pulls {
                            d
                        } else {
                            d.child(spinner("diff", cx))
                        }
                    })
                    .child(spacer())
                    .child(wrap_tool(g.wrapped.is_some(), cx))
                    .child(tool(
                        if unified { "split" } else { "unified" },
                        if unified {
                            "Switch to Side by Side"
                        } else {
                            "Switch to Unified"
                        },
                        A::Git(GitAction::ToggleDiff(!unified)),
                        cx,
                    ))
                    .child(tool(
                        if expanded {
                            "fold-lines"
                        } else {
                            "unfold-lines"
                        },
                        if expanded {
                            "Collapse Unchanged Lines"
                        } else {
                            "Expand Unchanged Lines"
                        },
                        A::Git(GitAction::Expand),
                        cx,
                    ))
                    .child(tool("close", "Close Diff", A::Back, cx)),
            )
            .child(
                strip()
                    .h(px(33.))
                    .bg(tone(RAISED))
                    .when_some(stack, |d, stack| d.child(self.stack_navigation(stack, cx)))
                    .map(|d| {
                        if unified && opening_pull {
                            d.child(header(""))
                        } else if unified {
                            d.child(header(&format!("{} → {}", diff.left, diff.right)))
                        } else {
                            d.child(header(&diff.left)).child(header(&diff.right))
                        }
                    })
                    .when(g.horizontal.overflowing(), |d| {
                        d.child(
                            row()
                                .id("pan-hint")
                                .text_color(tone(MUTED))
                                .child(icon("compare"))
                                .tooltip(|w, cx| {
                                    Tooltip::new(
                                        "Scroll horizontally or use the left and right arrow keys",
                                    )
                                    .build(w, cx)
                                }),
                        )
                    }),
            );
        if !diff.message.is_empty() {
            view = view.child(dim(diff.message.clone()).p(px(14.)))
        }

        view.child(self.diff_rows(cx))
    }
}

#[cfg(test)]
mod tests;
