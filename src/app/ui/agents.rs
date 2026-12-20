use super::*;
impl Ide {
    pub(in crate::app::ui) fn agent_panel(&self, cx: &Cx) -> Div {
        let top = strip()
            .id(("sessions-strip", self.picker.mode.is_some() as usize))
            .child(heading("Sessions"))
            .child(spacer())
            .child(tool(
                "search",
                "Search Sessions",
                A::Pick(Picker::Sessions),
                cx,
            ))
            .child(tool("compose", "Choose Agent", A::Pick(Picker::Agents), cx))
            .child(tool(
                "panel-left-close",
                "Hide Sessions",
                A::Panel(Panel::Agents),
                cx,
            ));
        let bar = row()
            .h(px(46.))
            .px(px(10.))
            .gap(px(4.))
            .flex_none()
            .children([("Recent", false), ("Archived", true)].map(|(label, on)| {
                let selected = on == self.sessions.show_archived;
                row()
                    .id(label)
                    .px(px(11.))
                    .h(px(27.))
                    .rounded_full()
                    .bg(tone(if selected { SELECTED } else { RAISED }))
                    .text_size(px(12.))
                    .text_color(tone(if selected { INK } else { MUTED }))
                    .border_1()
                    .border_color(tone(LINE))
                    .when(!selected, |d| {
                        keyboard_control(d)
                            .cursor_pointer()
                            .hover(|d| d.bg(tone(HOVER)))
                            .on_click(cx.listener(|v, _, w, cx| {
                                v.act(A::Sessions(SessionAction::ToggleArchived), w, cx)
                            }))
                    })
                    .child(label)
            }));
        let mut list = col().id("chats").flex_1().px(px(7.)).overflow_y_scroll();
        let mut count = 0;
        for (i, chat) in self.sessions.chats.iter().enumerate() {
            let id = &chat.info.id;
            if self.settings.archived.contains(id) != self.sessions.show_archived {
                continue;
            }
            count += 1;
            let selected = self.sessions.last_agent.as_ref() == Some(id);
            let live = chat.terminal.as_ref().is_some_and(|t| !t.read(cx).ended());
            let menu = A::Pick(Picker::Session(id.clone()));
            list = list.child(
                click(
                    ("chat", i),
                    A::Sessions(SessionAction::Open(id.clone())),
                    cx,
                )
                .group("chat")
                .flex_none()
                .h(px(32.))
                .gap(px(8.))
                .pl(px(9.))
                .pr(px(4.))
                .when(selected, |d| d.bg(tone(HOVER)))
                .child(agent(chat.info.agent).when(live, |d| d.text_color(tone(SUCCESS))))
                .when(self.settings.pins.contains(id), |d| {
                    d.child(icon("star").size(px(12.)).text_color(tone(WARNING)))
                })
                .child(div().flex_1().truncate().child(self.title(id)))
                .child(
                    dim(utils::age(chat.info.time))
                        .text_size(px(12.))
                        .group_hover("chat", |d| d.invisible()),
                )
                .child(
                    click(("options", i), menu.clone(), cx)
                        .absolute()
                        .right(px(1.))
                        .h(px(22.))
                        .w(px(24.))
                        .justify_center()
                        .invisible()
                        .group_hover("chat", |d| d.visible())
                        .child(icon("ellipsis")),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |v, _, w, cx| v.pointer_action(menu.clone(), w, cx)),
                ),
            );
        }
        if count == 0 {
            list = list.child(
                div()
                    .text_color(tone(MUTED))
                    .child(if self.sessions.show_archived {
                        "No archived sessions"
                    } else {
                        "No sessions yet"
                    })
                    .text_center()
                    .mt(px(20.)),
            )
        }
        panel().h_full().child(top).child(bar).child(list)
    }
    pub(in crate::app::ui) fn session_page(&self, id: &str, cx: &Cx) -> Div {
        let top = strip()
            .id(("session-strip", self.picker.mode.is_some() as usize))
            .child(agent(self.settings.agent))
            .child(div().truncate().flex_1().child(self.title(id)))
            .when(
                self.sessions.split && matches!(self.page, Page::File(_)),
                |d| {
                    d.child(tool(
                        "plus",
                        "Attach current file and line",
                        A::Sessions(SessionAction::Attach),
                        cx,
                    ))
                },
            )
            .when(self.page != Page::Review, |d| {
                d.child(tool("review", "Review changes", A::Review, cx))
            })
            .when(self.split_visible(), |d| {
                d.child(tool(
                    "panel-right-close",
                    "Hide session",
                    A::Sessions(SessionAction::Split),
                    cx,
                ))
            })
            .child(tool(
                "ellipsis",
                "Manage session",
                A::Pick(Picker::Session(id.into())),
                cx,
            ));
        let term = self.terminal(id);
        panel()
            .h_full()
            .child(top)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .bg(tone(TERM_BG))
                    .p(px(10.))
                    .children(term.cloned()),
            )
            .when(term.is_none_or(|t| t.read(cx).ended()), |d| {
                d.child(
                    row()
                        .p(px(10.))
                        .gap(px(9.))
                        .child(dim("Session ended"))
                        .child(button(
                            "resume",
                            "Reopen",
                            A::Sessions(SessionAction::Open(id.into())),
                            cx,
                        )),
                )
            })
    }
}
