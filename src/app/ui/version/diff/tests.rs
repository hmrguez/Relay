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
            assert_eq!(v.vcs.horizontal_limit, 0.);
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
