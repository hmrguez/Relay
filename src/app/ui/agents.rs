mod attachments;
mod composer;
mod indicator;
mod list;
mod transcript;
use super::*;
use indicator::Indicator;
impl Ide {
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
