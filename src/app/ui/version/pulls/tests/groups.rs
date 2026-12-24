use super::super::{A, GitAction, Tab};
use super::*;
use crate::app::vcs::groups::Action as G;

fn setup(cx: &mut TestAppContext) -> (tempfile::TempDir, Entity<Ide>, &mut VisualTestContext) {
    let (dir, ide, cx) = super::setup(cx);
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
fn groups_use_pinned_rename_sources_and_preserve_thread_return(cx: &mut TestAppContext) {
    let (_dir, ide, cx) = setup(cx);
    let point = cx.debug_bounds("pr-tab-1").unwrap().center();
    cx.simulate_click(point, Modifiers::default());
    cx.run_until_parked();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let q = &v.vcs.queues[1];
            assert!(q.ready, "{}", q.message);
            assert!(v.vcs.pulls.tab == Tab::Groups);
            assert_eq!(q.outline.edits.len(), 3);
            assert_eq!(q.outline.files[0].previous.as_deref(), Some("old.txt"));
            let source = q.outline.files[0].source.as_ref().unwrap();
            assert!(source.text[0].starts_with("old\n"));
            assert!(source.text[1].starts_with("new\n"));
            assert!(q.checked.is_empty());
            v.act(A::Git(GitAction::Guided(G::Select(0))), w, cx);
            v.act(A::Git(GitAction::Guided(G::Check(0))), w, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert_eq!(v.vcs.pull_index(), Some(0));
            assert_eq!(v.vcs.hunk, 0);
            v.act(pr(P::Thread(0)), w, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert_eq!(v.vcs.hunk, 1);
            assert!(v.group_mode().is_none());
            assert_eq!(v.vcs.pulls.thread, Some(0));
            v.act(pr(P::Tab(Tab::Groups)), w, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        let g = &ide.read(cx).vcs;
        assert_eq!(g.hunk, 0);
        assert_eq!(g.queues[1].current, Some(0));
        assert!(g.queues[1].checked.contains(&0));
        assert!(g.pulls.viewed.is_empty());
        assert!(g.pulls.draft().is_none());
    });
    cx.simulate_keystrokes("]");
    cx.run_until_parked();
    cx.update(|_, cx| {
        let g = &ide.read(cx).vcs;
        assert!(g.pulls.tab == Tab::Files);
        assert_eq!(g.pull_index(), Some(1));
    });
}
#[gpui::test]
fn disabled_pr_groups_do_not_read_any_review_sources(cx: &mut TestAppContext) {
    let (_dir, ide, cx) = setup(cx);
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let mut prefs = cx.global::<Preferences>().clone();
            let old = prefs.behavior;
            prefs.behavior.review_groups = false;
            cx.set_global(prefs);
            v.settings.review_groups = [true, true];
            v.apply_groups(old, cx);
            v.index_groups(1, cx);
            v.act(pr(P::Tab(Tab::Groups)), w, cx);
            assert!(v.vcs.queues[1].job.is_none());
            assert!(v.vcs.pulls.tab == Tab::Files);
            v.act(pr(P::File(0)), w, cx);
        })
    });
    cx.run_until_parked();
    // With groups disabled the tab following Files goes straight to Discussion.
    let second = cx.debug_bounds("pr-tab-1").unwrap().center();
    cx.simulate_click(second, Modifiers::default());
    cx.run_until_parked();
    cx.update(|_, cx| assert!(ide.read(cx).vcs.pulls.tab == Tab::Comments));
    cx.update(|_, cx| {
        let g = &ide.read(cx).vcs;
        assert!(g.queues[1].outline.files.is_empty() && !g.queues[1].ready);
        assert!(g.diff.comparison.is_none());
        assert_eq!(g.pull_index(), Some(0));
    });
}
#[gpui::test]
fn deleted_edits_jump_to_the_old_side_in_unified_view(cx: &mut TestAppContext) {
    let (_dir, ide, cx) = setup(cx);
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let review = v.vcs.pulls.review.as_mut().unwrap();
            review.files[0].filename = "old.txt".into();
            review.files[0].status = "removed".into();
            review.files[0].previous_filename = None;
            v.act(pr(P::Tab(Tab::Groups)), w, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let q = &v.vcs.queues[1];
            assert_eq!(q.outline.edits[0].target(), Some((true, 1)));
            v.act(A::Git(GitAction::Guided(G::Select(0))), w, cx);
            v.act(A::Git(GitAction::ToggleDiff(true)), w, cx);
            v.act(A::Git(GitAction::Expand), w, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        let g = &ide.read(cx).vcs;
        assert_eq!(g.diff.rows[0].a.as_ref().unwrap().text, "old");
        assert!(g.diff.rows[0].b.is_none());
        assert_eq!(g.diff.unified[0], (0, true));
    });
}

#[gpui::test]
fn switching_revision_cancels_index_and_keeps_drafts_separate(cx: &mut TestAppContext) {
    let (_dir, ide, cx) = setup(cx);
    cx.update(|w, cx| ide.update(cx, |v, cx| v.act(pr(P::File(0)), w, cx)));
    cx.run_until_parked();
    let line = cx.debug_bounds("pr-line-false-1").unwrap().center();
    cx.simulate_click(line, Modifiers::default());
    cx.simulate_keystrokes("n o t e cmd-enter");
    cx.run_until_parked();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            v.act(pr(P::Tab(Tab::Groups)), w, cx);
            let token = v.vcs.queues[1].job.clone().unwrap();
            assert_eq!(v.vcs.pulls.draft().unwrap().notes(cx).len(), 1);
            let mut next = v.vcs.pulls.rows[0].clone();
            next.number = 4;
            next.url = "offline/pull/4".into();
            v.vcs.pulls.rows.push(next);
            v.act(pr(P::Open(1)), w, cx);
            assert!(token.cancelled.load(std::sync::atomic::Ordering::Relaxed));
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        let v = ide.read(cx);
        assert!(!v.vcs.queues[1].ready);
        assert!(v.vcs.queues[1].outline.edits.is_empty());
    });
}

#[gpui::test]
fn origin_is_read_only_and_compressed_pr_uses_the_head_tree(cx: &mut TestAppContext) {
    let (dir, ide, cx) = setup(cx);
    let root = dir.path();
    let tree = || {
        git(root, &["add", "."]);
        git(root, &["write-tree"])
    };
    let text = "export function subtotal(items: Item[]) {\n const subtotal = items.reduce((sum, item) => sum + item.price, 0);\n return subtotal * 2;\n}";
    fs::write(root.join("old.ts"), text).unwrap();
    let calc = "function calculate(){\n const a=1;\n log();\n const b=2;\n log();\n const c=3;\n log();\n const d=4;\n}";
    fs::write(root.join("calc.ts"), calc).unwrap();
    let base = tree();
    fs::remove_file(root.join("old.ts")).unwrap();
    fs::write(root.join("new.ts"), text.replace("* 2", "* 3")).unwrap();
    fs::write(root.join("calc.ts"), calc.replace('=', " = ")).unwrap();
    let head = tree();
    fs::write(root.join("calc.ts"), "unrelated checkout").unwrap();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let mut prefs = cx.global::<Preferences>().clone();
            prefs.behavior.group_compress = true;
            cx.set_global(prefs);
            let review = v.vcs.pulls.review.as_mut().unwrap();
            review.base = base;
            review.pull.head_ref_oid = head;
            review.files = serde_json::from_value(json!([
                {"filename":"new.ts","status":"added","additions":4,"deletions":0},
                {"filename":"old.ts","status":"removed","additions":0,"deletions":4},
                {"filename":"calc.ts","status":"modified","additions":4,"deletions":4}
            ]))
            .unwrap();
            v.act(pr(P::Tab(Tab::Groups)), w, cx)
        })
    });
    cx.run_until_parked();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let q = &v.vcs.queues[1];
            assert!(q.ready, "{}", q.message);
            assert!(q.outline.origins.contains_key(&q.current.unwrap()));
            v.act(A::Git(GitAction::Guided(G::Compare(true))), w, cx);
        })
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("back-to-source").is_some());
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let q = &v.vcs.queues[1];
            assert!(!q.comparing && q.active);
            let id = *q.outline.batches.keys().next().unwrap();
            v.act(A::Git(GitAction::Guided(G::Select(id))), w, cx)
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        let g = &ide.read(cx).vcs;
        assert_eq!(g.queues[1].ids().len(), 1);
        assert_eq!(g.pull_index(), Some(2));
        assert!(g.diff.comparison.as_ref().unwrap().text[1].contains("a = 1"));
        assert!(g.pulls.viewed.is_empty() && g.pulls.draft().is_none());
    });
}
