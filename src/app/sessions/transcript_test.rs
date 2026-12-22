use super::{Agent, Chat, Ide, Preferences, Session, Terminal, fs, terminal};
use gpui::{AppContext, px, size};
use gpui::{Modifiers, TestAppContext};

#[gpui::test]
fn markdown_and_terminal_share_the_same_session(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        cx.set_global(prefs);
    });
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("chat.jsonl");
    fs::write(&path, concat!(
        r#"{"type":"user","message":{"content":"Review changes"}}"#, "\n",
        r###"{"type":"assistant","message":{"content":[{"type":"text","text":"## Summary\n\n**Done** with `cargo`.\n\n- [x] Tested"}]}}"###, "\n",
    )).unwrap();
    let mut entity = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            let info = Session {
                id: "session".into(),
                title: "Test".into(),
                agent: Agent::Claude,
                time: 1,
                created: 1,
                log: Some(path.clone()),
            };
            let mut chat = Chat::new(info, false);
            chat.terminal = Some(Terminal::spawn(root.path(), "/bin/cat", &[], cx).unwrap());
            v.sessions.chats.push(chat);
            v.session("session".into(), w, cx);
            v.ready = true;
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    let ide = entity.unwrap();
    cx.simulate_resize(size(px(1000.), px(750.)));
    cx.run_until_parked();
    let term = cx.update(|_, cx| ide.read(cx).terminal("session").unwrap().clone());
    let prompt = cx.debug_bounds("message-0").expect("prompt");
    let reply = cx.debug_bounds("message-1").expect("reply");
    assert!(prompt.bottom() <= reply.top());
    assert!(reply.size.height > px(70.), "{reply:?}");
    let copy = cx
        .debug_bounds("copy-message-1")
        .expect("copy action")
        .center();
    cx.simulate_click(copy, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("## Summary\n\n**Done** with `cargo`.\n\n- [x] Tested")
    );
    let height =
        |cx: &mut gpui::VisualTestContext| cx.debug_bounds("agent-terminal").unwrap().size.height;
    let dock = height(cx);
    let toggle = |cx: &mut gpui::VisualTestContext| {
        let at = cx.debug_bounds("toggle-transcript").unwrap().center();
        cx.simulate_mouse_move(at, None, Modifiers::default());
        cx.simulate_click(at, Modifiers::default());
        cx.run_until_parked();
    };
    toggle(cx);
    assert!(height(cx) > dock);
    toggle(cx);
    assert_eq!(height(cx), dock);
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert!(v.terminal("session") == Some(&term));
            assert!(term.read(cx).focus.is_focused(w));
            v.agent_event(
                &term,
                &terminal::AgentEvent::Status(terminal::Activity::Blocked),
                w,
                cx,
            );
        });
    });
    cx.run_until_parked();
    assert!(height(cx) > dock);
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            v.agent_event(
                &term,
                &terminal::AgentEvent::Status(terminal::Activity::Working),
                w,
                cx,
            );
        });
    });
    cx.run_until_parked();
    assert_eq!(height(cx), dock);
}
