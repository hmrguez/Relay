use super::super::{Editor, Tab};
use super::{Modifiers, Panel, TestAppContext, VisualTestContext, px, setup, size};
use gpui::point;

fn click(cx: &mut VisualTestContext, id: &'static str) {
    let point = cx
        .debug_bounds(id)
        .unwrap_or_else(|| panic!("{id} missing"))
        .center();
    cx.simulate_click(point, Modifiers::default());
    cx.run_until_parked();
}

#[gpui::test]
fn review_from_line_leaves_diff_and_files_in_place(cx: &mut TestAppContext) {
    let (_dir, ide, cx) = setup(cx);
    click(cx, "pr-file-0");
    let file = cx.debug_bounds("pr-file-0").unwrap();
    let line = cx.debug_bounds("pr-line-false-1").unwrap();
    click(cx, "pr-line-false-1");
    assert_eq!(cx.debug_bounds("pr-file-0"), Some(file));
    assert_eq!(cx.debug_bounds("pr-line-false-1"), Some(line));
    let popup = cx.debug_bounds("pr-popup").unwrap();
    assert!(
        popup.top() >= line.bottom() && popup.top() < line.bottom() + px(20.),
        "{popup:?} {line:?}"
    );
    assert!(popup.right() <= px(1000.) && popup.bottom() <= px(640.));
    cx.simulate_keystrokes("n o t e");
    click(cx, "pr-review-note");
    assert!(cx.debug_bounds("pr-edit-0").is_some());
    assert_eq!(cx.debug_bounds("pr-file-0"), Some(file));
    assert!(cx.update(|_, cx| ide.read(cx).vcs.pulls.can_submit(cx)));
    click(cx, "pr-decision-2");
    assert!(!cx.update(|_, cx| ide.read(cx).vcs.pulls.can_submit(cx)));
    click(cx, "pr-submit");
    assert!(!cx.update(|_, cx| ide.read(cx).vcs.pulls.sending));
    cx.simulate_keystrokes("w h y");
    assert!(cx.update(|_, cx| ide.read(cx).vcs.pulls.can_submit(cx)));
    click(cx, "pr-edit-0");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.update(|_, cx| {
        let p = &ide.read(cx).vcs.pulls;
        assert!(p.editor.is_none() && !p.sending);
        assert_eq!(p.draft().unwrap().notes(cx)[0].1, "note");
    });
}

#[gpui::test]
fn gutter_thread_opens_a_reply_without_switching_tabs(cx: &mut TestAppContext) {
    let (_dir, ide, cx) = setup(cx);
    click(cx, "pr-file-0");
    let gutter = cx.debug_bounds("pr-line-true-10").unwrap();
    let trigger = cx.debug_bounds("pr-trigger-true-10").unwrap();
    let number = cx.debug_bounds("pr-number-true-10").unwrap();
    assert_eq!(trigger.size, size(px(20.), px(20.)));
    assert_eq!(trigger.center().y, gutter.center().y);
    assert!(trigger.right() + px(4.) <= number.left());
    assert!(number.size.width > px(0.) && number.right() < gutter.right());
    click(cx, "pr-trigger-true-10");
    assert!(cx.debug_bounds("pr-thread").is_some());
    cx.simulate_keystrokes("h i");
    cx.simulate_click(point(px(3.), px(10.)), Modifiers::default());
    cx.run_until_parked();
    cx.update(|_, cx| {
        let p = &ide.read(cx).vcs.pulls;
        assert!(p.editor.is_none() && !p.sending && p.tab == Tab::Files);
        assert_eq!(
            p.draft().unwrap().fields[&Editor::Reply(123)]
                .read(cx)
                .value(),
            "hi"
        );
    });
}

#[gpui::test]
fn pending_badge_keeps_the_number_in_place_in_both_layouts(cx: &mut TestAppContext) {
    let (_dir, ide, cx) = setup(cx);
    click(cx, "pr-file-0");
    let number = cx.debug_bounds("pr-number-false-1").unwrap();
    click(cx, "pr-number-false-1");
    cx.simulate_keystrokes("n o t e cmd-enter");
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("pr-number-false-1"), Some(number));
    for (width, unified) in [(1400., false), (700., true)] {
        cx.simulate_resize(size(px(width), px(640.)));
        cx.run_until_parked();
        assert_eq!(cx.update(|_, cx| ide.read(cx).vcs.unified), unified);
        let badge = cx.debug_bounds("pr-trigger-false-1").unwrap();
        let number = cx.debug_bounds("pr-number-false-1").unwrap();
        assert!(badge.right() + px(4.) <= number.left());
        click(cx, "pr-trigger-false-1");
        assert!(cx.update(|_, cx| matches!(ide.read(cx).vcs.pulls.editor, Some(Editor::Line(_)))));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
    }
}

#[gpui::test]
fn hidden_sidebar_stays_hidden_in_a_narrow_review(cx: &mut TestAppContext) {
    let (_dir, ide, cx) = setup(cx);
    click(cx, "pr-file-0");
    cx.update(|_, cx| {
        ide.update(cx, |v, cx| {
            v.panel = Panel::Hidden;
            v.vcs
                .pulls
                .review
                .as_mut()
                .unwrap()
                .discussion
                .viewer_did_author = true;
            cx.notify();
        })
    });
    cx.simulate_resize(size(px(520.), px(420.)));
    cx.run_until_parked();
    click(cx, "pr-line-false-1");
    cx.simulate_keystrokes("a");
    click(cx, "pr-review-note");
    assert!(cx.debug_bounds("pr-decision-1").is_none());
    let card = cx.debug_bounds("pr-popup").unwrap();
    assert!(
        card.left() >= px(0.)
            && card.right() <= px(520.)
            && card.top() >= px(0.)
            && card.bottom() <= px(420.),
        "{card:?}"
    );
    click(cx, "pr-remove-0");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.update(|_, cx| {
        let v = ide.read(cx);
        assert!(v.panel == Panel::Hidden && v.vcs.pulls.editor.is_none());
        assert!(v.vcs.pulls.draft().unwrap().notes(cx).is_empty());
    });
}
