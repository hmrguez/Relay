use super::*;
use crate::app::vcs::groups::{Action as G, Level};
use std::process::Command;

fn click(cx: &mut VisualTestContext, id: &'static str) {
    let p = cx
        .debug_bounds(id)
        .unwrap_or_else(|| panic!("missing {id}"))
        .center();
    cx.simulate_click(p, Modifiers::default());
    cx.run_until_parked();
}
fn review<'a>(
    cx: &'a mut TestAppContext,
    text: &str,
) -> (tempfile::TempDir, Entity<Ide>, &'a mut VisualTestContext) {
    let (dir, ide, cx) = super::review(cx, text);
    cx.update(|_, cx| {
        let mut prefs = cx.global::<Preferences>().clone();
        prefs.behavior.review_groups = true;
        cx.set_global(prefs);
        ide.update(cx, |_, cx| cx.notify());
    });
    cx.run_until_parked();
    (dir, ide, cx)
}

#[gpui::test]
fn local_groups_are_explicit_and_never_stage_or_check_on_visit(cx: &mut TestAppContext) {
    let (dir, ide, cx) = review(cx, "unrelated");
    let root = dir.path();
    assert!(
        Command::new("git")
            .current_dir(root)
            .arg("init")
            .output()
            .unwrap()
            .status
            .success()
    );
    fs::write(root.join("flow.ts"),"export function save() {\n db.create();\n return 1;\n}\nexport function read() { return 1 }").unwrap();
    cx.update(|_, cx| {
        ide.update(cx, |v, cx| {
            v.panel = Panel::Commit;
            v.check_files(vec!["flow.ts".into()], cx);
            v.git_refresh(true, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| assert!(ide.read(cx).vcs.queues[0].job.is_none()));
    click(cx, "review-Groups");
    cx.update(|_, cx| {
        let v = ide.read(cx);
        let q = &v.vcs.queues[0];
        assert!(q.ready, "{}", q.message);
        assert!(q.checked.is_empty());
        assert_eq!(q.current, Some(1));
        assert_eq!(v.vcs.diff.path, "flow.ts");
    });
    cx.simulate_keystrokes("k enter");
    cx.run_until_parked();
    assert_eq!(
        cx.debug_bounds("group-edit-1").unwrap().size.height,
        px(29.)
    );
    click(cx, "check-edit-1");
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    cx.update(|_, cx| {
        let q = &ide.read(cx).vcs.queues[0];
        assert!(q.level == Level::Group(0));
        assert_ne!(q.current, Some(1));
        assert!(q.checked.contains(&1));
    });
    click(cx, "review-Files");
    click(cx, "review-Groups");
    fs::write(root.join("test.txt"), "updated on disk").unwrap();
    cx.update(|_, cx| ide.update(cx, |v, cx| v.git_refresh(false, cx)));
    cx.run_until_parked();
    click(cx, "groups-stale");
    cx.update(|_, cx| {
        let g = &ide.read(cx).vcs;
        assert!(g.queues[0].checked.contains(&1));
        assert_eq!(g.checked.len(), 1);
        assert!(g.checked.contains_key("flow.ts"));
    });
    cx.simulate_keystrokes("escape escape");
    cx.run_until_parked();
    cx.update(|_, cx| assert!(!ide.read(cx).vcs.queues[0].active));
}
#[gpui::test]
fn master_switch_cancels_pending_and_skips_new_reviews(cx: &mut TestAppContext) {
    let (_dir, ide, cx) = review(cx, "hello");
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            v.panel = Panel::Commit;
            v.act(A::Git(GitAction::Guided(G::Show(true))), w, cx);
            let job = v.vcs.queues[0].job.clone().unwrap();
            let mut prefs = cx.global::<Preferences>().clone();
            let old = prefs.behavior;
            prefs.behavior.review_groups = false;
            cx.set_global(prefs);
            v.apply_groups(old, cx);
            assert!(job.cancelled.load(std::sync::atomic::Ordering::Relaxed));
            v.act(A::Review, w, cx);
            v.act(A::Git(GitAction::Guided(G::Show(true))), w, cx);
        })
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("review-Groups").is_none());
    cx.update(|_, cx| {
        let q = &ide.read(cx).vcs.queues[0];
        assert!(!q.ready && !q.active && q.job.is_none() && q.outline.files.is_empty());
    });
}
#[gpui::test]
fn search_accepts_navigation_letters_and_traces_both_directions(cx: &mut TestAppContext) {
    let (dir, ide, cx) = review(cx, "unrelated");
    let root = dir.path();
    assert!(
        Command::new("git")
            .current_dir(root)
            .arg("init")
            .output()
            .unwrap()
            .status
            .success()
    );
    fs::write(
        root.join("job.ts"),
        "export function kickJob() { return 1 }",
    )
    .unwrap();
    fs::write(
        root.join("view.ts"),
        "import {kickJob} from './job';\nexport function render() { return kickJob() }",
    )
    .unwrap();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            v.panel = Panel::Commit;
            v.act(A::Git(GitAction::Guided(G::Show(true))), w, cx);
        })
    });
    cx.run_until_parked();
    click(cx, "group-search");
    cx.simulate_keystrokes("k i c k j o b");
    cx.run_until_parked();
    cx.update(|_, cx| {
        let q = &ide.read(cx).vcs.queues[0];
        assert_eq!(q.query, "kickjob");
        assert_eq!(q.ids().len(), 2);
    });
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert_eq!(v.vcs.diff.path, "job.ts");
            v.act(A::Git(GitAction::Guided(G::Related)), w, cx);
            let q = &v.vcs.queues[0];
            assert_eq!(q.ids().len(), 1);
        })
    });
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    cx.update(|_, cx| {
        let g = &ide.read(cx).vcs;
        assert_eq!(g.diff.path, "view.ts");
        assert!(g.queues[0].checked.is_empty());
    });
}
#[gpui::test]
fn saving_settings_disables_a_remembered_review_and_drops_snapshot(cx: &mut TestAppContext) {
    let (dir, ide, cx) = review(cx, "hello");
    assert!(
        Command::new("git")
            .current_dir(dir.path())
            .arg("init")
            .output()
            .unwrap()
            .status
            .success()
    );
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            v.settings.review_groups = [true, true];
            v.act(A::Review, w, cx)
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| assert!(ide.read(cx).vcs.diff.comparison.is_some()));
    click(cx, "review-Files");
    click(cx, "file-groups");
    cx.update(|_, cx| assert!(matches!(ide.read(cx).vcs.queues[0].level, Level::File(0))));
    cx.simulate_keystrokes("cmd-,");
    cx.run_until_parked();
    cx.simulate_keystrokes("cmd-f");
    cx.simulate_input("enable review groups");
    cx.run_until_parked();
    click(cx, "hit-Enable review groups");
    click(cx, "switch-Enable review groups");
    click(cx, "save-settings");
    let prefs: Preferences =
        serde_json::from_slice(&fs::read(dir.path().join("preferences.json")).unwrap()).unwrap();
    assert!(!prefs.behavior.review_groups);
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert!(v.vcs.diff.comparison.is_none());
            assert!(!v.vcs.queues[0].active && !v.vcs.queues[0].ready);
            v.act(A::Review, w, cx)
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        let g = &ide.read(cx).vcs;
        assert!(
            g.queues
                .iter()
                .all(|q| q.job.is_none() && !q.ready && !q.active)
        );
        assert!(g.diff.comparison.is_none());
        assert!(!g.diff.rows.is_empty());
    });
}
mod range;

#[gpui::test]
fn fresh_preferences_skip_even_remembered_reviews(cx: &mut TestAppContext) {
    let (_dir, ide, cx) = super::review(cx, "hello");
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert!(!cx.global::<Preferences>().behavior.review_groups);
            v.settings.review_groups = [true, true];
            v.act(A::Review, w, cx);
            v.act(A::Git(GitAction::Guided(G::Show(true))), w, cx);
        })
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("review-Groups").is_none());
    cx.update(|_, cx| {
        let g = &ide.read(cx).vcs;
        assert!(
            g.queues
                .iter()
                .all(|q| !q.ready && !q.active && q.job.is_none())
        );
        assert!(g.diff.comparison.is_none());
    });
}
