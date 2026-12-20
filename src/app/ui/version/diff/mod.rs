use super::*;
mod rows;
impl Ide {
    pub(in crate::app::ui) fn diff_view(&self, cx: &Cx) -> Div {
        let g = &self.vcs;
        let diff = &g.diff;
        let unified = g.unified;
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
                .child(dim(path.clone()))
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
                    .when(!path.is_empty() && self.root.join(&path).is_file(), |d| {
                        d.child(tool(
                            "external-link",
                            "Open File",
                            A::Editor(EditorAction::Open(self.root.join(&path), None)),
                            cx,
                        ))
                    })
                    .child(spacer())
                    .child(dim(format!(
                        "{} / {}",
                        (g.hunk + 1).min(diff.hunks.len()),
                        diff.hunks.len()
                    )))
                    .child(spacer())
                    .child(tool(
                        if unified { "unified" } else { "split" },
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
                    .child(header(&diff.left))
                    .child(header(&diff.right)),
            );
        if !diff.message.is_empty() {
            view = view.child(dim(diff.message.clone()).p(px(14.)))
        }

        view.child(self.diff_rows(cx))
    }
}
