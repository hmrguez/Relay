use super::*;
mod branches;
mod commits;
mod details;

fn branch_history(branch: &str) -> A {
    A::Git(GitAction::Filter(git::Filter {
        branch: branch.into(),
        ..Default::default()
    }))
}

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
            .when(f != &Default::default(), |d| {
                d.child(
                    click(
                        "reset-log",
                        A::Git(GitAction::Filter(Default::default())),
                        cx,
                    )
                    .gap(px(5.))
                    .max_w(px(320.))
                    .child(div().text_color(tone(MUTED)).truncate().child(format!(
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
            let output = g.console_lines();
            let lines = virtual_rows("git-console", output.lines.len(), cx, |v, i, _| {
                let g = &v.vcs;
                let range = g.console_lines().lines[i].clone();
                div()
                    .h(px(18.))
                    .debug_selector(|| format!("git-output-{i}"))
                    .child(g.output[range].to_owned())
            })
            .with_width_from_item(output.longest)
            .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained);
            return panel.child(
                col()
                    .flex_1()
                    .p(px(9.))
                    .font_family(Theme::global(cx).mono_font_family.clone())
                    .child(lines),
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
mod tests {
    use super::{Ide, Preferences, commit_width};
    use gpui::{AppContext, Modifiers, TestAppContext, px, size};

    #[gpui::test]
    fn target_selects_current_history_with_branches_hidden(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            let mut prefs = Preferences::default();
            prefs.reduce_motion = true;
            cx.set_global(prefs);
        });
        let root = tempfile::tempdir().unwrap();
        let mut entity = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let ide = cx.new(|cx| {
                let mut v = Ide::new(root.path().to_owned(), w, cx);
                v.load_id += 1;
                v.ready = true;
                v.vcs.visible = true;
                v.vcs.branches = false;
                v.vcs.filter.branch = "other".into();
                v.vcs.filter.file = Some("example.rs".into());
                v
            });
            entity = Some(ide.clone());
            gpui_component::Root::new(ide, w, cx)
        });
        cx.simulate_resize(size(px(800.), px(540.)));
        cx.run_until_parked();
        let button = cx.debug_bounds("current-branch-history").unwrap();
        cx.simulate_click(button.center(), Modifiers::default());
        cx.run_until_parked();
        cx.update(|_, cx| {
            let vcs = &entity.unwrap().read(cx).vcs;
            assert!(!vcs.branches);
            assert_eq!(vcs.filter.branch, "HEAD");
            assert!(vcs.filter.file.is_none());
        });
    }

    #[test]
    fn log_density_accounts_for_both_dividers() {
        assert_eq!(commit_width(1024., 215., 1., 205.), 542.);
        assert_eq!(commit_width(1024., 215., 0., 205.), 763.);
        assert_eq!(commit_width(1024., 150., 1., 210.), 602.);
    }
}
