use super::*;
use gpui::{point, px};

#[gpui::test]
fn preview_drag_copies_raw_markdown_across_blocks(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let source = "# Plan\n\n- [x] Done\n\n**Check** `café`";
    let mut document = None;
    let (_root, cx) = cx.add_window_view(|w, cx| {
        let raw = code_input("markdown", source.into(), w, cx);
        let doc = Markdown::new(raw, cx);
        document = Some(doc.clone());
        gpui_component::Root::new(doc, w, cx)
    });
    let doc = document.unwrap();
    cx.run_until_parked();
    let first = cx.debug_bounds("read-0").unwrap();
    let last = cx.debug_bounds("read-2").unwrap();
    let start = point(first.left() + px(1.), first.center().y);
    let line = point(last.left() + px(1.), last.center().y);
    let end = point(last.right() - px(1.), last.center().y);
    let m = Modifiers::default();
    for (a, b, expected) in [
        (start, end, source),
        (end, start, source),
        (line, end, "**Check** `café`"),
    ] {
        cx.simulate_mouse_move(a, None, m);
        cx.simulate_mouse_down(a, MouseButton::Left, m);
        cx.run_until_parked();
        cx.update(|_, cx| assert!(doc.read(cx).editing.is_none(), "press entered editing"));
        cx.simulate_mouse_move(b, MouseButton::Left, m);
        cx.simulate_mouse_up(b, MouseButton::Left, m);
        cx.run_until_parked();
        cx.update(|_, cx| assert!(doc.read(cx).editing.is_none(), "drag entered editing"));
        cx.simulate_keystrokes("cmd-c");
        assert_eq!(
            cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
            Some(expected)
        );
    }
    cx.simulate_click(start, m);
    cx.run_until_parked();
    cx.simulate_input("New ");
    cx.update(|_, cx| assert!(doc.read(cx).raw.read(cx).value().starts_with("# New Plan")));
    cx.simulate_keystrokes("cmd-a cmd-c");
    assert_eq!(
        cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
        Some("New Plan")
    );
}

#[gpui::test]
fn dragging_over_a_link_and_code_keeps_the_preview(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let source = "[Read this link](https://example.com)\n\n```rs\nlet a = 1;\nlet b = 2;\n```";
    let (_root, cx) = cx.add_window_view(|w, cx| {
        let raw = code_input("markdown", source.into(), w, cx);
        gpui_component::Root::new(Markdown::new(raw, cx), w, cx)
    });
    cx.run_until_parked();
    let first = cx.debug_bounds("read-0").unwrap();
    let code = cx.debug_bounds("code-content").unwrap();
    let a = point(first.left() + px(1.), first.center().y);
    let link = point(first.left() + px(28.), first.center().y);
    let end = point(code.right() - px(2.), code.bottom() - px(4.));
    let m = Modifiers::default();
    for b in [link, end] {
        cx.simulate_mouse_move(a, None, m);
        cx.simulate_mouse_down(a, MouseButton::Left, m);
        cx.simulate_mouse_move(b, MouseButton::Left, m);
        cx.simulate_mouse_up(b, MouseButton::Left, m);
        cx.run_until_parked();
        assert_eq!(cx.opened_url(), None);
        assert!(cx.debug_bounds("read-0").is_some());
        cx.simulate_keystrokes("cmd-c");
        let text = cx.read_from_clipboard().unwrap().text().unwrap();
        if b == end {
            assert_eq!(text, source);
        } else {
            assert!(text.starts_with("Re"), "{text}");
        }
    }
    cx.simulate_click(link, m);
    cx.run_until_parked();
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.com"));
}

#[gpui::test]
fn selection_survives_scrolling_past_the_anchor(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let source = format!("First\n\n{}\nLast", "- **item**\n".repeat(24));
    let mut document = None;
    let (_root, cx) = cx.add_window_view(|w, cx| {
        let raw = code_input("markdown", source.clone(), w, cx);
        let doc = Markdown::new(raw, cx);
        document = Some(doc.clone());
        gpui_component::Root::new(doc, w, cx)
    });
    let doc = document.unwrap();
    cx.simulate_resize(gpui::size(px(500.), px(360.)));
    cx.run_until_parked();
    let first = cx.debug_bounds("read-0").unwrap();
    let a = point(first.left() + px(1.), first.center().y);
    let b = point(first.right() - px(1.), px(359.));
    let m = Modifiers::default();
    cx.simulate_mouse_move(a, None, m);
    cx.simulate_mouse_down(a, MouseButton::Left, m);
    cx.simulate_mouse_move(b, MouseButton::Left, m);
    cx.run_until_parked();
    // GPUI's test window has no display link to drive on_next_frame.
    for _ in 0..55 {
        cx.update(|w, cx| {
            doc.update(cx, |v, cx| {
                if v.selection.scroll_selection(&v.list, w) {
                    cx.notify();
                }
            })
        });
        cx.run_until_parked();
    }
    assert!(cx.debug_bounds("read-25").is_some());
    cx.simulate_mouse_up(b, MouseButton::Left, m);
    cx.run_until_parked();
    cx.simulate_keystrokes("cmd-c");
    assert_eq!(
        cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
        Some(source.as_str())
    );
}

#[gpui::test]
fn copying_a_table_keeps_its_pipes_and_alignment_row(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let source = "| a | b |\n| :-- | --: |\n| **c** | `d` |";
    let (_root, cx) = cx.add_window_view(|w, cx| {
        let raw = code_input("markdown", source.into(), w, cx);
        gpui_component::Root::new(Markdown::new(raw, cx), w, cx)
    });
    cx.run_until_parked();
    let table = cx.debug_bounds("read-0").unwrap();
    let a = point(table.left() + px(1.), table.top() + px(20.));
    let b = point(table.right() - px(1.), table.bottom() - px(20.));
    let m = Modifiers::default();
    cx.simulate_mouse_move(a, None, m);
    cx.simulate_mouse_down(a, MouseButton::Left, m);
    cx.simulate_mouse_move(b, MouseButton::Left, m);
    cx.simulate_mouse_up(b, MouseButton::Left, m);
    cx.run_until_parked();
    cx.simulate_keystrokes("cmd-c");
    assert_eq!(
        cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
        Some(source)
    );
}

#[gpui::test]
fn partial_code_selection_keeps_the_fence_it_crosses(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let source = "```txt\nfirst\nsecond\n```\n\n> after";
    let (_root, cx) = cx.add_window_view(|w, cx| {
        let raw = code_input("markdown", source.into(), w, cx);
        gpui_component::Root::new(Markdown::new(raw, cx), w, cx)
    });
    cx.run_until_parked();
    let code = cx.debug_bounds("code-content").unwrap();
    let quote = cx.debug_bounds("read-1").unwrap();
    let a = point(code.left() + px(1.), code.bottom() - px(6.));
    let b = point(quote.right() - px(1.), quote.center().y);
    let m = Modifiers::default();
    cx.simulate_mouse_move(a, None, m);
    cx.simulate_mouse_down(a, MouseButton::Left, m);
    cx.simulate_mouse_move(b, MouseButton::Left, m);
    cx.simulate_mouse_up(b, MouseButton::Left, m);
    cx.run_until_parked();
    cx.simulate_keystrokes("cmd-c");
    assert_eq!(
        cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
        Some("second\n```\n\n> after")
    );
}

#[gpui::test]
fn nested_list_prose_copies_the_original_markers_and_code(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let source = "5. Run `one`\n\n   Then `two`\n   - Try `three`\n   - Finish with `four`";
    let (_root, cx) = cx.add_window_view(|w, cx| {
        let raw = code_input("markdown", source.into(), w, cx);
        gpui_component::Root::new(Markdown::new(raw, cx), w, cx)
    });
    cx.run_until_parked();
    let bounds = cx.debug_bounds("read-0").unwrap();
    let a = point(bounds.left() + px(1.), bounds.top() + px(10.));
    let b = point(bounds.right() - px(1.), bounds.bottom() - px(10.));
    let m = Modifiers::default();
    cx.simulate_mouse_move(a, None, m);
    cx.simulate_mouse_down(a, MouseButton::Left, m);
    cx.simulate_mouse_move(b, MouseButton::Left, m);
    cx.simulate_mouse_up(b, MouseButton::Left, m);
    cx.run_until_parked();
    cx.simulate_keystrokes("cmd-c");
    assert_eq!(
        cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
        Some(source)
    );
    let last = point(bounds.left() + px(28.), b.y);
    cx.simulate_mouse_move(last, None, m);
    cx.simulate_mouse_down(last, MouseButton::Left, m);
    cx.simulate_mouse_move(b, MouseButton::Left, m);
    cx.simulate_mouse_up(b, MouseButton::Left, m);
    cx.run_until_parked();
    cx.simulate_keystrokes("cmd-c");
    assert_eq!(
        cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
        Some("Finish with `four`")
    );
}
