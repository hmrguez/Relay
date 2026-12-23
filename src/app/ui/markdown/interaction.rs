use super::{Markdown, code_input};
use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext};

mod selection;

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let point = cx.debug_bounds(selector).expect(selector).center();
    cx.simulate_mouse_move(point, None, Modifiers::default());
    cx.simulate_click(point, Modifiers::default());
    cx.run_until_parked();
}

#[gpui::test]
fn edits_update_the_markdown_buffer(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let mut document = None;
    let (_root, cx) = cx.add_window_view(|w, cx| {
        let raw = code_input("markdown", "# Plan\n\n- [ ] Verify\n\nMore".into(), w, cx);
        let doc = Markdown::new(raw, cx);
        document = Some(doc.clone());
        let weak = doc.downgrade();
        cx.intercept_keystrokes(move |ev, w, cx| {
            if weak
                .update(cx, |v, cx| v.key(&ev.keystroke, w, cx))
                .unwrap_or(false)
            {
                cx.stop_propagation();
                w.prevent_default();
            }
        })
        .detach();
        gpui_component::Root::new(doc, w, cx)
    });
    let doc = document.unwrap();
    let source = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| doc.read(cx).raw.read(cx).value().to_string())
    };
    click(cx, "task-1");
    assert_eq!(source(cx), "# Plan\n\n- [x] Verify\n\nMore");
    click(cx, "read-2");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("/todo");
    assert!(source(cx).ends_with("More\n\n/todo"), "{}", source(cx));
    cx.simulate_keystrokes("enter");
    cx.simulate_input("Review");
    assert!(
        source(cx).ends_with("More\n\n- [ ] Review"),
        "{}",
        source(cx)
    );

    cx.simulate_keystrokes("enter");
    cx.simulate_input("Ship");
    assert!(source(cx).ends_with("- [ ] Review\n- [ ] Ship"));
    cx.simulate_keystrokes("cmd-z");
    assert!(!source(cx).ends_with("Ship"));
    cx.simulate_keystrokes("cmd-shift-z");
    assert!(source(cx).ends_with("Ship"));
    click(cx, "handle-2");
    let row = cx.debug_bounds("block-2").unwrap();
    let command = cx.debug_bounds("choose-1").expect("heading command");
    assert!(command.top() >= row.bottom(), "{command:?} vs {row:?}");
    click(cx, "choose-1");
    assert!(source(cx).contains("# More"), "{}", source(cx));
    cx.simulate_keystrokes("cmd-a");
    click(cx, "format-bold");
    assert!(source(cx).contains("# **More**"), "{}", source(cx));
    cx.simulate_keystrokes("cmd-i");
    cx.simulate_input("note");
    assert!(source(cx).contains("# **More***note*"), "{}", source(cx));
    click(cx, "read-4");
    cx.simulate_keystrokes("shift-enter");
    cx.simulate_input("today");
    assert!(source(cx).ends_with("Ship  \ntoday"), "{}", source(cx));
    let from = cx.debug_bounds("handle-0").unwrap().center();
    let to = cx.debug_bounds("block-1").unwrap().center();
    let m = Modifiers::default();
    cx.simulate_mouse_move(from, None, m);
    cx.simulate_mouse_down(from, MouseButton::Left, m);
    cx.simulate_mouse_move(to, MouseButton::Left, m);
    cx.simulate_mouse_move(to, MouseButton::Left, m);
    cx.simulate_mouse_up(to, MouseButton::Left, m);
    cx.run_until_parked();
    assert!(
        source(cx).starts_with("- [x] Verify\n\n# Plan"),
        "{}",
        source(cx)
    );
}

#[gpui::test]
fn preview_leaves_room_above_and_below_framed_blocks(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    for block in [
        "| A | B |\n|---|---|\n| 1 | 2 |",
        "> Quote",
        "```\ncode\n```",
    ] {
        let (_root, cx) = cx.add_window_view(|w, cx| {
            let source = format!("One\n\nTwo\n\n{block}\n\nThree");
            let raw = code_input("markdown", source, w, cx);
            gpui_component::Root::new(Markdown::new(raw, cx), w, cx)
        });
        cx.run_until_parked();

        let [first, before, framed, after] =
            ["read-0", "read-1", "read-2", "read-3"].map(|id| cx.debug_bounds(id).unwrap());
        let paragraph_gap = before.top() - first.bottom();
        let above = framed.top() - before.bottom();
        assert_eq!(above, paragraph_gap + gpui::px(6.), "{block}");
        assert_eq!(above, after.top() - framed.bottom(), "{block}");
    }
}

#[gpui::test]
fn preview_scroll_range_is_complete_on_load(cx: &mut TestAppContext) {
    use gpui::{ScrollDelta, ScrollWheelEvent, point, px, size};

    cx.update(gpui_component::init);
    let mut list = None;
    let (_root, cx) = cx.add_window_view(|w, cx| {
        let source = format!("# Heading\n\n{}\n\n", "Wrapped text ".repeat(6)).repeat(16);
        let raw = code_input("markdown", source, w, cx);
        let doc = Markdown::new(raw, cx);
        list = Some(doc.read(cx).list.clone());
        gpui_component::Root::new(doc, w, cx)
    });
    let list = list.unwrap();
    for width in [list.viewport_bounds().size.width, px(400.)] {
        cx.simulate_resize(size(width, px(480.)));
        cx.run_until_parked();
        let initial = list.max_offset_for_scrollbar().height;
        let last = list.bounds_for_item(list.item_count() - 1).unwrap();
        assert_eq!(last.bottom() - list.viewport_bounds().bottom(), initial);
        let position = list.viewport_bounds().center();
        cx.simulate_mouse_move(position, None, Modifiers::default());
        cx.simulate_event(ScrollWheelEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), -initial - px(200.))),
            ..Default::default()
        });
        cx.run_until_parked();
        assert_eq!(initial, list.max_offset_for_scrollbar().height);
        assert!(cx.debug_bounds("read-31").is_some());
        assert_eq!(list.scroll_px_offset_for_scrollbar().y, -initial);
        list.set_offset_from_scrollbar(point(px(0.), px(0.)));
    }
}

#[gpui::test]
fn partially_visible_heading_remains_clickable_after_scrolling(cx: &mut TestAppContext) {
    use gpui::{ScrollDelta, ScrollWheelEvent, point, px, size};

    cx.update(gpui_component::init);
    for compact in [false, true] {
        let mut document = None;
        let (_root, cx) = cx.add_window_view(|w, cx| {
            let source = format!("# Plan\n\n{}", "Next\n\n".repeat(20));
            let raw = code_input("markdown", source, w, cx);
            let doc = Markdown::new(raw, cx);
            doc.read(cx).compact.set(compact);
            document = Some(doc.clone());
            gpui_component::Root::new(doc, w, cx)
        });
        let doc = document.unwrap();
        cx.simulate_resize(size(px(if compact { 400. } else { 680. }), px(480.)));
        cx.run_until_parked();

        // Leave the bottom 12 pixels of the heading in the viewport.
        let heading = cx.debug_bounds("read-0").unwrap();
        let next = cx.debug_bounds("read-1").unwrap();
        let delta = px(12.) - heading.bottom();
        cx.simulate_mouse_move(heading.center(), None, Modifiers::default());
        cx.simulate_event(ScrollWheelEvent {
            position: heading.center(),
            delta: ScrollDelta::Pixels(point(px(0.), delta)),
            ..Default::default()
        });
        cx.run_until_parked();
        assert_eq!(cx.debug_bounds("read-1").unwrap().top(), next.top() + delta);

        let target = point(heading.center().x, px(6.));
        cx.simulate_mouse_move(target, None, Modifiers::default());
        cx.simulate_click(target, Modifiers::default());
        cx.run_until_parked();
        let edited = cx.update(|_, cx| doc.read(cx).editing.as_ref().map(|edit| edit.index));
        assert_eq!(edited, Some(0), "compact={compact}");
    }
}

#[test]
fn unicode_edits_stay_on_character_boundaries() {
    for (old, new) in [
        ("🐱 café", "🐱 cafés"),
        ("🦉a", "🦊a"),
        ("one", ""),
        ("", "一"),
        ("xx", "x"),
    ] {
        let (range, value) = super::history::change(old, new);
        let mut s = old.to_string();
        s.replace_range(range, value);
        assert_eq!(s, new);
    }
}

#[gpui::test]
fn code_toolbar_wraps_and_copies_without_editing(cx: &mut TestAppContext) {
    use gpui::{px, size};
    cx.update(gpui_component::init);
    let code = "    let input = some_long_value; ".repeat(5);
    let mut document = None;
    let (_root, cx) = cx.add_window_view(|w, cx| {
        let raw = code_input("markdown", format!("```ts\n{code}\n```"), w, cx);
        let doc = Markdown::new(raw, cx);
        document = Some(doc.clone());
        gpui_component::Root::new(doc, w, cx)
    });
    cx.simulate_resize(size(px(440.), px(700.)));
    cx.run_until_parked();
    let height = |cx: &mut VisualTestContext| cx.debug_bounds("read-0").unwrap().size.height;
    let before = height(cx);
    click(cx, "copy-code");
    cx.update(|_, cx| {
        assert_eq!(cx.read_from_clipboard().unwrap().text().unwrap(), code);
    });
    click(cx, "wrap-code");
    assert!(height(cx) < before, "{:?} vs {before:?}", height(cx));
    let bounds = cx.debug_bounds("code-content").unwrap();
    let position = gpui::point(
        cx.debug_bounds("read-0").unwrap().center().x,
        bounds.center().y,
    );
    cx.simulate_mouse_move(position, None, Modifiers::default());
    cx.simulate_event(gpui::ScrollWheelEvent {
        position,
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(-120.), px(0.))),
        ..Default::default()
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("code-content").unwrap().left() < bounds.left());
    click(cx, "wrap-code");
    assert_eq!(height(cx), before);
    cx.update(|_, cx| assert!(document.unwrap().read(cx).editing.is_none()));
}
