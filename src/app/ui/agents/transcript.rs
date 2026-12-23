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
            let Some((message_index, turn)) = chat.transcript.saved_at(i) else {
                let index = i - chat.transcript.saved_rows();
                let Some(live) = &chat.transcript.live else {
                    return div().into_any_element();
                };
                let key = SharedString::from(format!("stream-{id}-{index}"));
                let body = w.with_id(key.clone(), |w| {
                    live.prepared[index].live_row(&live.blocks, index, w, cx)
                });
                return row()
                    .w_full()
                    .justify_center()
                    .px(px(20.))
                    .when(index == 0, |d| d.pt(px(6.)))
                    .when(index + 1 == live.blocks.len(), |d| d.pb(px(6.)))
                    .whitespace_normal()
                    .text_size(px(14.))
                    .line_height(px(22.))
                    .child(
                        col()
                            .id(key)
                            .debug_selector(move || format!("message-{i}"))
                            .w_full()
                            .max_w(px(reading::WIDTH))
                            .child(body),
                    )
                    .into_any_element();
            };
            let index = i - turn.start;
            let last = index + 1 == turn.rows();
            let msg = &turn.message;
            let key = SharedString::from(format!("reply-{id}-{}-{index}", msg.offset));
            let raw = msg.text.clone();
            let copy = row()
                .id("copy-markdown")
                .debug_selector(move || format!("copy-message-{message_index}"))
                .flex_none()
                .size(px(20.))
                .justify_center()
                .rounded(px(5.))
                .cursor_pointer()
                .hover(|d| d.bg(tone(HOVER)))
                .tooltip(|w, cx| Tooltip::new("Copy Markdown").build(w, cx))
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(raw.to_string()));
                })
                .child(icon("copy").size(px(11.)));
            let body = w.with_id(key.clone(), |w| {
                if turn.rows() == 1 {
                    reading::message(&turn.blocks, w, cx)
                } else {
                    reading::message_row(&turn.blocks, index, w, cx)
                }
            });
            let block = row()
                .id(key)
                .debug_selector(move || format!("message-{i}"))
                .items_end()
                .gap(px(8.))
                .when(!msg.user, |d| d.w_full())
                .when(msg.user, |d| {
                    d.max_w(relative(0.9))
                        .my(px(6.))
                        .bg(tone(RAISED))
                        .rounded(px(11.))
                        .pl(px(12.))
                        .pr(px(7.))
                        .py(px(6.))
                })
                .child(body.w_auto().flex_auto())
                .when_else(last, |d| d.child(copy), |d| d.pr(px(28.)));
            row()
                .w_full()
                .justify_center()
                .px(px(20.))
                .when(index == 0, |d| d.pt(px(6.)))
                .when(last, |d| d.pb(px(6.)))
                .whitespace_normal()
                .text_size(px(14.))
                .line_height(px(22.))
                .child(
                    row()
                        .w_full()
                        .max_w(px(reading::WIDTH))
                        .justify_end()
                        .child(block),
                )
                .into_any_element()
        });
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .child(list(state.clone(), render).size_full())
            .when(!chat.transcript.at_bottom(), |d| {
                d.child(scroll_to_bottom(state.clone(), cx))
            })
    }
}

fn scroll_to_bottom(state: ListState, cx: &Cx) -> Div {
    let button = button_control(row().id("scroll-to-bottom"))
        .debug_selector(|| "scroll-to-bottom".into())
        .block_mouse_except_scroll()
        .size(px(30.))
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(tone(EDGE))
        .bg(tone(RAISED))
        .shadow_sm()
        .cursor_pointer()
        .hover(|d| d.bg(tone(HOVER)))
        .active(|d| d.bg(tone(SELECTED)))
        .tooltip(|w, cx| Tooltip::new("Scroll to bottom").build(w, cx))
        .child(icon("chevron-down").size(px(16.)).text_color(tone(INK)))
        .on_click(cx.listener(move |_, _, _, cx| {
            state.scroll_to(ListOffset {
                item_ix: state.item_count(),
                offset_in_item: px(0.),
            });
            cx.notify();
        }));
    row()
        .absolute()
        .bottom(px(12.))
        .w_full()
        .justify_center()
        .child(button)
}
