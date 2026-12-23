use super::{ClaudePanel, Page, transcript_test::open_session};
use gpui::{ClipboardItem, Image, ImageFormat, Modifiers, TestAppContext, VisualTestContext, px};
use std::fs;

fn click(cx: &mut VisualTestContext, id: &'static str) {
    let point = cx.debug_bounds(id).expect(id).center();
    cx.simulate_mouse_move(point, None, Modifiers::default());
    cx.simulate_click(point, Modifiers::default());
    cx.run_until_parked();
}

#[gpui::test]
fn each_session_uses_its_own_live_or_logged_model(cx: &mut TestAppContext) {
    let (root, ide, cx) = open_session(cx);
    let log = root.path().join("other.jsonl");
    fs::write(
        &log,
        "{\"type\":\"assistant\",\"message\":{\"model\":\"claude-haiku-4-5\"}}\n",
    )
    .unwrap();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let first = &v.sessions.chats[0];
            first.terminal.as_ref().unwrap().read(cx).simulate_output(
                "Claude Code v2.1.353\r\nSonnet 4.6 (1M context) · Claude Max".as_bytes(),
            );
            let mut info = first.info.clone();
            info.id = "other".into();
            info.log = Some(log);
            let mut other = super::Chat::new(info, false);
            other.terminal =
                Some(super::Terminal::spawn(root.path(), "/bin/cat", &[], cx).unwrap());
            v.sessions.chats.push(other);
            v.refresh_claude(w, cx);
            v.session("other".into(), w, cx);
        });
    });
    cx.run_until_parked();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert_eq!(
                ClaudePanel::Model.button_label(&v.sessions.chats[1]),
                "Haiku 4.5"
            );
            v.session("session".into(), w, cx);
            assert_eq!(
                ClaudePanel::Model.button_label(&v.sessions.chats[0]),
                "Sonnet 4.6 (1M)"
            );
        });
    });
}

#[gpui::test]
fn files_survive_controls_and_send_once_in_a_narrow_split(cx: &mut TestAppContext) {
    let (root, ide, cx) = open_session(cx);
    let path = root.path().join("Route sample.md");
    fs::write(&path, "content").unwrap();
    let (term, input, rx) = cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let chat = &v.sessions.chats[0];
            let input = chat.draft(cx).unwrap().input.clone();
            let term = chat.terminal.clone().unwrap();
            let rx = term.update(cx, |t, _| t.capture_input());
            v.sessions.split = true;
            v.settings.session_width = 250.;
            v.page = Page::Review;
            v.attach_files(&input, &[path.clone(), path.clone()], Some(7), w, cx);
            (term, input, rx)
        })
    });
    cx.run_until_parked();
    let chip = cx.debug_bounds("remove-attachment-0").unwrap();
    assert!(chip.bottom() <= cx.debug_bounds("claude-input").unwrap().top());
    let add = cx.debug_bounds("attach-files").unwrap();
    let send = cx.debug_bounds("send-prompt").unwrap();
    assert!(
        send.right() <= px(1000.) && add.left() >= px(740.),
        "{add:?} {send:?}"
    );
    assert!(cx.debug_bounds("/model").unwrap().right() <= send.left());
    assert!(cx.debug_bounds("usage-—").is_some());

    cx.simulate_keystrokes("c h e c k enter");
    assert!(rx.try_recv().is_err(), "no writes before Claude is ready");
    let display = |cx: &mut VisualTestContext, text: &str| {
        cx.update(|w, cx| {
            ide.update(cx, |v, cx| {
                term.read(cx).simulate_output(text.as_bytes());
                v.refresh_claude(w, cx);
            })
        });
        cx.run_until_parked();
    };
    let ready = "\x1b[2J\x1b[H\x1b[?25h\x1b[?2004h❯ ";
    let model = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let chat = &ide.read(cx).sessions.chats[0];
            ClaudePanel::Model.button_label(chat).to_owned()
        })
    };
    assert_eq!(model(cx), "Model");
    display(
        cx,
        "\x1b[2J\x1b[H\x1b[?2004hClaude Code v2.1.353\r\nSonnet 5.5 · Claude Pro\r\n❯ ",
    );
    assert_eq!(model(cx), "Sonnet 5.5");
    for command in ["/model", "/usage"] {
        click(cx, command);
        assert_eq!(
            rx.try_recv().unwrap(),
            format!("\x1b[200~{command}\x1b[201~\r")
        );
        display(cx, "\x1b[?25l\x1b[2J\x1b[HMenu");
        assert!(cx.update(|w, cx| term.read(cx).focus.is_focused(w)));
        if command == "/model" {
            display(
                cx,
                "\x1b[2J\x1b[H\x1b[?25h❯ /model\r\n  ⎿  Set model to custom-long-model-name-for-testing\r\n❯ ",
            );
        } else {
            display(cx, "\x1b[2J\x1b[HCurrent session\r\n ██████████ 100% used");
            display(cx, ready);
            let percent = cx.debug_bounds("usage-100%").unwrap();
            let usage = cx.debug_bounds("/usage").unwrap();
            assert!(percent.left() >= usage.left() && percent.right() <= usage.right());
            assert!(usage.right() <= cx.debug_bounds("/model").unwrap().left());
        }
        assert_eq!(model(cx), "custom-long-model-name-for-testing");
        let send = cx.debug_bounds("send-prompt").unwrap();
        assert!(send.right() <= px(1000.), "{send:?}");
        assert!(cx.debug_bounds("/model").unwrap().right() <= send.left());
        assert_eq!(cx.update(|_, cx| input.read(cx).value()).as_ref(), "check");
    }
    cx.simulate_keystrokes("enter enter");
    assert_eq!(
        rx.try_recv().unwrap(),
        "\x1b[200~check\n@\"Route sample.md\" (line 7)\x1b[201~\r"
    );
    assert!(rx.try_recv().is_err());
    cx.simulate_keystrokes("escape");
    assert_eq!(rx.try_recv().unwrap(), "\x1b");
}

#[gpui::test]
fn clipboard_text_and_images_have_separate_lifetimes(cx: &mut TestAppContext) {
    let (_root, ide, cx) = open_session(cx);
    let input = cx.update(|_, cx| {
        ide.read(cx).sessions.chats[0]
            .draft(cx)
            .unwrap()
            .input
            .clone()
    });
    cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string("Inspect".into())));
    cx.simulate_keystrokes("cmd-v");
    cx.update(|_, cx| {
        assert_eq!(input.read(cx).value().as_ref(), "Inspect");
        cx.write_to_clipboard(ClipboardItem::new_image(&Image::from_bytes(
            ImageFormat::Png,
            vec![1, 2, 3],
        )));
    });
    cx.simulate_keystrokes("cmd-v");
    cx.run_until_parked();
    let path = cx.update(|_, cx| {
        let chat = &ide.read(cx).sessions.chats[0];
        chat.draft(cx).unwrap().attachments.files[0].path.clone()
    });
    assert_eq!(fs::read(&path).unwrap(), vec![1, 2, 3]);
    click(cx, "remove-attachment-0");
    assert!(!path.exists());
    assert_eq!(
        cx.update(|_, cx| input.read(cx).value()).as_ref(),
        "Inspect"
    );
}

#[gpui::test]
fn short_stack_keeps_a_line_and_approval_visible(cx: &mut TestAppContext) {
    let (root, ide, cx) = open_session(cx);
    let path = root.path().join("notes.md");
    fs::write(&path, "content").unwrap();
    cx.simulate_resize(gpui::size(px(800.), px(540.)));
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let input = v.sessions.chats[0].draft(cx).unwrap().input.clone();
            v.sessions.split = true;
            v.settings.session_height = 130.;
            v.page = Page::Review;
            v.sessions.chats[0].activity = super::terminal::Activity::Blocked;
            v.attach_files(&input, &[path], None, w, cx);
        })
    });
    cx.run_until_parked();
    let live = cx.debug_bounds("claude-live").unwrap();
    let chip = cx.debug_bounds("remove-attachment-0").unwrap();
    let prompt = cx.debug_bounds("claude-input").unwrap();
    let send = cx.debug_bounds("send-prompt").unwrap();
    assert!(live.bottom() <= chip.top() && chip.bottom() <= prompt.top());
    assert!(
        prompt.size.height >= px(20.) && prompt.bottom() <= send.top() && send.bottom() <= px(540.),
        "{prompt:?} {send:?}"
    );
}
