use super::{A, GitAction, Ide, Page, Panel, Preferences, fs, git};
use gpui::{AppContext, Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use std::sync::Arc;

fn review<'a>(
    cx: &'a mut TestAppContext,
    text: &str,
) -> (tempfile::TempDir, Entity<Ide>, &'a mut VisualTestContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        cx.set_global(prefs);
    });
    let root = tempfile::tempdir().unwrap();
    assert!(
        std::process::Command::new("git")
            .current_dir(root.path())
            .arg("init")
            .output()
            .unwrap()
            .status
            .success()
    );
    fs::write(root.path().join("test.txt"), text).unwrap();
    let mut entity = None;
    let (_root, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            v.ready = true;
            v.panel = Panel::Hidden;
            v.options.preferences_dir = root.path().to_owned();
            v.page = Page::Review;
            v.vcs.diff = Arc::new(
                git::diff(
                    root.path(),
                    "test.txt",
                    None,
                    &gpui_component::highlighter::HighlightTheme::default_dark(),
                )
                .unwrap(),
            );
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.run_until_parked();
    (root, entity.unwrap(), cx)
}

fn toggle(cx: &mut VisualTestContext) {
    let point = cx.debug_bounds("toggle-wrap").unwrap().center();
    cx.simulate_click(point, Modifiers::default());
    cx.run_until_parked();
}

#[gpui::test]
fn wrapped_diff_keeps_rows_aligned_in_both_layouts(cx: &mut TestAppContext) {
    let text = format!(
        "{}\n{}",
        "long_identifier".repeat(12),
        "short\n".repeat(100)
    );
    let (_root, ide, cx) = review(cx, &text);
    let first = |cx: &mut VisualTestContext| cx.debug_bounds("diff-row-0").unwrap();
    assert_eq!(first(cx).size.height, px(22.));
    toggle(cx);
    let split = first(cx);
    assert!(split.size.height > px(22.), "{split:?}");
    assert_eq!(cx.debug_bounds("diff-row-1").unwrap().top(), split.bottom());
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert!(!v.vcs.horizontal.overflowing());
            v.act(A::Git(GitAction::ToggleDiff(true)), w, cx);
        })
    });
    cx.run_until_parked();
    let unified = first(cx);
    assert!(
        unified.size.height > px(22.) && unified.size.height < split.size.height,
        "{unified:?} {split:?}"
    );
    assert_eq!(
        cx.debug_bounds("diff-row-1").unwrap().top(),
        unified.bottom()
    );
    toggle(cx);
    assert_eq!(first(cx).size.height, px(22.));
}

#[gpui::test]
fn wrapped_diff_navigates_past_long_lines_and_back(cx: &mut TestAppContext) {
    let text = format!("{}\n{}", "word ".repeat(480), "short\n".repeat(150));
    let (_root, ide, cx) = review(cx, &text);
    toggle(cx);
    let pan = |key: &str, cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            ide.update(cx, |v, cx| {
                v.vcs.pan_review(key);
                cx.notify();
            })
        });
        cx.run_until_parked();
    };
    let top = cx.debug_bounds("diff-row-0").unwrap().top();
    pan("pagedown", cx);
    assert!(cx.debug_bounds("diff-row-0").unwrap().top() < top);
    pan("end", cx);
    assert!(cx.debug_bounds("diff-row-150").is_some());
    pan("home", cx);
    assert_eq!(cx.debug_bounds("diff-row-0").unwrap().top(), top);
}

#[gpui::test]
fn diff_thumb_pans_text_and_disappears_when_wrapped(cx: &mut TestAppContext) {
    use gpui::{MouseButton, ScrollDelta, ScrollWheelEvent, point};
    let (_root, ide, cx) = review(cx, &"word ".repeat(65));
    let bar = "diff-horizontal-scrollbar";
    let track = cx.debug_bounds(bar).unwrap();
    let left = |cx: &mut VisualTestContext| cx.debug_bounds("diff-text-0-false").unwrap().left();
    let start = left(cx);
    let from = point(track.left() + px(12.), track.center().y);
    let to = track.center();
    let m = Modifiers::default();
    cx.simulate_mouse_move(from, None, m);
    cx.simulate_mouse_down(from, MouseButton::Left, m);
    // GPUI's scrollbar limits drag updates to 120 Hz.
    std::thread::sleep(std::time::Duration::from_millis(12));
    cx.simulate_mouse_move(to, MouseButton::Left, m);
    cx.simulate_mouse_up(to, MouseButton::Left, m);
    cx.run_until_parked();
    let dragged = left(cx);
    assert!(dragged < start, "{dragged:?} vs {start:?}");
    let position = cx.debug_bounds("diff-row-0").unwrap().center();
    cx.simulate_mouse_move(position, None, m);
    cx.simulate_event(ScrollWheelEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(50.), px(0.))),
        ..Default::default()
    });
    cx.run_until_parked();
    assert_eq!(left(cx), dragged + px(50.));
    toggle(cx);
    cx.update(|_, cx| {
        ide.update(cx, |v, _| {
            // The wrapped list must reclaim the space previously used by the thumb.
            let list = v.vcs.wrapped.as_ref().unwrap();
            assert_eq!(list.viewport_bounds().bottom(), track.bottom());
            assert!(!v.vcs.horizontal.overflowing());
            v.vcs.pan_review("right");
            assert_eq!(v.vcs.horizontal.offset(), px(0.));
        })
    });
    toggle(cx);
    assert!(cx.debug_bounds(bar).is_some());
    assert_eq!(left(cx), start);
}

#[gpui::test]
fn short_diff_has_no_horizontal_thumb(cx: &mut TestAppContext) {
    let (_root, _ide, cx) = review(cx, "short\nhello\n");
    assert!(cx.debug_bounds("diff-horizontal-scrollbar").is_none());
}

#[gpui::test]
fn diff_thumb_tracks_visible_lines_and_available_width(cx: &mut TestAppContext) {
    let (_root, ide, cx) = review(cx, &format!("short\n{}\n", "abcdef ".repeat(11)));
    let overflow =
        |cx: &mut VisualTestContext| cx.update(|_, cx| ide.read(cx).vcs.horizontal.overflowing());
    assert!(overflow(cx));
    cx.simulate_resize(size(px(1900.), px(600.)));
    cx.run_until_parked();
    assert!(!overflow(cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.run_until_parked();
    assert!(overflow(cx));
    cx.update(|_, cx| {
        ide.update(cx, |v, cx| {
            // Recreate the same comparison with the long line behind a fold.
            let mut folded = git::diff(
                &v.root,
                "test.txt",
                None,
                &gpui_component::highlighter::HighlightTheme::default_dark(),
            )
            .unwrap();
            folded.compact = vec![(0, 0), (1, 1)];
            v.vcs.diff = Arc::new(folded);
            cx.notify();
        })
    });
    cx.run_until_parked();
    assert!(!overflow(cx));
    cx.update(|w, cx| ide.update(cx, |v, cx| v.act(A::Git(GitAction::Expand), w, cx)));
    cx.run_until_parked();
    assert!(overflow(cx));
}
mod groups;
