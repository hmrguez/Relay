use super::{Ide, P, Panel, Preferences, Review, fs, pr};
use gpui::{AppContext, Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use serde_json::json;
use std::path::Path;
use std::process::Command;

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap().trim().into()
}

fn setup(cx: &mut TestAppContext) -> (tempfile::TempDir, Entity<Ide>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        cx.set_global(prefs);
    });
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init"]);
    let tree = || {
        git(root, &["add", "."]);
        git(root, &["write-tree"])
    };
    fs::write(root.join("old.txt"), "old\na\nb\nc\nd\ne\nf\ng\nh\nold\n").unwrap();
    let base = tree();
    fs::remove_file(root.join("old.txt")).unwrap();
    fs::write(root.join("new.txt"), "new\na\nb\nc\nd\ne\nf\ng\nh\nnew\n").unwrap();
    fs::write(root.join("more.txt"), "extra\n").unwrap();
    let head = tree();
    fs::write(root.join("new.txt"), "uncommitted").unwrap();
    let review=Review{
        pull:serde_json::from_value(json!({"title":"Review","number":1,"isDraft":true,"author":{"login":"dev"},"url":"https://github.com/example/test/pull/1",
            "baseRefOid":base,"headRefOid":head,"headRefName":"feature","baseRefName":"main"})).unwrap(),
        discussion:serde_json::from_value(json!({"body":"Summary","changedFiles":2,"headRefOid":head,"baseRefOid":base,
            "comments":[],"reviews":[],"reviewThreads":[{"path":"new.txt","line":10,"diffSide":"LEFT","isResolved":false,"isOutdated":false,
            "comments":[{"body":"Old side","createdAt":"2026-01-01"}]}]})).unwrap(),
        base,
        files:serde_json::from_value(json!([{"filename":"new.txt","previous_filename":"old.txt","status":"renamed","additions":2,"deletions":2},
            {"filename":"more.txt","status":"added","additions":1,"deletions":0}])).unwrap(),
    };
    let mut entity = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut ide = Ide::new(root.to_owned(), w, cx);
            ide.load_id += 1;
            ide.ready = true;
            ide.panel = Panel::Pulls;
            ide.vcs.pulls.rows.push(review.pull.clone());
            ide.vcs.pulls.browsing = false;
            ide.vcs.pulls.review = Some(review);
            ide
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    cx.simulate_resize(size(px(1000.), px(640.)));
    cx.run_until_parked();
    (dir, entity.unwrap(), cx)
}

#[gpui::test]
fn pull_navigation_uses_both_revisions_and_keeps_the_checkout(cx: &mut TestAppContext) {
    let (dir, ide, cx) = setup(cx);
    let point = cx.debug_bounds("pr-file-0").unwrap().center();
    cx.simulate_click(point, Modifiers::default());
    cx.run_until_parked();
    let check = |cx: &mut VisualTestContext, index, hunk| {
        cx.update(|_, cx| {
            let g = &ide.read(cx).vcs;
            assert_eq!(g.pull_index(), Some(index));
            assert_eq!(g.hunk, hunk);
            assert!(g.diff.message.is_empty(), "{}", g.diff.message);
            if index == 0 {
                assert_eq!(g.diff.hunks.len(), 2);
                assert_eq!(g.diff.rows[0].a.as_ref().unwrap().text, "old");
                assert_eq!(g.diff.rows[0].b.as_ref().unwrap().text, "new");
            }
        });
    };
    check(cx, 0, 0);
    for (key, index, hunk) in [("j", 0, 1), ("j", 1, 0), ("k", 0, 1), ("k", 0, 0)] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        check(cx, index, hunk);
    }
    cx.update(|w, cx| ide.update(cx, |v, cx| v.act(pr(P::Thread(0)), w, cx)));
    cx.run_until_parked();
    check(cx, 0, 1);
    assert_eq!(
        fs::read_to_string(dir.path().join("new.txt")).unwrap(),
        "uncommitted"
    );
}
