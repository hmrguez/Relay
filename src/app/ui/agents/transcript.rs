use super::super::markdown::reading;
use super::*;
use sessions::Chat;

impl Ide {
    pub(super) fn conversation(&self, chat: &Chat, cx: &Cx) -> Div {
        let Some(state) = &chat.transcript.list else {
            return div().flex_1().min_h_0();
        };
        let id = chat.info.id.clone();
        let hover_key = SharedString::from(format!("message-hover-{id}"));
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
            let body = w.with_id(key.clone(), |w| {
                if turn.rows() == 1 {
                    reading::message(&turn.blocks, w, cx)
                } else {
                    reading::message_row(&turn.blocks, index, w, cx)
                }
            });
            // A long reply spans several list items. Share the hovered row so
            // any of them can reveal the single toolbar below the last one.
            let hovered = w.use_keyed_state(hover_key.clone(), cx, |_, _| None);
            let target = (msg.offset, index);
            let show_toolbar = last
                && hovered
                    .read(cx)
                    .is_some_and(|(offset, _)| offset == msg.offset);
            let block = body
                .debug_selector(move || format!("message-{i}"))
                .w_auto()
                .flex_auto()
                .when(msg.user, |d| {
                    d.bg(tone(RAISED)).rounded(px(11.)).px(px(12.)).py(px(6.))
                });
            let message = row()
                .id(key)
                .relative()
                .when_else(
                    msg.user,
                    |d| d.max_w(relative(0.9)).mt(px(6.)),
                    |d| d.w_full(),
                )
                // Keep the gap and toolbar inside the same hover target.
                .when(last, |d| d.pb(px(26.)))
                .on_hover(move |inside, _, cx| {
                    if *inside || *hovered.read(cx) == Some(target) {
                        hovered.write(cx, inside.then_some(target));
                    }
                })
                .child(block)
                .when(show_toolbar, |d| {
                    d.child(message_toolbar(msg, message_index))
                });
            row()
                .w_full()
                .justify_center()
                .px(px(20.))
                .when(index == 0, |d| d.pt(px(6.)))
                .whitespace_normal()
                .text_size(px(14.))
                .line_height(px(22.))
                .child(
                    row()
                        .w_full()
                        .max_w(px(reading::WIDTH))
                        .justify_end()
                        .child(message),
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

fn message_toolbar(message: &project::Message, index: usize) -> Div {
    let raw = message.text.clone();
    let copy = row()
        .id("copy-markdown")
        .debug_selector(move || format!("copy-message-{index}"))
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
        .child(icon("copy").size(px(12.)));
    row()
        .absolute()
        .bottom_0()
        .when_else(message.user, |d| d.right_0(), |d| d.left_0())
        .gap(px(2.))
        .p(px(1.))
        .bg(tone(RAISED))
        .border_1()
        .border_color(tone(EDGE))
        .rounded(px(7.))
        .shadow_sm()
        .child(copy)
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
