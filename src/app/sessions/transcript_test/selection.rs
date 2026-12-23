use super::*;
use gpui::{MouseButton, Pixels, Point, point};

fn start(cx: &mut VisualTestContext, a: Point<Pixels>) {
    let m = Modifiers::default();
    cx.simulate_mouse_move(a, None, m);
    cx.simulate_mouse_down(a, MouseButton::Left, m);
    cx.run_until_parked();
}

fn finish(cx: &mut VisualTestContext, b: Point<Pixels>, expected: &str) {
    let m = Modifiers::default();
    cx.simulate_mouse_move(b, MouseButton::Left, m);
    cx.simulate_mouse_up(b, MouseButton::Left, m);
    cx.run_until_parked();
    cx.simulate_keystrokes("cmd-c");
    assert_eq!(
        cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
        Some(expected)
    );
}

fn append(root: &tempfile::TempDir, ide: &Entity<Ide>, cx: &mut VisualTestContext, source: &str) {
    writeln!(
        fs::OpenOptions::new()
            .append(true)
            .open(root.path().join("chat.jsonl"))
            .unwrap(),
        "{}",
        serde_json::json!({"type":"assistant","message":{"content":source}})
    )
    .unwrap();
    cx.update(|_, cx| ide.update(cx, |v, cx| v.refresh_transcript(cx)));
    cx.run_until_parked();
}

#[gpui::test]
fn chat_drag_copies_markdown_across_blocks(cx: &mut TestAppContext) {
    let (_root, _ide, cx) = open_session(cx);
    let reply = cx.debug_bounds("message-1").unwrap();
    let a = point(reply.left() + px(1.), reply.top() + px(10.));
    let b = point(reply.right() - px(1.), reply.bottom() - px(10.));
    let source = "## Summary\n\n**Done** with `cargo`.\n\n- [x] Tested";
    start(cx, a);
    finish(cx, b, source);

    let prompt = cx.debug_bounds("message-0").unwrap();
    start(cx, b);
    finish(
        cx,
        point(prompt.left() + px(13.), prompt.center().y),
        &format!("Review changes\n\n{source}"),
    );

    click(cx, "claude-input");
    cx.simulate_keystrokes("d r a f t cmd-a cmd-c");
    assert_eq!(cx.read_from_clipboard().unwrap().text().unwrap(), "draft");
}

#[gpui::test]
fn chat_selection_survives_virtualized_rows(cx: &mut TestAppContext) {
    let (root, ide, cx) = open_session(cx);
    let source = (0..70)
        .map(|i| format!("- item **{i}**"))
        .collect::<Vec<_>>()
        .join("\n");
    append(&root, &ide, cx, &source);
    let last = cx.debug_bounds("message-71").unwrap();
    start(cx, point(last.right() - px(1.), last.center().y));
    let (selection, list) = cx.update(|_, cx| {
        let view = &ide.read(cx).sessions.chats[0].transcript;
        (view.selection.clone(), view.list.clone().unwrap())
    });
    let edge = point(last.left(), list.viewport_bounds().top() - px(12.));
    cx.simulate_mouse_move(edge, MouseButton::Left, Modifiers::default());
    // Test windows have no display link to drive the drag's next-frame callback.
    for _ in 0..100 {
        if list.logical_scroll_top().item_ix < 2 {
            break;
        }
        cx.update(|w, cx| {
            if selection.scroll_selection(&list, w) {
                cx.notify(ide.entity_id());
            }
        });
        cx.run_until_parked();
    }
    assert!(list.logical_scroll_top().item_ix < 2);
    let first = cx.debug_bounds("message-2").unwrap();
    finish(cx, point(first.left() + px(2.), first.center().y), &source);
}

#[gpui::test]
fn chat_drag_spans_live_reply_rows(cx: &mut TestAppContext) {
    let (_root, ide, cx) = open_session(cx);
    let output = |cx: &mut VisualTestContext, text: &str| {
        cx.update(|w, cx| {
            ide.update(cx, |v, cx| {
                let term = v.terminal("session").unwrap().clone();
                term.read(cx)
                    .simulate_output(format!("\x1b[2J\x1b[H⏺ {text}\r\n❯ ").as_bytes());
                v.agent_event(
                    &term,
                    &terminal::AgentEvent::Status(terminal::Activity::Working),
                    w,
                    cx,
                );
                v.agent_event(&term, &terminal::AgentEvent::Output, w, cx);
            });
        });
        cx.run_until_parked();
    };
    output(cx, "First\r\n\r\n  - second");
    let first = cx.debug_bounds("message-2").unwrap();
    let last = cx.debug_bounds("message-3").unwrap();
    start(cx, point(first.left() + px(1.), first.center().y));
    finish(
        cx,
        point(last.right() - px(1.), last.center().y),
        "First\n\n- second",
    );
    // Re-parsing the live tail should leave unchanged blocks selectable.
    output(cx, "First\r\n\r\n  - second\r\n  - third");
    cx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string("unchanged".into())));
    cx.simulate_keystrokes("cmd-c");
    assert_eq!(
        cx.read_from_clipboard().unwrap().text().unwrap(),
        "First\n\n- second"
    );
    output(cx, "A different reply");
    cx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string("unchanged".into())));
    cx.simulate_keystrokes("cmd-c");
    assert_eq!(
        cx.read_from_clipboard().unwrap().text().unwrap(),
        "unchanged"
    );
}

#[gpui::test]
fn chat_drag_across_a_link_and_code_keeps_click_actions(cx: &mut TestAppContext) {
    let (root, ide, cx) = open_session(cx);
    let source = "[Read this link](https://example.com)\n\n```rs\nlet a = 1;\n```";
    append(&root, &ide, cx, source);
    let reply = cx.debug_bounds("message-2").unwrap();
    let a = point(reply.left() + px(1.), reply.top() + px(10.));
    let code = cx.debug_bounds("code-content").unwrap();
    start(cx, a);
    finish(cx, point(code.right() - px(1.), code.center().y), source);
    assert_eq!(cx.opened_url(), None);
    cx.simulate_click(a + point(px(24.), px(0.)), Modifiers::default());
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.com"));
    click(cx, "copy-code");
    assert_eq!(
        cx.read_from_clipboard().unwrap().text().unwrap(),
        "let a = 1;"
    );
}
