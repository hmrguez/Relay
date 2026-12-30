use super::super::transcript_test::{click, hover, open_session};
use super::{Agent, Transcript, fs, terminal};
use gpui::{
    Modifiers, ScrollDelta, ScrollWheelEvent, TestAppContext, VisualTestContext, point, px,
};
use std::io::Write;
use terminal::{Activity, AgentEvent};

#[gpui::test]
fn session_markdown_waits_for_the_logged_reply(cx: &mut TestAppContext) {
    let (root, ide, cx) = open_session(cx);
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let term = v.terminal("session").unwrap().clone();
            v.agent_event(&term, &AgentEvent::Status(Activity::Working), w, cx);
            term.read(cx).simulate_output(
                "❯ question\r\n⏺ Hello world\r\n\r\n✻ Working…\r\n❯ \r\n  esc to interrupt"
                    .as_bytes(),
            );
            v.refresh_transcript(cx);
        })
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("message-2").is_none());

    writeln!(
        fs::OpenOptions::new()
            .append(true)
            .open(root.path().join("chat.jsonl"))
            .unwrap(),
        r#"{{"type":"assistant","message":{{"content":"Hello **world**!"}}}}"#
    )
    .unwrap();
    cx.update(|_, cx| ide.update(cx, |v, cx| v.refresh_transcript(cx)));
    cx.run_until_parked();
    hover(cx, "message-2");
    click(cx, "copy-message-2");
    assert_eq!(
        cx.read_from_clipboard().unwrap().text().unwrap(),
        "Hello **world**!"
    );
    assert!(cx.debug_bounds("message-3").is_none());
}

#[gpui::test]
fn codex_keeps_the_full_terminal_until_a_reply_is_logged(cx: &mut TestAppContext) {
    let (_root, ide, cx) = open_session(cx);
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let chat = &mut v.sessions.chats[0];
            chat.composer = None;
            chat.pending = true;
            chat.info.agent = Agent::Codex;
            chat.info.log = None;
            chat.transcript = Transcript::default();
            let term = chat.terminal.clone().unwrap();
            term.read(cx).simulate_output(
                "\x1b[2m• \x1b[22m## Hello\r\n\r\n› \r\n  esc to interrupt".as_bytes(),
            );
            v.agent_event(&term, &AgentEvent::Status(Activity::Working), w, cx);
            v.refresh_transcript(cx);
        })
    });
    cx.run_until_parked();
    assert!(!cx.update(|_, cx| ide.read(cx).sessions.chats[0].has_transcript(cx)));
    assert!(cx.debug_bounds("agent-terminal").unwrap().size.height > px(400.));
}

#[gpui::test]
fn long_saved_reply_keeps_the_reading_position_on_append(cx: &mut TestAppContext) {
    let (_root, ide, cx) = open_session(cx);
    let append = |cx: &mut VisualTestContext, offset, text: &str| {
        cx.update(|_, cx| {
            ide.update(cx, |v, cx| {
                let message = crate::project::Message {
                    offset,
                    user: false,
                    text: text.into(),
                };
                v.sessions.chats[0]
                    .transcript
                    .append(vec![message.into()], false);
                cx.notify();
            })
        });
        cx.run_until_parked();
    };
    let source = (0..70)
        .map(|i| format!("- item **{i}**\n"))
        .collect::<String>();
    append(cx, 1000, &source);
    let list = cx.update(|_, cx| {
        let view = &ide.read(cx).sessions.chats[0].transcript;
        view.list.clone().unwrap()
    });
    assert_eq!(list.item_count(), 72);
    assert_eq!(list.logical_scroll_top().item_ix, 72);
    assert!(cx.debug_bounds("scroll-to-bottom").is_none());
    let scroll = |cx: &mut VisualTestContext, position, delta| {
        cx.simulate_event(ScrollWheelEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
            ..Default::default()
        });
        cx.run_until_parked();
    };
    scroll(cx, list.viewport_bounds().center(), 80.);
    let jump = cx.debug_bounds("scroll-to-bottom").unwrap().center();
    assert_eq!(jump.x, list.viewport_bounds().center().x);
    scroll(cx, jump, -100.);
    assert_eq!(list.logical_scroll_top().item_ix, list.item_count());
    list.scroll_to(gpui::ListOffset {
        item_ix: 15,
        offset_in_item: px(5.),
    });
    append(cx, 2000, "Next reply");
    assert_eq!(list.item_count(), 73);
    assert_eq!(list.logical_scroll_top().item_ix, 15);
    assert_eq!(list.logical_scroll_top().offset_in_item, px(5.));
    let jump = cx.debug_bounds("scroll-to-bottom").unwrap().center();
    cx.simulate_click(jump, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(list.logical_scroll_top().item_ix, list.item_count());
    hover(cx, "message-69");
    click(cx, "copy-message-2");
    assert_eq!(cx.read_from_clipboard().unwrap().text().unwrap(), source);
}

#[test]
fn history_limit_trims_whole_messages_and_reindexes_rows() {
    let turn = |offset| {
        crate::project::Message {
            offset,
            user: false,
            text: "- test\n".repeat(10).into(),
        }
        .into()
    };
    let mut view = Transcript::default();
    view.append((0..200).map(turn).collect(), true);
    view.append(vec![turn(200)], false);
    assert_eq!(view.saved_rows(), 2000);
    assert_eq!(view.list.as_ref().unwrap().item_count(), 2000);
    assert_eq!(view.saved_at(0).unwrap().1.message.offset, 1);
    assert_eq!(view.saved_at(1999).unwrap().1.message.offset, 200);
    assert!(view.saved_at(2000).is_none());
}
