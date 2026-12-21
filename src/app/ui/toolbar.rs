use super::*;

impl Ide {
    pub(in crate::app::ui) fn toolbar(&self, w: &Window, cx: &Cx) -> Div {
        let title = name(&self.root);
        let ax = accessibility::Toolbar::default();
        let tool = |icon, tip, a: A, cx: &Cx| {
            let selected = match &a {
                A::Panel(panel) => Some(*panel == self.panel),
                A::Review => Some(self.page == Page::Review),
                A::Sessions(SessionAction::Split) => Some(self.split_visible()),
                A::Git(GitAction::Toggle) => Some(self.vcs.visible),
                A::Terminal(ShellAction::Toggle) => Some(self.shells.visible),
                A::Sql(DatabaseAction::Toggle) => Some(self.console.visible),
                _ => None,
            };
            ax.item(widgets::tool(icon, tip, a.clone(), cx), tip, a, selected)
        };
        // Grow the run label only into spare space after reserving the project.
        let run = self
            .settings
            .selected_run
            .as_deref()
            .and_then(|id| self.configuration(id))
            .map_or("Run", |c| c.name.as_str());
        let prefs = cx.global::<Preferences>();
        let choose = prefs.only_agent.is_none();
        let right =
            213. + if choose { 23. } else { 0. } + if self.zoom.is_some() { 31. } else { 0. };
        // Frame, eight tool slots, dividers and inter-group spacing.
        let available = f32::from(w.viewport_size().width) - 377.;
        let run_spacing = 3. + 5.; // Extra left padding and gap before the chevron.
        let spare = (available - right - 265. - run_spacing).max(0.);
        let run_width = label_width(run, w).min(112.).min(spare);
        let (run_width, actions_width) = if run_width < 25. {
            (0., right)
        } else {
            (run_width, right + run_width + run_spacing)
        };
        let left = (available - actions_width).min(available * 0.5);
        let compact = left < 200. && !self.branch.is_empty();
        let badge_width = 20. + 2. * 6.;
        let project_width = if compact {
            badge_width
        } else {
            (badge_width + 6. + label_width(&title, w)).min(if self.branch.is_empty() {
                left - 8.
            } else {
                left * 0.48
            })
        };
        let separator = if compact { 0. } else { 13. };
        let branch_width =
            (label_width(&self.branch, w) + 54.).min(left - project_width - separator - 8.);
        let project_tip = format!("Open project…   {}", hint(&A::Project, cx));
        let branch = self.branch.clone();
        let new_session = A::Sessions(SessionAction::NewDefault);
        let session_key = self.shortcut_hint(&new_session, cx);
        let drag = || {
            div()
                .flex_1()
                .h_full()
                .on_mouse_down(MouseButton::Left, |_, w, _| w.start_window_move())
        };
        let divider = || div().h(px(16.)).w(px(1.)).bg(tone(LINE)).mx(px(6.));
        let active = |d: Stateful<Div>| d.bg(tone(SELECTED)).rounded(px(8.));
        row()
            .h(px(46.))
            .flex_none()
            .pl(px(84.))
            .pr(px(10.))
            .gap(px(3.))
            .child(
                row()
                    .flex_1()
                    .overflow_hidden()
                    .h_full()
                    .child(
                        ax.item(
                            click("project", A::Project, cx),
                            format!("Open project, {title}"),
                            A::Project,
                            None,
                        )
                        .w(px(project_width))
                        .flex_none()
                        .h(px(30.))
                        .px(px(6.))
                        .gap(px(6.))
                        .child(
                            badge(
                                title.chars().take(2).collect::<String>().to_uppercase(),
                                AVATAR,
                                20.,
                            )
                            .rounded_full()
                            .text_size(px(10.)),
                        )
                        .when(!compact, |d| {
                            d.child(fitted(title.clone(), false).font_weight(FontWeight::MEDIUM))
                        })
                        .tooltip(move |w, cx| {
                            Tooltip::new(format!("{title}  ·  {}", project_tip.trim_end()))
                                .build(w, cx)
                        }),
                    )
                    .when(!self.branch.is_empty(), |d| {
                        d.when(!compact, |d| d.child(divider())).child(
                            ax.item(
                                click("branch", A::Pick(Picker::Branches), cx),
                                format!("Branches, {branch}"),
                                A::Pick(Picker::Branches),
                                None,
                            )
                            .w(px(branch_width))
                            .flex_none()
                            .tooltip(move |w, cx| Tooltip::new(branch.clone()).build(w, cx))
                            .relative()
                            .child({
                                let cell = self.picker.branches.anchor.clone();
                                canvas(
                                    move |bounds, _, _| cell.set(bounds.bottom_left()),
                                    |_, _, _, _| {},
                                )
                                .absolute()
                                .inset_0()
                            })
                            .when(self.picker.mode == Some(Picker::Branches), |d| {
                                d.bg(tone(SELECTED))
                            })
                            .h(px(30.))
                            .gap(px(6.))
                            .px(px(7.))
                            .child(icon("branch"))
                            .child(fitted(self.branch.clone(), true).text_color(tone(MUTED)))
                            .child(down()),
                        )
                    })
                    .child(drag()),
            )
            .child(
                tool("agents", "Agent Sessions", A::Panel(Panel::Agents), cx)
                    .when(self.panel == Panel::Agents, active)
                    .when(
                        prefs.behavior.unread_badge
                            && self.sessions.has_unread(&self.settings, prefs),
                        |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .top(px(2.))
                                    .right(px(2.))
                                    .size(px(6.))
                                    .rounded_full()
                                    .bg(tone(LINK)),
                            )
                        },
                    ),
            )
            .child(
                tool("folder", "Project", A::Panel(Panel::Files), cx)
                    .when(self.panel == Panel::Files, active),
            )
            .child(
                tool("commit", "Commit", A::Panel(Panel::Commit), cx)
                    .when(self.panel == Panel::Commit, active),
            )
            .child(divider())
            .child(
                tool("review", "Review Code", A::Review, cx)
                    .when(self.page == Page::Review, active),
            )
            .child(
                tool(
                    "split",
                    "Split Editor and Session",
                    A::Sessions(SessionAction::Split),
                    cx,
                )
                .when(self.split_visible(), active),
            )
            .child(divider())
            .child(
                tool("git-log", "Git Log", A::Git(GitAction::Toggle), cx)
                    .when(self.vcs.visible, active),
            )
            .child(
                tool(
                    "square-terminal",
                    "Terminal",
                    A::Terminal(ShellAction::Toggle),
                    cx,
                )
                .when(self.shells.visible, active),
            )
            .child(
                tool("db", "Database", A::Sql(DatabaseAction::Toggle), cx)
                    .debug_selector(|| "database-tool".into())
                    .when(self.console.visible, active),
            )
            .child(
                row()
                    .flex_1()
                    .h_full()
                    .min_w(px(actions_width))
                    .justify_end()
                    .gap(px(3.))
                    .child(drag())
                    .when(self.zoom.is_some(), |d| {
                        d.child(
                            tool("restore-pane", "Restore Panes", A::Maximize, cx)
                                .text_color(tone(LINK)),
                        )
                    })
                    .child(self.run_controls(run_width, &ax, cx))
                    .child(divider())
                    .child(tool("find-file", "Go to File", A::Pick(Picker::Files), cx))
                    .child(tool("command", "Find Action", A::Pick(Picker::Actions), cx))
                    .child(tool("settings", "Settings", A::Preferences, cx))
                    .child(divider())
                    .child(
                        ax.item(
                            tool_with_hint(
                                "compose",
                                "New Session",
                                new_session.clone(),
                                session_key,
                                cx,
                            ),
                            "New Session",
                            new_session,
                            None,
                        )
                        .debug_selector(|| "toolbar-new-session".into())
                        .bg(tone(RAISED))
                        .border_1()
                        .border_color(tone(EDGE)),
                    )
                    .when(choose, |d| {
                        d.child(
                            tool("chevron-down", "Choose agent", A::Pick(Picker::Agents), cx)
                                .w(px(20.)),
                        )
                    }),
            )
            .relative()
            .child(ax.finish(self, cx))
    }
}
