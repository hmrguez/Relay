use super::*;
mod changes;
use changes::check;
impl Ide {
    pub(in crate::app::ui) fn commit_panel(&self, top: f32, cx: &Cx) -> Div {
        let h = extent(self.settings.commit_height, 225., 120., top - 155.);
        let g = &self.vcs;
        let mut tools = strip().px(px(8.)).gap(px(2.)).border_0().child(tool(
            "refresh",
            "Refresh Changes",
            A::Git(GitAction::Refresh),
            cx,
        ));
        if let Some(c) = g.repo.changes.iter().find(|c| {
            self.page == Page::Review
                && g.revision.is_none()
                && c.path == g.diff.path
                && c.code != "??"
                && !c.code.contains('A')
        }) {
            tools = tools.child(tool(
                "undo-2",
                "Rollback File…",
                A::Git(GitAction::Run(Op::Restore(c.path.clone()))),
                cx,
            ));
        } else {
            tools = tools.child(div().px(px(4.)).child(icon("undo-2").opacity(0.35)))
        }
        let enabled = !g.busy
            && (g.amend || !g.checked.is_empty())
            && !g.message.read(cx).value().trim().is_empty();
        panel()
            .child(
                strip()
                    .px(px(13.))
                    .child(icon("commit"))
                    .child(heading("Commit"))
                    .child(spacer())
                    .child(tool(
                        "panel-left-close",
                        "Hide Commit",
                        A::Panel(Panel::Commit),
                        cx,
                    )),
            )
            .child(
                tools
                    .child(tool("review", "Show Diff", A::Review, cx))
                    .child(tool(
                        "branch",
                        "Git Branches",
                        A::Pick(Picker::Branches),
                        cx,
                    ))
                    .child(tool(
                        "eye",
                        "Open Git Log",
                        A::Git(GitAction::Filter(Default::default())),
                        cx,
                    ))
                    .child(tool(
                        "target",
                        "Select Opened File",
                        A::Explorer(ExplorerAction::Reveal),
                        cx,
                    ))
                    .child(tool(
                        "chevrons-up-down",
                        "Collapse Changes",
                        A::Git(GitAction::Fold(false)),
                        cx,
                    )),
            )
            .when(!g.error.is_empty(), |d| {
                d.child(dim(g.error.clone()).px(px(10.)))
            })
            .child(self.commit_changes(cx))
            .child(divider(Pane::Commit, h, cx))
            .child(
                col()
                    .h(px(h))
                    .flex_none()
                    .border_t_1()
                    .border_color(tone(LINE))
                    .px(px(7.))
                    .child(
                        row()
                            .h(px(30.))
                            .gap(px(5.))
                            .flex_none()
                            .child(
                                click("amend", A::Git(GitAction::Amend), cx)
                                    .gap(px(7.))
                                    .child(check(g.amend))
                                    .child("Amend"),
                            )
                            .child(
                                click("last", A::Git(GitAction::Message(g.repo.last.clone())), cx)
                                    .text_color(tone(LINK))
                                    .child("last commit")
                                    .child(down()),
                            )
                            .child(tool(
                                "history",
                                "Commit Message History",
                                A::Pick(Picker::Messages),
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .rounded(px(7.))
                            .border_1()
                            .border_color(tone(EDGE))
                            .p(px(6.))
                            .child(code(&g.message, cx).line_height(px(19.))),
                    )
                    .child(
                        row()
                            .h(px(46.))
                            .gap(px(6.))
                            .flex_none()
                            .child({
                                let label = if g.amend { "Amend" } else { "Commit" };
                                let a = A::Git(GitAction::Commit(false));
                                if enabled {
                                    primary_button("commit", label, a, cx)
                                } else {
                                    button("commit", label, a, cx)
                                        .h(px(30.))
                                        .px(px(14.))
                                        .opacity(0.5)
                                }
                            })
                            .child(
                                tool(
                                    "arrow-up",
                                    "Commit and Push…",
                                    A::Git(GitAction::Commit(true)),
                                    cx,
                                )
                                .when(!enabled, |d| d.opacity(0.5)),
                            )
                            .child(spacer())
                            .child(tool(
                                "settings",
                                "Git Actions",
                                A::Pick(Picker::Branches),
                                cx,
                            )),
                    ),
            )
    }
}
