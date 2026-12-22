use super::super::markdown::reading;
use super::*;
use sessions::Chat;

impl Ide {
    pub(super) fn conversation(&self, chat: &Chat, cx: &Cx) -> Div {
        let Some(state) = &chat.transcript.list else {
            return div().flex_1().min_h_0();
        };
        let id = chat.info.id.clone();
        let render = cx.processor(move |ide, i: usize, w, cx| {
            let Some(chat) = ide.sessions.chats.iter().find(|c| c.info.id == id) else {
                return div().into_any_element();
            };
            let turn = &chat.transcript.messages[i];
            let msg = &turn.message;
            let key = SharedString::from(format!("reply-{id}-{}", msg.offset));
            let raw = msg.text.clone();
            let copy = row()
                .id("copy-markdown")
                .debug_selector(move || format!("copy-message-{i}"))
                .size(px(24.))
                .justify_center()
                .rounded(px(5.))
                .cursor_pointer()
                .hover(|d| d.bg(tone(HOVER)))
                .tooltip(|w, cx| Tooltip::new("Copy Markdown").build(w, cx))
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(raw.to_string()));
                })
                .child(icon("copy").size(px(13.)));
            let body = w.with_id(key.clone(), |w| reading::message(&turn.blocks, w, cx));
            let block = col()
                .id(key)
                .debug_selector(move || format!("message-{i}"))
                .w_full()
                .max_w(px(reading::WIDTH))
                .gap(px(9.))
                .when(msg.user, |d| {
                    d.bg(tone(RAISED)).rounded(px(11.)).px(px(15.)).py(px(10.))
                })
                .child(
                    row()
                        .gap(px(7.))
                        .when(!msg.user, |d| d.child(agent(chat.info.agent)))
                        .child(heading(if msg.user {
                            "You"
                        } else {
                            chat.info.agent.label()
                        }))
                        .child(spacer())
                        .child(copy),
                )
                .child(body);
            row()
                .w_full()
                .justify_center()
                .px(px(20.))
                .py(px(12.))
                .whitespace_normal()
                .text_size(px(14.))
                .line_height(px(22.))
                .child(block)
                .into_any_element()
        });
        div()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .child(list(state.clone(), render).size_full())
    }
}
