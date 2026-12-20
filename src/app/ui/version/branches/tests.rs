use super::{Kind, actions, entries, git};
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
