use super::{Ide, Preferences, commit_width};
use gpui::{AppContext, Entity, Modifiers, TestAppContext, VisualTestContext, px, size};

fn setup(cx: &mut TestAppContext) -> (tempfile::TempDir, Entity<Ide>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        cx.set_global(prefs);
    });
    let root = tempfile::tempdir().unwrap();
    let mut entity = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            v.ready = true;
            v.vcs.visible = true;
            v.vcs.branches = false;
            v.vcs.filter.branch = "other".into();
            v.vcs.filter.file = Some("example.rs".into());
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    cx.simulate_resize(size(px(800.), px(540.)));
    cx.run_until_parked();
    (root, entity.unwrap(), cx)
}

#[gpui::test]
fn target_selects_current_history_with_branches_hidden(cx: &mut TestAppContext) {
    let (_root, ide, cx) = setup(cx);
    let button = cx.debug_bounds("current-branch-history").unwrap();
    cx.simulate_click(button.center(), Modifiers::default());
    cx.run_until_parked();
    cx.update(|_, cx| {
        let vcs = &ide.read(cx).vcs;
        assert!(!vcs.branches);
        assert_eq!(vcs.filter.branch, "HEAD");
        assert!(vcs.filter.file.is_none());
    });
}

#[gpui::test]
fn log_filter_chips_reopen_and_clear_independently(cx: &mut TestAppContext) {
    let (_root, ide, cx) = setup(cx);
    cx.update(|_, cx| {
        ide.update(cx, |v, cx| {
            v.vcs.filter.author = "Ada".into();
            v.vcs.filter.lines = Some((2, 8));
            cx.notify();
        });
    });
    cx.run_until_parked();
    let click = |cx: &mut VisualTestContext, id: &'static str| {
        let bounds = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        cx.simulate_click(bounds.center(), Modifiers::default());
        cx.run_until_parked();
    };
    click(cx, "log-filter-Date");
    cx.update(|_, cx| assert!(ide.read(cx).picker.mode == Some(super::Picker::GitFilter("Date"))));
    cx.simulate_input("month");
    cx.update(|_, cx| assert_eq!(ide.read(cx).choices(cx)[0].0, "Last month"));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(cx.debug_bounds("log-filter-Branch-other").is_some());
    assert!(cx.debug_bounds("log-filter-User-Ada").is_some());
    cx.update(|_, cx| assert_eq!(ide.read(cx).vcs.filter.since, "1 month ago"));
    click(cx, "log-filter-Date-Last month");
    cx.simulate_input("week");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(cx.debug_bounds("log-filter-Date-Last week").is_some());
    click(cx, "clear-log-Date");
    assert!(cx.debug_bounds("log-filter-Date").is_some());
    cx.update(|_, cx| {
        let v = ide.read(cx);
        assert!(v.picker.mode.is_none());
        assert!(v.vcs.filter.since.is_empty());
        assert_eq!(v.vcs.filter.branch, "other");
        assert_eq!(v.vcs.filter.author, "Ada");
    });
    click(cx, "clear-log-User");
    click(cx, "clear-log-Branch");
    cx.update(|_, cx| {
        let f = &ide.read(cx).vcs.filter;
        assert!(f.branch.is_empty() && f.author.is_empty());
        assert_eq!(f.file.as_deref(), Some("example.rs"));
        assert_eq!(f.lines, Some((2, 8)));
    });
}

#[test]
fn log_density_accounts_for_both_dividers() {
    assert_eq!(commit_width(1024., 215., 1., 205.), 542.);
    assert_eq!(commit_width(1024., 215., 0., 205.), 763.);
    assert_eq!(commit_width(1024., 150., 1., 210.), 602.);
}

#[gpui::test]
fn large_git_log_draws_visible_rows_and_navigates_filtered_history(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        cx.set_global(prefs);
    });
    let root = tempfile::tempdir().unwrap();
    let mut entity = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            v.ready = true;
            let g = &mut v.vcs;
            g.visible = true;
            g.branches = true;
            g.repo.locals = (0..2000).map(|i| format!("feature-{i}")).collect();
            g.repo.branch = "feature-123".into();
            g.repo.branches = g.repo.locals.clone();
            g.log = (0..2000)
                .map(|i| super::git::Commit {
                    hash: format!("{i:040x}"),
                    parents: vec![format!("{:040x}", i + 1)],
                    subject: format!("Change {i}"),
                    ..Default::default()
                })
                .collect();
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    let ide = entity.unwrap();
    cx.simulate_resize(size(px(1200.), px(720.)));
    cx.run_until_parked();
    let current = cx.debug_bounds("log-branch-feature-123").unwrap();
    assert!(current.top() < cx.debug_bounds("log-branch-feature-0").unwrap().top());
    assert!(cx.debug_bounds("log-older").is_none());
    for (first, last) in [
        ("log-branch-feature-0", "log-branch-feature-1999"),
        ("log-commit-0", "log-commit-1999"),
    ] {
        let start = cx.debug_bounds(first).unwrap();
        assert!(start.size.width > px(140.));
        assert!(cx.debug_bounds(last).is_none());
        cx.simulate_event(gpui::ScrollWheelEvent {
            position: start.center(),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-60000.))),
            ..Default::default()
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds(last).is_some(), "{last}");
    }
    assert!(cx.debug_bounds("log-older").is_some());
    cx.update(|w, cx| {
        let branch = ide.read(cx).vcs.branch_search.clone();
        let search = ide.read(cx).vcs.search.clone();
        branch.update(cx, |s, cx| s.set_value("FEATURE-777", w, cx));
        search.update(cx, |s, cx| s.set_value("CHANGE 19", w, cx));
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("log-branch-feature-777").is_some());
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert_eq!(v.vcs.branch_rows(cx).len(), 3);
            assert_eq!(v.vcs.matching(cx).len(), 111);
            assert_eq!(v.vcs.graph(cx).len(), 111);
            w.focus(&v.vcs.log_focus);
            v.vcs.selected = Some(19);
            v.keys(&gpui::Keystroke::parse("down").unwrap(), w, cx);
            assert_eq!(v.vcs.selected, Some(190));
        });
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("log-commit-190").is_some());
    cx.update(|w, cx| {
        let search = ide.read(cx).vcs.search.clone();
        search.update(cx, |s, cx| s.set_value("unmatched", w, cx));
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("log-empty").is_some());
    assert!(cx.debug_bounds("log-older").is_some());
}
