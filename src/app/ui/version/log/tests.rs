use super::{Ide, Preferences, commit_width};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};

#[gpui::test]
fn target_selects_current_history_with_branches_hidden(cx: &mut TestAppContext) {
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
    let button = cx.debug_bounds("current-branch-history").unwrap();
    cx.simulate_click(button.center(), Modifiers::default());
    cx.run_until_parked();
    cx.update(|_, cx| {
        let vcs = &entity.unwrap().read(cx).vcs;
        assert!(!vcs.branches);
        assert_eq!(vcs.filter.branch, "HEAD");
        assert!(vcs.filter.file.is_none());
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
