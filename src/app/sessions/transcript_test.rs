use super::{Agent, Chat, Ide, Preferences, Session, Terminal, fs, terminal};
use gpui::{AppContext, px, size};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use std::io::Write;

pub(super) fn open_session(
    cx: &mut TestAppContext,
) -> (tempfile::TempDir, Entity<Ide>, &mut VisualTestContext) {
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
            v.options.preferences_dir = root.path().to_owned();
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
    (root, ide, cx)
}

#[gpui::test]
fn compact_messages_keep_copy_at_the_bottom_right(cx: &mut TestAppContext) {
    let (root, ide, cx) = open_session(cx);
    let long = "Please review these changes. ".repeat(6);
    writeln!(
        fs::OpenOptions::new()
            .append(true)
            .open(root.path().join("chat.jsonl"))
            .unwrap(),
        r#"{{"type":"user","message":{{"content":"{long}"}}}}"#
    )
    .unwrap();
    cx.update(|_, cx| ide.update(cx, |v, cx| v.refresh_transcript(cx)));
    for width in [1400., 700.] {
        cx.simulate_resize(size(px(width), px(750.)));
        cx.run_until_parked();
        let prompt = cx.debug_bounds("message-0").unwrap();
        let reply = cx.debug_bounds("message-1").unwrap();
        let wrapped = cx.debug_bounds("message-2").unwrap();
        assert!(prompt.size.height <= px(40.), "{prompt:?}");
        assert!(wrapped.size.height > prompt.size.height);
        for user in [prompt, wrapped] {
            assert!(user.left() > reply.left(), "{user:?} {reply:?}");
            assert_eq!(user.right(), reply.right());
        }
        for (id, message) in [
            ("copy-message-0", prompt),
            ("copy-message-1", reply),
            ("copy-message-2", wrapped),
        ] {
            let copy = cx.debug_bounds(id).unwrap();
            assert!(copy.size.width < px(24.) && copy.size.height < px(24.));
            let inset = px(0.)..=px(8.);
            assert!(inset.contains(&(message.right() - copy.right())));
            assert!(inset.contains(&(message.bottom() - copy.bottom())));
        }
    }
}

#[gpui::test]
fn markdown_and_terminal_share_the_same_session(cx: &mut TestAppContext) {
    let (_root, ide, cx) = open_session(cx);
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
    let at = cx.debug_bounds("claude-input").unwrap().center();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
    assert!(cx.update(|w, cx| {
        let v = ide.read(cx);
        !v.overlay_active() && v.session_focus("session", cx).unwrap().is_focused(w)
    }));
    cx.simulate_keystrokes("r e v i e w");
    cx.simulate_keystrokes("shift-enter");
    cx.simulate_keystrokes("c h a n g e s");
    cx.run_until_parked();
    let toggle = |cx: &mut VisualTestContext| {
        let at = cx.debug_bounds("toggle-transcript").unwrap().center();
        cx.simulate_mouse_move(at, None, Modifiers::default());
        cx.simulate_click(at, Modifiers::default());
        cx.run_until_parked();
    };
    toggle(cx);
    assert!(cx.debug_bounds("agent-terminal").unwrap().size.height > px(400.));
    toggle(cx);
    assert!(cx.update(|_, cx| ide.read(cx).sessions.chats[0].draft(cx).is_some()));
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert!(v.terminal("session") == Some(&term));
            assert!(v.session_focus("session", cx).unwrap().is_focused(w));
            v.agent_event(
                &term,
                &terminal::AgentEvent::Status(terminal::Activity::Blocked),
                w,
                cx,
            );
        });
    });
    cx.run_until_parked();
    assert!(cx.update(|_, cx| ide.read(cx).sessions.chats[0].draft(cx).is_some()));
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| {
        let v = ide.read(cx);
        let draft = v.sessions.chats[0].draft(cx).unwrap();
        assert_eq!(draft.input.read(cx).value().as_ref(), "review\nchanges");
    });
    let at = cx.debug_bounds("claude-live").unwrap().center();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
    assert!(cx.debug_bounds("return-chat").is_some());
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert!(term.read(cx).focus.is_focused(w));
            v.agent_event(
                &term,
                &terminal::AgentEvent::Status(terminal::Activity::Working),
                w,
                cx,
            );
            v.refresh_claude(w, cx);
        });
    });
    cx.run_until_parked();
    assert!(cx.update(|w, cx| {
        ide.read(cx)
            .session_focus("session", cx)
            .unwrap()
            .is_focused(w)
    }));
    assert!(cx.update(|_, cx| ide.read(cx).sessions.chats[0].draft(cx).is_some()));
}

#[gpui::test]
fn agent_markdown_setting_preserves_the_terminal_and_catches_up_on_save(cx: &mut TestAppContext) {
    let (root, ide, cx) = open_session(cx);
    let term = cx.update(|_, cx| ide.read(cx).terminal("session").unwrap().clone());

    let set_markdown = |cx: &mut VisualTestContext, enabled: bool| {
        cx.update(|w, cx| {
            ide.update(cx, |v, cx| {
                v.options_open(w, cx);
                cx.notify();
            })
        });
        cx.run_until_parked();
        for id in [
            "nav-Sessions",
            "switch-Markdown in agent terminals",
            "save-settings",
        ] {
            let at = cx.debug_bounds(id).expect(id).center();
            cx.simulate_click(at, Modifiers::default());
            cx.run_until_parked();
        }
        let saved: Preferences =
            serde_json::from_slice(&fs::read(root.path().join("preferences.json")).unwrap())
                .unwrap();
        assert_eq!(saved.behavior.agent_markdown, enabled);
        cx.update(|_, cx| {
            let v = ide.read(cx);
            assert_eq!(v.sessions.chats[0].has_transcript(cx), enabled);
            assert!(v.terminal("session") == Some(&term));
        });
    };
    set_markdown(cx, false);
    assert!(cx.debug_bounds("agent-terminal").unwrap().size.height > px(400.));
    let message = r#"{"type":"assistant","message":{"content":"While disabled"}}"#;
    writeln!(
        fs::OpenOptions::new()
            .append(true)
            .open(root.path().join("chat.jsonl"))
            .unwrap(),
        "{message}"
    )
    .unwrap();
    cx.update(|_, cx| ide.update(cx, |v, cx| v.refresh_transcript(cx)));
    cx.run_until_parked();
    let count = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| ide.read(cx).sessions.chats[0].transcript.messages.len())
    };
    assert_eq!(count(cx), 2);
    set_markdown(cx, true);
    assert_eq!(count(cx), 3);
    assert!(cx.update(|_, cx| ide.read(cx).sessions.chats[0].draft(cx).is_some()));
    assert!(cx.debug_bounds("toggle-transcript").is_some());
}
