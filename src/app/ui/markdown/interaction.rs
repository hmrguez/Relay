use super::{Markdown, code_input};
use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext};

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
    click(cx, "format-B");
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
