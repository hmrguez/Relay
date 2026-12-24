use super::*;
use git::review::Range;
#[gpui::test]
fn branch_review_can_compare_an_origin_then_return_to_real_lines(cx: &mut TestAppContext) {
    let (dir, ide, cx) = review(cx, "hello");
    let root = dir.path();
    let run = |args: &[&str]| {
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(args)
                .output()
                .unwrap()
                .status
                .success()
        );
    };
    run(&["init"]);
    let text = "export function subtotal(items: Item[]) {\n const subtotal = items.reduce((sum, item) => sum + item.price, 0);\n return subtotal * 2;\n}";
    fs::write(root.join("old.ts"), text).unwrap();
    let calc = "function calculate(){\n const a=1;\n log();\n const b=2;\n log();\n const c=3;\n log();\n const d=4;\n}";
    fs::write(root.join("calc.ts"), calc).unwrap();
    run(&["add", "."]);
    run(&[
        "-c",
        "user.email=test@example.invalid",
        "-c",
        "user.name=Test",
        "-c",
        "core.hooksPath=/dev/null",
        "commit",
        "-m",
        "test",
        "--no-gpg-sign",
    ]);
    fs::rename(root.join("old.ts"), root.join("new.ts")).unwrap();
    fs::write(root.join("new.ts"), text.replace("* 2", "* 3")).unwrap();
    fs::write(root.join("calc.ts"), calc.replace('=', " = ")).unwrap();
    run(&["add", "."]);
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let mut prefs = cx.global::<Preferences>().clone();
            prefs.behavior.group_compress = true;
            cx.set_global(prefs);
            v.act(
                A::Git(GitAction::ReviewRange(Range::Working("HEAD".into()))),
                w,
                cx,
            );
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        let v = ide.read(cx);
        assert_eq!(v.group_mode(), Some(2));
        let q = &v.vcs.queues[2];
        assert!(q.ready, "{}", q.message);
        assert!(q.outline.origins.contains_key(&q.current.unwrap()));
        assert!(matches!(v.vcs.revision, Some(git::Revision::Against(_))));
    });
    click(cx, "compare-origin");
    assert!(cx.debug_bounds("back-to-source").is_some());
    click(cx, "back-to-source");
    cx.update(|_, cx| assert!(!ide.read(cx).vcs.queues[2].comparing));
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let id = *v.vcs.queues[2].outline.batches.keys().next().unwrap();
            v.act(A::Git(GitAction::Guided(G::Select(id))), w, cx)
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(ide.read(cx).vcs.queues[2].ids().len(), 1));
    click(cx, "toggle-set");
    cx.update(|_, cx| assert_eq!(ide.read(cx).vcs.queues[2].ids().len(), 4));
    click(cx, "promote-edit");
    click(cx, "toggle-set");
    cx.update(|_, cx| assert_eq!(ide.read(cx).vcs.queues[2].ids().len(), 2));
    click(cx, "expand-sets");
    click(cx, "group-file");
    cx.update(|_, cx| assert!(matches!(ide.read(cx).vcs.queues[2].level, Level::File(_))));
    click(cx, "group-unchecked");
    cx.update(|_, cx| assert!(ide.read(cx).vcs.queues[2].level == Level::Unchecked));
    click(cx, "leave-range");
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert!(!v.vcs.queues[2].active);
            v.act(
                A::Git(GitAction::ReviewRange(Range::Commit("HEAD".into()))),
                w,
                cx,
            );
            let job = v.vcs.queues[2].job.clone().unwrap();
            let mut prefs = cx.global::<Preferences>().clone();
            let old = prefs.behavior;
            prefs.behavior.review_groups = false;
            cx.set_global(prefs);
            v.apply_groups(old, cx);
            assert!(job.cancelled.load(std::sync::atomic::Ordering::Relaxed));
            v.act(
                A::Git(GitAction::ReviewRange(Range::Working("HEAD".into()))),
                w,
                cx,
            );
            assert!(v.vcs.queues[2].job.is_none());
        })
    });
}
