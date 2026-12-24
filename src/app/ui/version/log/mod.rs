use super::*;
mod branches;
mod commits;
mod details;

fn filter_control(id: &'static str, action: A, cx: &Cx) -> Stateful<Div> {
    click(id, action, cx).h(px(28.)).px(px(7.)).gap(px(5.))
}

fn branch_history(branch: &str) -> A {
    A::Git(GitAction::Filter(git::Filter {
        branch: branch.into(),
        ..Default::default()
    }))
}

impl Ide {
    fn log_filter(&self, label: &'static str, cx: &Cx) -> Stateful<Div> {
        let control = filter_control(label, A::Pick(Picker::GitFilter(label)), cx);
        let mut cleared = self.vcs.filter.clone();
        let value = match label {
            "Branch" => std::mem::take(&mut cleared.branch),
            "User" => std::mem::take(&mut cleared.author),
            "Date" => {
                let since = std::mem::take(&mut cleared.since);
                picker::LOG_DATES
                    .into_iter()
                    .find(|(_, raw)| *raw == since)
                    .map_or(since, |(title, _)| title.to_owned())
            }
            _ => unreachable!(),
        };
        if value.is_empty() {
            return control
                .debug_selector(move || format!("log-filter-{label}"))
                .flex_none()
                .child(dim(label))
                .child(down());
        }
        let clear = click("clear", A::Git(GitAction::Filter(cleared)), cx)
            .debug_selector(move || format!("clear-log-{label}"))
            .size(px(22.))
            .flex_none()
            .justify_center()
            .map(|d| self.full_label(d, format!("Clear {label} filter")))
            .child(icon("close").size(px(13.)));
        let title = format!("{label} · {value}");
        let text = div()
            .min_w_0()
            .truncate()
            .child(value.clone())
            .debug_selector(move || format!("log-filter-{label}-{value}"));
        control
            .bg(tone(RAISED))
            .min_w(px(60.))
            .max_w(px(180.))
            .when(label == "Date", |d| d.flex_none())
            .pr(px(3.))
            .gap(px(3.))
            .child(text)
            .child(clear)
            .map(|d| self.full_label(d, title))
    }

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
        let short = height < 232.;
        let trailing = || {
            [
                tool("push", "Push…", A::Git(GitAction::Run(Op::Push)), cx),
                tool("fetch", "Fetch", A::Git(GitAction::Execute(Op::Fetch)), cx),
                tool(
                    "filter-clear",
                    "Reset Filters",
                    A::Git(GitAction::Filter(Default::default())),
                    cx,
                ),
            ]
        };
        let mut head = strip()
            .pl(px(12.))
            .gap(px(7.))
            .child(heading("Git"))
            .child(div().w(px(5.)));
        for (tab, on) in [("Log", false), ("Console", true)] {
            head = head.child(compact_tab(
                tab,
                g.console == on,
                A::Git(GitAction::Console(on)),
                cx,
            ))
        }
        head = head
            .child(tool(
                "new-branch",
                "New Branch",
                A::Pick(Picker::NewBranch),
                cx,
            ))
            .when(!g.console, |d| {
                d.child(
                    tool(
                        "target",
                        "Show Current Branch History",
                        branch_history("HEAD"),
                        cx,
                    )
                    .debug_selector(|| "current-branch-history".into()),
                )
            })
            .when_some(f.file.as_ref(), |d, file| {
                let label = match f.lines {
                    Some((a, b)) => format!("{file} {a}–{b}"),
                    None => file.clone(),
                };
                let mut cleared = f.clone();
                cleared.file = None;
                cleared.lines = None;
                d.child(
                    filter_control("clear-log-file", A::Git(GitAction::Filter(cleared)), cx)
                        .max_w(px(320.))
                        .child(dim(label))
                        .child(icon("close")),
                )
            })
            .child(spacer())
            .when(g.console && !g.busy, |d| {
                d.when_some(g.retry_push.clone(), |d, target| {
                    let action = A::Git(GitAction::Run(Op::RetryPush(target)));
                    d.child(button("retry-push", "Retry Push", action, cx))
                })
            })
            .when(short && !g.console, |d| d.children(trailing()))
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
        let mut rail = col()
            .h_full()
            .items_center()
            .flex_none()
            .w(px(RAIL))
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
                "new-branch",
                "Create Branch",
                A::Pick(Picker::NewBranch),
                cx,
            ))
            .child(tool("pull", "Pull…", A::Git(GitAction::Run(Op::Pull)), cx));
        if !short {
            rail = rail.children(trailing())
        };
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
        body = body.child(self.log_commits(
            commit_width(width, branch_width, branch_fraction, detail_width),
            cx,
        ));
        let details = self.commit_details(detail_width, cx);
        panel.child(
            body.child(divider(Pane::Details, detail_width, cx))
                .child(details),
        )
    }
}

const RAIL: f32 = 34.;
fn commit_width(window: f32, branch: f32, fraction: f32, details: f32) -> f32 {
    window - 14. - 2. - RAIL - (branch + layout::GAP) * fraction - details - layout::GAP
}
#[cfg(test)]
mod tests;
