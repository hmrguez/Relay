use super::*;
impl Ide {
    pub(in crate::app::ui) fn toolbar(&self, cx: &Cx) -> Div {
        let title = name(&self.root);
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
                        click("project", A::Project, cx)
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
                            .child(
                                div()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(title),
                            )
                            .child(down()),
                    )
                    .when(!self.branch.is_empty(), |d| {
                        d.child(icon("chevron-right").size(px(12.))).child(
                            click("branch", A::Pick(Picker::Branches), cx)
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
                                .child(dim(self.branch.clone()))
                                .child(down()),
                        )
                    })
                    .child(drag()),
            )
            .child(
                tool("agents", "Agent Sessions", A::Panel(Panel::Agents), cx)
                    .when(self.panel == Panel::Agents, active),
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
                tool("branch", "Git Log", A::Git(GitAction::Toggle), cx)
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
                    .when(self.console.visible, active),
            )
            .child(
                row()
                    .flex_1()
                    .h_full()
                    .justify_end()
                    .gap(px(3.))
                    .child(drag())
                    .when(self.zoom.is_some(), |d| {
                        d.child(
                            tool("restore-pane", "Restore Panes", A::Maximize, cx)
                                .text_color(tone(LINK)),
                        )
                    })
                    .child(tool("search", "Go to File", A::Pick(Picker::Files), cx))
                    .child(tool(
                        "ellipsis",
                        "Find Action",
                        A::Pick(Picker::Actions),
                        cx,
                    ))
                    .child(tool("settings", "Settings", A::Preferences, cx))
                    .child(divider())
                    .child(
                        tool(
                            "compose",
                            "New Session",
                            A::Sessions(SessionAction::New(self.settings.agent)),
                            cx,
                        )
                        .bg(tone(RAISED))
                        .border_1()
                        .border_color(tone(EDGE)),
                    )
                    .child(
                        tool("chevron-down", "Choose agent", A::Pick(Picker::Agents), cx)
                            .w(px(20.)),
                    ),
            )
    }
}
