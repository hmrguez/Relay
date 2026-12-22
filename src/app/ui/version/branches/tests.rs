use super::{Kind, actions, entries, git};

#[test]
fn search_ranks_matches_before_breaking_ties_in_favor_of_local_branches() {
    let repo = git::Repo {
        branch: "feature/dev".into(),
        locals: ["feature/dev", "deploy-preview", "mydev", "develop", "Dev"]
            .map(String::from)
            .into(),
        remotes: ["origin/dev2", "origin/dev1", "origin/Dev"]
            .map(String::from)
            .into(),
        ..Default::default()
    };
    let rows = entries(&repo, &Default::default(), "dev");
    assert_eq!(
        rows.iter().map(|e| e.label.as_str()).collect::<Vec<_>>(),
        [
            "Dev",
            "develop",
            "dev1",
            "dev2",
            "feature/dev",
            "mydev",
            "deploy-preview"
        ]
    );
}

#[test]
fn exact_remote_branch_beats_partial_local_matches_and_commands() {
    let repo = git::Repo {
        locals: vec!["push-fix".into()],
        remotes: vec!["origin/push".into()],
        ..Default::default()
    };
    let rows = entries(&repo, &Default::default(), "push");
    assert!(matches!(&rows[0].kind, Kind::Ref(b) if b == "origin/push"));
    assert_eq!(rows[0].label, "push");
    assert!(rows.iter().any(|e| e.label == "Push"));
}

#[test]
fn search_simplifies_labels_without_changing_refs_or_the_browse_tree() {
    let repo = git::Repo {
        branch: "ui/fix".into(),
        recent: vec!["ui/fix".into()],
        locals: vec!["ui/fix".into()],
        upstreams: [("ui/fix".into(), "origin/ui/fix".into())].into(),
        remotes: ["origin/ui/fix", "origin/ui/fix-all", "fork/ui/fix-more"]
            .map(String::from)
            .into(),
        tags: vec!["fix-v1".into()],
        ..Default::default()
    };
    let rows = entries(&repo, &Default::default(), "fix");
    assert_eq!(
        rows.iter()
            .map(|e| (e.label.as_str(), e.icon))
            .collect::<Vec<_>>(),
        [
            ("ui/fix", "branch"),
            ("ui/fix-all", "globe"),
            ("fork/ui/fix-more", "globe"),
            ("fix-v1", "tag"),
        ]
    );
    assert!(rows.iter().all(|e| e.detail.is_empty()));
    assert!(matches!(&rows[1].kind, Kind::Ref(b) if b == "origin/ui/fix-all"));
    let tree = entries(&repo, &Default::default(), "");
    let row = |label: &str| tree.iter().find(|e| e.label == label).unwrap();
    assert!(row("ui/fix").detail.is_empty());
    assert_eq!(row("fix").detail, "origin/ui/fix");
    assert!(
        tree.iter()
            .any(|e| matches!(&e.kind, Kind::Ref(b) if b == "origin/ui/fix"))
    );
}

#[test]
fn room_for_adjacent_actions() {
    for width in [800., 900., 1024., 1280.] {
        for anchor in [0., 185., 290., 500., 1270.] {
            let x = super::menu_left(anchor, width);
            assert!(x >= 8. && x + super::WIDTH <= width - 8.);
            assert!(x >= super::SUB + 8. || x + super::WIDTH + super::SUB <= width - 8.);
        }
    }
}
#[test]
fn compact_actions_share_a_single_row_and_keep_their_commands() {
    use super::{A, GitAction, Op, quick_count, vertical_step, visual_row};
    let repo = git::Repo::default();
    let rows = entries(&repo, &Default::default(), "");
    assert_eq!(
        rows.iter().map(|e| e.label.as_str()).collect::<Vec<_>>(),
        [
            "Update",
            "Push",
            "Fetch",
            "New Branch…",
            "New Worktree…",
            "Stash Changes…",
            "Apply Latest Stash…"
        ]
    );
    assert!(matches!(
        rows[0].kind,
        Kind::Quick(A::Git(GitAction::Run(Op::Pull)))
    ));
    assert!(matches!(
        rows[1].kind,
        Kind::Quick(A::Git(GitAction::Run(Op::Push)))
    ));
    assert!(matches!(
        rows[2].kind,
        Kind::Quick(A::Git(GitAction::Execute(Op::Fetch)))
    ));
    let quick = quick_count(&rows);
    assert_eq!(quick, 3);
    for i in 0..quick {
        assert_eq!(visual_row(i, quick), 0);
        assert_eq!(vertical_step(i, rows.len(), quick, true), 3);
        assert_eq!(vertical_step(i, rows.len(), quick, false), rows.len() - 1);
    }
    assert_eq!(visual_row(3, quick), 1);
    assert_eq!(vertical_step(3, rows.len(), quick, false), 0);
    let filtered = entries(&repo, &Default::default(), "push");
    assert_eq!(quick_count(&filtered), 1);
    assert_eq!(filtered[0].label, "Push");
}
#[test]
fn search_reveals_nested_branches_and_keeps_actions_scoped() {
    let repo = git::Repo {
        branch: "main".into(),
        recent: vec!["main".into()],
        locals: vec!["main".into(), "ui/review".into()],
        remotes: vec!["origin/staging".into()],
        tags: vec!["v1".into()],
        ..Default::default()
    };
    let mut menu = super::BranchMenu::default();
    menu.collapse_default_groups();
    let visible = |q, name| {
        entries(&repo, &menu.folded, q)
            .iter()
            .any(|e| matches!(&e.kind, Kind::Ref(r) if r == name))
    };
    assert!(visible("", "main"));
    for (query, name) in [
        ("review", "ui/review"),
        ("staging", "origin/staging"),
        ("v1", "v1"),
    ] {
        assert!(!visible("", name));
        assert!(visible(query, name));
    }
    menu.folded.remove("Local");
    assert!(
        entries(&repo, &menu.folded, "")
            .iter()
            .any(|e| matches!(&e.kind,Kind::Ref(r) if r=="ui/review"))
    );
    menu.folded.insert("Local/ui".into());
    assert!(
        !entries(&repo, &menu.folded, "")
            .iter()
            .any(|e| matches!(&e.kind,Kind::Ref(r) if r=="ui/review"))
    );
    for b in ["main", "v1"] {
        assert!(!actions(&repo, b).iter().any(|e| e.label == "Delete…"))
    }
    assert!(
        actions(&repo, "ui/review")
            .iter()
            .any(|e| e.label == "Delete…")
    );
}

#[gpui::test]
fn branch_hover_is_immediate_and_allows_diagonal_travel(cx: &mut gpui::TestAppContext) {
    use super::{Ide, Picker, Preferences};
    use gpui::{AppContext, point, px, size};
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
            v.picker.mode = Some(Picker::Branches);
            v.vcs.repo.locals = vec!["dev".into(), "dev-a".into(), "dev-b".into()];
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    let ide = entity.unwrap();
    cx.simulate_resize(size(px(1000.), px(600.)));
    cx.update(|w, cx| {
        let filter = ide.read(cx).picker.filter.clone();
        filter.update(cx, |s, cx| s.set_value("dev", w, cx));
    });
    cx.run_until_parked();
    let first = cx.debug_bounds("ref-0").unwrap().center();
    let second = cx.debug_bounds("ref-1").unwrap().center();
    let third = cx.debug_bounds("ref-2").unwrap().center();
    let mut hover = |position, expected: &str| {
        cx.simulate_mouse_move(position, None, Default::default());
        cx.run_until_parked();
        cx.update(|_, cx| {
            let submenu = &ide.read(cx).picker.branches.submenu;
            assert_eq!(submenu.as_ref().map(|(b, _)| b.as_str()), Some(expected));
        });
    };
    hover(first, "dev");
    hover(second, "dev-a");
    hover(point(third.x + px(100.), third.y), "dev-a");
    hover(point(third.x + px(210.), third.y), "dev-a");
    hover(third, "dev-b");
}

#[test]
fn routine_branch_actions_skip_confirmation() {
    use super::{A, GitAction, Op, Prompt, commands::run};
    for op in [
        Op::Switch("dev".into(), true),
        Prompt::Create("main".into()).operation("dev".into()),
        Prompt::Rename("dev".into()).operation("next".into()),
        Op::Switch("dev".into(), false),
        Op::Track("origin/dev".into()),
    ] {
        assert!(run(op.clone()) == A::Git(GitAction::Execute(op)));
    }
    for op in [
        Op::Detach("v1".into()),
        Op::Delete("dev".into()),
        Op::Merge("dev".into()),
        Op::SwitchRebase("dev".into(), "main".into()),
        Op::PushBranch("dev".into()),
        Op::Worktree("main".into(), "/project".into()),
    ] {
        assert!(run(op.clone()) == A::Git(GitAction::Run(op)));
    }
}
