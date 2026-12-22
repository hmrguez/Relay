use super::super::{Editor, Tab};
use super::{Modifiers, P, TestAppContext, json, pr, px, setup, size};

#[gpui::test]
fn markdown_in_the_sidebar_and_reply_popup_is_read_only(cx: &mut TestAppContext) {
    let (_dir, ide, cx) = setup(cx);
    let sample = "## Coverage\n\n- [x] **Tabs** and `CRLF`\n\n```rust\nlet city = \"Zürich\";\n```";
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let discussion = &mut v.vcs.pulls.review.as_mut().unwrap().discussion;
            discussion.body = sample.into();
            discussion.comments = serde_json::from_value(json!([{
                "body": "Are **blank lines** preserved?", "createdAt": "2026-01-03"
            }])).unwrap();
            discussion.reviews = serde_json::from_value(json!([{
                "body": "The `source` rename looks consistent.", "createdAt": "2026-01-02", "state":"COMMENTED"
            }])).unwrap();
            discussion.review_threads[0].comments[0].body = "> Check the last line\n\n**Done**".into();
            v.act(pr(P::Tab(Tab::Comments)), w, cx);
        })
    });
    cx.simulate_resize(size(px(900.), px(900.)));
    cx.run_until_parked();
    let code = cx.debug_bounds("code-content").unwrap();
    assert!(cx.debug_bounds("copy-code").is_some());
    assert!(code.size.width > px(100.) && code.right() < px(280.));
    cx.simulate_click(code.center(), Modifiers::default());
    cx.simulate_keystrokes("a b");
    cx.run_until_parked();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let p = &mut v.vcs.pulls;
            assert!(p.editor.is_none());
            let d = &mut p.review.as_mut().unwrap().discussion;
            assert_eq!(d.body, sample);
            d.body = "Revised **description**".into();
            cx.notify();
            v.act(pr(P::Tab(Tab::Files)), w, cx);
            v.act(pr(P::Edit(Editor::Reply(123))), w, cx);
        })
    });
    cx.run_until_parked();
    let thread = cx.debug_bounds("pr-thread").unwrap();
    let text = cx.debug_bounds("discussion-markdown").unwrap();
    assert!(text.size.height >= px(38.) && text.bottom() <= thread.bottom());
    assert!(cx.debug_bounds("pr-input").unwrap().top() >= thread.bottom());
}

#[gpui::test]
fn each_comment_previews_markdown_around_html_comments(cx: &mut TestAppContext) {
    use gpui::{MouseButton, point};
    let (_dir, ide, cx) = setup(cx);
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let d = &mut v.vcs.pulls.review.as_mut().unwrap().discussion;
            d.body = "# Summary".into();
            d.comments = serde_json::from_value(json!([
                {"body": "**First**", "createdAt": "2026-01-01"},
                {"body": "<!-- bot -->**Second**", "createdAt": "2026-01-02"}
            ]))
            .unwrap();
            d.reviews = serde_json::from_value(json!([{
                "body": "See <!-- id -->`review`", "createdAt": "2026-01-03", "state":"COMMENTED"
            }]))
            .unwrap();
            d.review_threads[0].comments = serde_json::from_value(json!([
                {"body": "**Thread**", "databaseId": 123, "createdAt": "2026-01-04"},
                {"body": "<!-- marker -->_Reply_", "databaseId": 124, "createdAt": "2026-01-05"}
            ]))
            .unwrap();
            v.act(pr(P::Tab(Tab::Comments)), w, cx);
        })
    });
    cx.simulate_resize(size(px(900.), px(900.)));
    cx.run_until_parked();
    for (selector, expected) in [
        ("pr-message-0", "First"),
        ("pr-message-1", "Second"),
        ("pr-message-2", "See review"),
        ("pr-thread-message-123", "Thread"),
        ("pr-thread-message-124", "Reply"),
    ] {
        let bounds = cx.debug_bounds(selector).unwrap();
        let y = bounds.bottom() - px(9.);
        let start = point(bounds.left() + px(1.), y);
        let end = point(bounds.right() - px(1.), y);
        let m = Modifiers::default();
        cx.simulate_mouse_move(start, None, m);
        cx.simulate_mouse_down(start, MouseButton::Left, m);
        cx.simulate_mouse_move(end, MouseButton::Left, m);
        cx.simulate_mouse_up(end, MouseButton::Left, m);
        cx.run_until_parked();
        cx.simulate_keystrokes("cmd-c");
        assert_eq!(
            cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
            Some(expected),
            "{selector}"
        );
    }
}
