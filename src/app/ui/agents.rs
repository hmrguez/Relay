mod attachments;
mod composer;
mod indicator;
mod transcript;
use super::*;
use indicator::Indicator;
impl Ide {
    pub(in crate::app::ui) fn agent_panel(&self, cx: &Cx) -> Div {
        let prefs = cx.global::<Preferences>();
        let compose = if prefs.only_agent.is_some() {
            "New Session"
        } else {
            "Choose Agent"
        };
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
            .child(tool("compose", compose, A::new_session(prefs), cx))
            .child(tool(
                "panel-left-close",
                "Hide Sessions",
                A::Panel(Panel::Agents),
                cx,
            ));
        let bar = row()
            .h(px(46.))
            .px(px(12.))
            .gap(px(4.))
            .flex_none()
            .children([("Recent", false), ("Archived", true)].map(|(label, on)| {
                compact_tab(
                    label,
                    on == self.sessions.show_archived,
                    A::Sessions(SessionAction::ToggleArchived),
                    cx,
                )
            }));
        let indices = self.sessions.visible_rows(&self.settings, prefs);
        let list = col().flex_1().px(px(7.));
        let list = if indices.is_empty() {
            list.child(
                dim(if self.sessions.show_archived {
                    "No archived sessions"
                } else {
                    "No sessions yet"
                })
                .text_center()
                .mt(px(20.)),
            )
        } else {
            list.child(
                uniform_list(
                    "chats",
                    indices.len(),
                    cx.processor(move |v, r: std::ops::Range<usize>, _, cx| {
                        r.map(|j| v.chat_row(indices[j], cx)).collect::<Vec<_>>()
                    }),
                )
                .flex_1()
                .w_full(),
            )
        };
        panel().h_full().child(top).child(bar).child(list)
    }
    fn chat_row(&self, i: usize, cx: &Cx) -> Stateful<Div> {
        let chat = &self.sessions.chats[i];
        let id = &chat.info.id;
        let title = self.settings.names.get(id).unwrap_or(&chat.info.title);
        let title = if title.is_empty() {
            "New Session".into()
        } else {
            title.clone()
        };
        let selected = self.sessions.last_agent.as_ref() == Some(id);
        let live = chat.terminal.as_ref().is_some_and(|t| !t.read(cx).ended());
        let state = Indicator::for_chat(chat, &self.settings, cx);
        let menu = A::Pick(Picker::Session(id.clone()));
        click(
            ("chat", i),
            A::Sessions(SessionAction::Open(id.clone())),
            cx,
        )
        .group("chat")
        .w_full()
        .debug_selector(|| format!("chat-{i}"))
        .flex_none()
        .h(px(cx
            .global::<Preferences>()
            .behavior
            .session_height
            .into()))
        .gap(px(8.))
        .pl(px(5.))
        .pr(px(4.))
        .when(selected, |d| {
            d.bg(tone(HOVER))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tone(LINK))
        })
        .child(agent(chat.info.agent).when(live, |d| d.text_color(tone(SUCCESS))))
        .when(self.settings.pins.contains(id), |d| {
            d.child(icon("star").size(px(12.)).text_color(tone(WARNING)))
        })
        .child(fitted(title.clone(), false))
        .children(state.view(cx))
        .map(|d| self.full_label(d, format!("{title}  ·  {}", state.label())))
        .when(cx.global::<Preferences>().behavior.session_time, |d| {
            d.child(
                dim(utils::age(chat.info.time))
                    .text_size(px(12.))
                    .group_hover("chat", |d| d.invisible()),
            )
        })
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
        )
    }
    pub(in crate::app::ui) fn session_page(&self, id: &str, height: f32, cx: &Cx) -> Div {
        let chat = self.sessions.chats.iter().find(|c| c.info.id == id);
        let state = chat.map(|c| Indicator::for_chat(c, &self.settings, cx));
        let style = cx.global::<Preferences>().behavior.terminal_style();
        let dock = style.line_height * 8. + 21.;
        let available = chat
            .filter(|c| c.has_transcript(cx) && (c.composer.is_some() || height >= dock + 160.));
        let rich = available.filter(|c| !c.transcript.terminal_only);
        let top = strip()
            .id(("session-strip", self.picker.mode.is_some() as usize))
            .when_some(chat, |d, c| d.child(agent(c.info.agent)))
            .when_some(state, |d, state| {
                d.when_some(state.view(cx), |d, marker| {
                    d.child(
                        marker
                            .id("activity")
                            .tooltip(move |w, cx| Tooltip::new(state.label()).build(w, cx)),
                    )
                })
            })
            .child(fitted(self.title(id), false))
            .when_some(available, |d, _| {
                let (glyph, tip) = if rich.is_some() {
                    ("square-terminal", "Show full terminal")
                } else {
                    ("book-open", "Show Markdown conversation")
                };
                d.child(
                    tool(
                        glyph,
                        tip,
                        A::Sessions(SessionAction::ToggleTranscript(id.into())),
                        cx,
                    )
                    .debug_selector(|| "toggle-transcript".into()),
                )
            })
            .when(
                self.sessions.split && matches!(self.page, Page::File(_)),
                |d| {
                    d.child(tool(
                        "attach",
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
        let term = chat.and_then(|c| c.terminal.as_ref());
        panel()
            .h_full()
            .child(top)
            .when_some(rich, |d, c| {
                d.child(self.conversation(c, cx))
                    .when_some(c.draft(cx), |d, draft| {
                        d.child(self.composer(c, draft, height, cx))
                    })
            })
            .when(
                rich.is_none_or(|c| c.composer.is_none() && term.is_some()),
                |panel| {
                    panel.child(
                        div()
                            .map(|d| {
                                if rich.is_some() {
                                    d.flex_none()
                                        .h(px(dock))
                                        .border_t_1()
                                        .border_color(tone(EDGE))
                                } else {
                                    d.flex_1()
                                }
                            })
                            .debug_selector(|| "agent-terminal".into())
                            .min_h_0()
                            .bg(tone(TERM_BG))
                            .p(px(10.))
                            .children(term.cloned()),
                    )
                },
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
