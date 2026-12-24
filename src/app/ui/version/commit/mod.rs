use super::*;
mod changes;
pub(super) use changes::check;
impl Ide {
    pub(in crate::app::ui) fn commit_panel(&self, top: f32, cx: &Cx) -> Div {
        // Keep the group heading and multiple changes above the editor.
        let h = extent(
            self.settings.commit_height,
            (top - 264.).min(225.),
            104.,
            top - 155.,
        );
        let g = &self.vcs;
        if let Some(range) = &g.queues[2].range
            && cx.global::<Preferences>().behavior.range_enabled(range)
        {
            let name = match range {
                git::review::Range::Commit(hash) => {
                    format!("Commit {}", hash.chars().take(8).collect::<String>())
                }
                git::review::Range::Working(branch) => format!("{branch} → Local"),
            };
            return panel()
                .child(
                    strip()
                        .px(px(7.))
                        .gap(px(4.))
                        .child(fitted(name, false).font_weight(FontWeight::SEMIBOLD))
                        .child(tool(
                            "refresh",
                            "Refresh Groups",
                            groups::guided(vcs::groups::Action::Refresh),
                            cx,
                        ))
                        .child(
                            tool(
                                "close",
                                "Close comparison groups",
                                groups::guided(vcs::groups::Action::Show(false)),
                                cx,
                            )
                            .debug_selector(|| "leave-range".into()),
                        ),
                )
                .child(self.groups_list(2, cx));
        }
        let groups = cx.global::<Preferences>().behavior.groups(false);
        let active = groups && g.queues[0].active;
        let mut tools = strip()
            .when(top < 400., |d| d.h(px(32.)))
            .px(px(8.))
            .gap(px(2.))
            .border_0()
            .child(tool(
                "refresh",
                "Refresh Changes",
                A::Git(GitAction::Refresh),
                cx,
            ));
        if let Some(rollback) = &g.diff.rollback
            && !g.busy
            && !g.diff.loading
            && g.error.is_empty()
            && g.repo.changes.iter().any(|c| {
                self.page == Page::Review
                    && g.revision.is_none()
                    && c.path == g.diff.path
                    && c.code != "??"
                    && !c.code.contains('A')
            })
        {
            tools = tools.child(tool(
                "undo-2",
                "Rollback File…",
                A::Git(GitAction::Run(Op::Restore(rollback.clone()))),
                cx,
            ));
        } else {
            tools = tools.child(
                row()
                    .size(px(28.))
                    .flex_none()
                    .justify_center()
                    .child(icon("undo-2").opacity(0.35)),
            )
        }
        let enabled = !g.busy
            && g.selection_ready()
            && (g.amend || !g.checked.is_empty())
            && !g.message.read(cx).value().trim().is_empty();
        panel()
            .child(
                strip()
                    .child(heading("Commit"))
                    .child(dim(g.repo.changes.len().to_string()))
                    .child(spacer())
                    .when(active, |d| {
                        d.child(tool(
                            "refresh",
                            "Refresh Groups",
                            groups::guided(vcs::groups::Action::Refresh),
                            cx,
                        ))
                    })
                    .child(tool(
                        "panel-left-close",
                        "Hide Commit",
                        A::Panel(Panel::Commit),
                        cx,
                    )),
            )
            .when(!active, |d| {
                d.child(
                    tools
                        .child(tool("review", "Show Diff", A::Review, cx))
                        .child(tool(
                            "branch",
                            "Git Branches",
                            A::Pick(Picker::Branches),
                            cx,
                        ))
                        .child(tool(
                            "git-log",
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
                            "collapse-all",
                            "Collapse Changes",
                            A::Git(GitAction::Fold(false)),
                            cx,
                        )),
                )
            })
            .when(groups, |d| d.child(self.group_tabs(cx)))
            .when(!g.error.is_empty(), |d| {
                d.child(dim(g.error.clone()).px(px(10.)))
            })
            .map(|d| {
                if active {
                    d.child(self.groups_list(0, cx))
                } else {
                    d.child(self.commit_changes(top - h < 286., cx))
                }
            })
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
                                "messages",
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
                            .h(px(if h < 130. { 36. } else { 46. }))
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
                                    "push",
                                    "Commit and Push…",
                                    A::Git(GitAction::Commit(true)),
                                    cx,
                                )
                                .when(!enabled, |d| d.opacity(0.5)),
                            )
                            .child(spacer())
                            .child(tool(
                                "ellipsis",
                                "Git Actions",
                                A::Pick(Picker::Branches),
                                cx,
                            )),
                    ),
            )
    }
}
