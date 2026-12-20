use super::*;
mod branches;
mod commits;
mod details;
impl Ide {
    pub(in crate::app::ui) fn log_panel(
        &self,
        height: f32,
        branch_fraction: f32,
        w: &Window,
        cx: &Cx,
    ) -> Div {
        let g = &self.vcs;
        let f = &g.filter;
        let width = f32::from(w.viewport_size().width);
        let mut head = strip()
            .pl(px(13.))
            .gap(px(7.))
            .child(heading("Git"))
            .child(div().w(px(5.)));
        for (tab, on) in [("Log", false), ("Console", true)] {
            head = head.child(
                click(tab, A::Git(GitAction::Console(on)), cx)
                    .px(px(9.))
                    .h(px(27.))
                    .rounded_full()
                    .bg(tone(RAISED))
                    .when(g.console == on, |d| d.bg(tone(SELECTED)))
                    .child(tab),
            )
        }
        head = head
            .child(tool("plus", "New Branch", A::Pick(Picker::NewBranch), cx))
            .when(f != &Default::default(), |d| {
                d.child(
                    click(
                        "reset-log",
                        A::Git(GitAction::Filter(Default::default())),
                        cx,
                    )
                    .gap(px(5.))
                    .max_w(px(350.))
                    .child(dim(format!(
                        "{} {} {} {} {}",
                        f.branch,
                        f.author,
                        f.since,
                        f.file.as_deref().unwrap_or(""),
                        f.lines.map(|(a, b)| format!("{a}–{b}")).unwrap_or_default()
                    )))
                    .child(icon("close")),
                )
            })
            .child(spacer())
            .child(tool(
                "ellipsis-vertical",
                "Repository Actions",
                A::Pick(Picker::Branches),
                cx,
            ))
            .child(tool("minus", "Hide Git", A::Git(GitAction::Toggle), cx));
        let panel = panel()
            .h(px(height))
            .flex_none()
            .track_focus(&g.log_focus)
            .child(head);
        if g.console {
            return panel.child(
                col()
                    .id("git-console")
                    .overflow_scroll()
                    .flex_1()
                    .p(px(9.))
                    .font_family(Theme::global(cx).mono_font_family.clone())
                    .children(
                        g.output
                            .lines()
                            .map(|l| div().flex_none().child(l.to_owned())),
                    ),
            );
        }
        let rail = col()
            .h_full()
            .items_center()
            .flex_none()
            .w(px(34.))
            .pt(px(3.))
            .gap(px(3.))
            .border_r_1()
            .border_color(tone(LINE))
            .child(tool(
                if g.branches {
                    "chevron-left"
                } else {
                    "chevron-right"
                },
                "Toggle Branches",
                A::Git(GitAction::Branches),
                cx,
            ))
            .child(tool(
                "plus",
                "Create Branch",
                A::Pick(Picker::NewBranch),
                cx,
            ))
            .child(tool(
                "arrow-down",
                "Pull…",
                A::Git(GitAction::Run(Op::Pull)),
                cx,
            ))
            .child(tool(
                "arrow-up",
                "Push…",
                A::Git(GitAction::Run(Op::Push)),
                cx,
            ))
            .child(tool(
                "refresh",
                "Fetch",
                A::Git(GitAction::Execute(Op::Fetch)),
                cx,
            ))
            .child(tool(
                "target",
                "Reset Filters",
                A::Git(GitAction::Filter(Default::default())),
                cx,
            ));
        let mut body = row().flex_1().min_h_0().child(rail);
        let branch_width = if branch_fraction > 0. {
            extent(
                self.settings.branches_width,
                width * 0.21,
                144.,
                width - 620.,
            )
        } else {
            0.
        };
        let detail_width = extent(
            self.settings.details_width,
            width * 0.2,
            170.,
            width - branch_width - 450.,
        );
        if branch_fraction > 0. {
            body = body
                .child(layout::clip(
                    self.log_branches(branch_width, cx),
                    Pane::Branches,
                    branch_width,
                    branch_fraction,
                ))
                .child(layout::gutter(
                    Pane::Branches,
                    branch_width,
                    branch_fraction,
                    cx,
                ))
        }
        body = body.child(self.log_commits(width - branch_width - detail_width, cx));
        let details = self.commit_details(detail_width, cx);
        panel.child(
            body.child(divider(Pane::Details, detail_width, cx))
                .child(details),
        )
    }
}
