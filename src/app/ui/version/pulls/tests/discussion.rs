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
