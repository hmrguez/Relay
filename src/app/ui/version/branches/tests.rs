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
    assert!(
        tree.iter()
            .any(|e| e.label == "fix" && e.detail == "origin/ui/fix")
    );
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
        locals: vec!["main".into(), "ui/review".into()],
        tags: vec!["v1".into()],
        ..Default::default()
    };
    let mut menu = super::BranchMenu::default();
    menu.collapse_local();
    let visible = |q| {
        entries(&repo, &menu.folded, q)
            .iter()
            .any(|e| matches!(&e.kind,Kind::Ref(r) if r=="ui/review"))
    };
    assert!(!visible(""));
    assert!(visible("review"));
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
