use super::super::transcript_test::open_session;
use super::{Agent, Transcript, editor, fs, terminal};
use gpui::{
    Modifiers, ScrollDelta, ScrollWheelEvent, TestAppContext, VisualTestContext, point, px,
};
use std::io::Write;
use terminal::{Activity::*, AgentEvent::*};

#[gpui::test]
fn live_reply_is_repainted_in_place_then_replaced_by_saved_markdown(cx: &mut TestAppContext) {
    let (root, ide, cx) = open_session(cx);
    let term = cx.update(|_, cx| ide.read(cx).terminal("session").unwrap().clone());
    let output = |cx: &mut VisualTestContext, bytes: &[u8]| {
        cx.update(|w, cx| {
            ide.update(cx, |v, cx| {
                term.read(cx).simulate_output(bytes);
                v.agent_event(&term, &Output, w, cx);
            })
        });
        cx.run_until_parked();
    };
    let append = |cx: &mut VisualTestContext, json: &str| {
        let path = root.path().join("chat.jsonl");
        let mut file = fs::OpenOptions::new().append(true).open(path).unwrap();
        writeln!(file, "{json}").unwrap();
        cx.update(|_, cx| ide.update(cx, |v, cx| v.refresh_transcript(cx)));
        cx.run_until_parked();
    };
    let frame = "❯ question\r\n⏺ Hell\r\n\r\n✻ Working…\r\n❯ \r\n  esc to interrupt";
    output(cx, frame.as_bytes());
    assert!(cx.debug_bounds("message-2").is_none());
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| v.agent_event(&term, &Status(Working), w, cx));
    });
    output(cx, b"");
    assert!(cx.debug_bounds("message-2").is_some());
    assert!(cx.debug_bounds("copy-message-2").is_none());
    append(cx, r#"{"type":"user","message":{"content":"question"}}"#);
    output(cx, b"\x1b[2;7Ho \x1b[1mwor\x1b[0m");
    output(cx, b"\x1b[2;9Hworld");
    output(cx, b"\x1b[2;9Hworld");
    cx.update(|_, cx| {
        let view = &ide.read(cx).sessions.chats[0].transcript;
        assert_eq!(view.messages.len(), 3);
        assert_eq!(view.list.as_ref().unwrap().item_count(), 4);
        assert_eq!(view.live.as_ref().unwrap().text.as_ref(), "Hello world");
        assert!(view.at_bottom());
    });
    append(
        cx,
        r#"{"type":"assistant","message":{"content":"Hello **world**!"}}"#,
    );
    output(cx, b"\x1b[2;14H!");
    cx.update(|_, cx| {
        let view = &ide.read(cx).sessions.chats[0].transcript;
        assert!(view.live.is_none());
        assert_eq!(view.messages.len(), 4);
        assert_eq!(view.list.as_ref().unwrap().item_count(), 4);
    });
    let copy = cx.debug_bounds("copy-message-3").unwrap().center();
    cx.simulate_click(copy, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(
        cx.read_from_clipboard().unwrap().text().unwrap(),
        "Hello **world**!"
    );
}

#[gpui::test]
fn codex_can_preview_before_indexing_and_clears_on_failure(cx: &mut TestAppContext) {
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
            v.agent_event(&term, &Status(Working), w, cx);
            v.agent_event(&term, &Output, w, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let chat = &v.sessions.chats[0];
            let term = chat.terminal.clone().unwrap();
            assert!(chat.has_transcript(cx));
            assert!(chat.transcript.messages.is_empty());
            assert_eq!(
                chat.transcript.live.as_ref().unwrap().blocks[0].kind,
                editor::markdown::Kind::Heading(2)
            );
            v.agent_event(&term, &Status(Error), w, cx);
            assert!(!v.sessions.chats[0].has_transcript(cx));
        })
    });
}

#[gpui::test]
fn queued_updates_cannot_resurrect_a_saved_reply(cx: &mut TestAppContext) {
    let (_root, ide, cx) = open_session(cx);
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let term = v.terminal("session").unwrap().clone();
            v.agent_event(&term, &Status(Working), w, cx);
            for text in ["one", "one two", "one two three"] {
                term.read(cx)
                    .simulate_output(format!("\x1b[2J\x1b[H⏺ {text}\r\n❯ ").as_bytes());
                v.agent_event(&term, &Output, w, cx);
            }
            let view = &mut v.sessions.chats[0].transcript;
            assert_eq!(view.latest().unwrap().as_ref(), "one two three");
            view.append(
                vec![
                    crate::project::Message {
                        offset: 1000,
                        user: false,
                        text: "one **two** three".into(),
                    }
                    .into(),
                ],
                false,
            );
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        let view = &ide.read(cx).sessions.chats[0].transcript;
        assert!(view.latest().is_none());
        assert_eq!(view.list.as_ref().unwrap().item_count(), 3);
    });
}

#[gpui::test]
fn long_stream_uses_scrollable_rows_and_keeps_the_reading_position(cx: &mut TestAppContext) {
    let (_root, ide, cx) = open_session(cx);
    let term = cx.update(|_, cx| ide.read(cx).terminal("session").unwrap().clone());
    let frame = |cx: &mut VisualTestContext, n: usize| {
        cx.update(|w, cx| {
            ide.update(cx, |v, cx| {
                let mut rows = if n == 0 {
                    "⏺ - item 0\r\n".to_string()
                } else {
                    String::new()
                };
                for i in n.max(1)..n + 20 {
                    rows.push_str(&format!("  - item {i}\r\n"));
                }
                term.read(cx)
                    .simulate_output(format!("\x1b[2J\x1b[H{rows}❯ ").as_bytes());
                if n == 0 {
                    v.agent_event(&term, &Status(Working), w, cx);
                }
                v.agent_event(&term, &Output, w, cx);
            })
        });
        cx.run_until_parked();
    };
    for n in [0, 10, 20, 30, 40] {
        frame(cx, n);
    }
    let list = cx.update(|_, cx| {
        let view = &ide.read(cx).sessions.chats[0].transcript;
        view.list.clone().unwrap()
    });
    assert_eq!(list.item_count(), 62);
    let bottom = cx.debug_bounds("message-61").unwrap().bottom();
    assert_eq!(bottom + px(6.), list.viewport_bounds().bottom());
    assert_eq!(list.logical_scroll_top().item_ix, 62);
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
    frame(cx, 50);
    assert_eq!(list.logical_scroll_top().item_ix, 15);
    assert_eq!(list.item_count(), 72);
    let source = (0..70)
        .map(|i| format!("- item **{i}**\n"))
        .collect::<String>();
    cx.update(|_, cx| {
        ide.update(cx, |v, cx| {
            let view = &mut v.sessions.chats[0].transcript;
            view.append(
                vec![
                    crate::project::Message {
                        offset: 1000,
                        user: false,
                        text: source.as_str().into(),
                    }
                    .into(),
                ],
                false,
            );
            cx.notify();
        })
    });
    cx.run_until_parked();
    assert_eq!(list.item_count(), 72);
    assert_eq!(list.logical_scroll_top().item_ix, 15);
    assert_eq!(list.logical_scroll_top().offset_in_item, px(5.));
    let jump = cx.debug_bounds("scroll-to-bottom").unwrap().center();
    cx.simulate_click(jump, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(list.logical_scroll_top().item_ix, list.item_count());
    let at = cx.debug_bounds("copy-message-2").unwrap().center();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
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
    assert_eq!(view.list().item_count(), 2000);
    assert_eq!(view.saved_at(0).unwrap().1.message.offset, 1);
    assert_eq!(view.saved_at(1999).unwrap().1.message.offset, 200);
    assert!(view.saved_at(2000).is_none());
}
