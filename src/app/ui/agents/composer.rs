use super::*;
use crate::app::ui::markdown::reading::WIDTH;
use sessions::{Chat, ClaudePanel, Composer};
use terminal::Activity;

impl Ide {
    pub(super) fn composer(&self, chat: &Chat, draft: &Composer, height: f32, cx: &Cx) -> Div {
        let busy = chat.busy();
        let blocked = chat.activity == Activity::Blocked;
        let compact = height < 220.;
        let can_send = !blocked
            && draft.attachments.preparing == 0
            && (!draft.attachments.files.is_empty()
                || !draft.input.read(cx).value().trim().is_empty());
        let action = if busy {
            "Stop response"
        } else {
            "Send message"
        };
        let send = button_control(row().id("send-prompt"))
            .debug_selector(|| "send-prompt".into())
            .size(px(28.))
            .flex_none()
            .rounded_full()
            .justify_center()
            .bg(tone(INK))
            .when(!busy && !can_send, |d| d.opacity(0.35))
            .when(busy || can_send, |d| {
                d.cursor_pointer().hover(|d| d.opacity(0.85))
            })
            .child(
                icon(if busy { "stop" } else { "arrow-up" })
                    .size(px(16.))
                    .text_color(tone(BG)),
            )
            .tooltip(move |w, cx| Tooltip::new(action).build(w, cx))
            .on_click(cx.listener(move |v, _, w, cx| {
                if busy {
                    v.interrupt_prompt(cx)
                } else {
                    v.send_prompt(w, cx)
                }
            }));
        let (label, title) = if blocked {
            ("Review request".to_owned(), ClaudePanel::Request)
        } else if busy {
            let progress = draft.screen.progress.unwrap_or("Working");
            let elapsed = draft.started.map_or(0, |start| start.elapsed().as_secs());
            (format!("{progress} · {elapsed}s"), ClaudePanel::Activity)
        } else if chat.activity == Activity::Error {
            ("View error".into(), ClaudePanel::Terminal)
        } else if !draft.screen.ready {
            ("Check terminal".into(), ClaudePanel::Terminal)
        } else {
            ("This computer".into(), ClaudePanel::Terminal)
        };
        let context = button_control(row().id("claude-live"))
            .debug_selector(|| "claude-live".into())
            .min_w_0()
            .flex_shrink()
            .gap(px(6.))
            .px(px(6.))
            .h(px(26.))
            .rounded(px(7.))
            .cursor_pointer()
            .hover(|d| d.bg(tone(HOVER)))
            .when(blocked, |d| d.text_color(tone(WARNING)))
            .child(
                icon(if busy || blocked {
                    "square-terminal"
                } else {
                    "laptop"
                })
                .size(px(14.)),
            )
            .child(div().truncate().child(label))
            .tooltip(|w, cx| Tooltip::new("Show live Claude terminal").build(w, cx))
            .on_click(cx.listener(move |v, _, w, cx| v.live_panel(Some(title), w, cx)));
        let strip = row()
            .mx(px(10.))
            .min_w_0()
            .h(px(34.))
            .flex_none()
            .rounded_t(px(14.))
            .bg(tone(RAISED))
            .px(px(5.))
            .gap(px(8.))
            .child(context)
            .child(
                row()
                    .flex_1()
                    .gap(px(5.))
                    .child(icon("folder").size(px(14.)))
                    .child(fitted(name(&self.root), true)),
            );
        let controls = row()
            .gap(px(5.))
            .flex_none()
            .child(self.add_files(draft, cx))
            .child(fitted(
                draft.screen.mode.unwrap_or("Claude Code").into(),
                false,
            ))
            .children([ClaudePanel::Usage, ClaudePanel::Model].map(|panel| {
                let enabled = !busy && !blocked;
                let label = panel.button_label(chat).to_owned();
                let command = panel.command().unwrap();
                button_control(row().id(command))
                    .debug_selector(move || command.to_string())
                    .h(px(26.))
                    .px(px(5.))
                    .rounded(px(7.))
                    .min_w_0()
                    .when(panel == ClaudePanel::Usage, |d| d.flex_none())
                    .gap(px(4.))
                    .child(div().truncate().child(label.clone()))
                    .when(panel == ClaudePanel::Model, |d| d.child(down()))
                    .when(enabled, |d| {
                        d.cursor_pointer().hover(|d| d.bg(tone(SELECTED))).on_click(
                            cx.listener(move |v, _, w, cx| v.live_panel(Some(panel), w, cx)),
                        )
                    })
                    .when(!enabled, |d| d.opacity(0.5))
                    .tooltip(move |w, cx| {
                        let hint = if enabled {
                            command
                        } else {
                            "Available when Claude is idle"
                        };
                        Tooltip::new(format!("{label} · {hint}")).build(w, cx)
                    })
            }))
            .child(send);
        let paste = draft.input.clone();
        let field = div()
            .capture_action(
                cx.listener(move |v, _: &gpui_component::input::Paste, w, cx| {
                    if v.paste_attachment(paste.clone(), w, cx) {
                        cx.stop_propagation();
                    } else {
                        cx.propagate();
                    }
                }),
            )
            .min_h_0()
            .id("draft-scroll")
            .overflow_y_scroll()
            .px(px(4.))
            .debug_selector(|| "claude-input".into())
            .child(
                Input::new(&draft.input)
                    .appearance(false)
                    .bordered(false)
                    .focus_bordered(false)
                    .p_0()
                    .text_size(px(14.))
                    .line_height(px(20.)),
            );
        let input = draft.input.clone();
        let body = col()
            .id("claude-drop")
            .drag_over::<ExternalPaths>(|s, _, _, _| s.border_color(tone(LINK)).bg(tone(SELECTION)))
            .on_drop(cx.listener(move |v, paths: &ExternalPaths, w, cx| {
                v.attach_files(&input, paths.paths(), None, w, cx)
            }))
            .rounded(px(18.))
            .border_1()
            .border_color(tone(EDGE))
            .bg(tone(MENU))
            .gap(px(6.))
            .p(px(9.))
            .children(self.attachment_row(draft, cx))
            .child(field)
            .child(controls);
        col()
            .items_center()
            .flex_none()
            .px(px(if compact { 5. } else { 12. }))
            .pb(px(if compact { 4. } else { 12. }))
            .text_size(px(12.))
            .text_color(tone(MUTED))
            .child(
                col()
                    .w_full()
                    .max_w(px(WIDTH + 32.))
                    .max_h(px((height - 51.).max(76.)))
                    .when(!compact || busy || blocked || !draft.screen.ready, |d| {
                        d.child(strip)
                    })
                    .child(body),
            )
    }

    pub(in crate::app::ui) fn claude_panel(&self, cx: &Cx) -> Option<Div> {
        let id = self.visible_chat()?;
        let chat = self.sessions.chats.iter().find(|c| c.info.id == id)?;
        let title = chat.draft(cx)?.panel?.title();
        let term = chat.terminal.clone()?;
        Some(
            backdrop().child(
                panel()
                    .w(relative(0.92))
                    .max_w(px(940.))
                    .h(relative(0.86))
                    .max_h(px(720.))
                    .shadow_lg()
                    .border_color(tone(EDGE))
                    .child(
                        strip()
                            .child(agent(Agent::Claude))
                            .child(heading(title))
                            .child(spacer())
                            .when(chat.busy(), |d| {
                                d.child(
                                    button_control(row().id("interrupt"))
                                        .cursor_pointer()
                                        .gap(px(5.))
                                        .child(icon("stop"))
                                        .child("Stop")
                                        .on_click(
                                            cx.listener(|v, _, _, cx| v.interrupt_prompt(cx)),
                                        ),
                                )
                            })
                            .child(
                                button_control(row().id("return-chat"))
                                    .debug_selector(|| "return-chat".into())
                                    .size(px(28.))
                                    .rounded_full()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|s| s.bg(tone(HOVER)))
                                    .child(icon("close"))
                                    .tooltip(|w, cx| Tooltip::new("Back to chat").build(w, cx))
                                    .on_click(cx.listener(|v, _, w, cx| v.live_panel(None, w, cx))),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .p(px(10.))
                            .bg(tone(TERM_BG))
                            .child(term),
                    ),
            ),
        )
    }
}
