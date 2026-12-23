use super::super::transcript_test::open_session;
use super::{Agent, Transcript, editor, fs, terminal};
use gpui::{Modifiers, TestAppContext, VisualTestContext};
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
        assert_eq!(
            view.live.as_ref().unwrap().message.text.as_ref(),
            "Hello world"
        );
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
            let chat = &v.sessions.chats[0];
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
