use super::*;
#[test]
fn branch_actions_use_local_refs_without_forcing_changes() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    git(root, &["init", "-b", "main"])?;
    git(root, &["config", "core.hooksPath", "/dev/null"])?;
    git(
        root,
        &[
            "-c",
            "user.name=Relay",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-m",
            "initial",
            "--allow-empty",
            "--no-gpg-sign",
        ],
    )?;
    run(
        root,
        &Operation::CreateFrom("main".into(), "ui/menus".into()),
    )?;
    run(
        root,
        &Operation::SwitchRebase("main".into(), "ui/menus".into()),
    )?;
    assert_eq!(current_branch(root), "main");
    let other = dir.path().join("preview");
    run(
        root,
        &Operation::Worktree("ui/menus".into(), other.display().to_string()),
    )?;
    assert_ne!(current_branch(&other), "main");
    assert!(run(root, &Operation::Rename("main".into(), "ui/menus".into())).is_err());
    Ok(())
}
#[test]
fn selective_commit_and_history() -> Result<()> {
    let t = tempfile::tempdir()?;
    let root = t.path();
    git(root, &["init", "-b", "main"])?;
    for (k, v) in [
        ("user.email", "test@example.invalid"),
        ("user.name", "Relay"),
        ("commit.gpgsign", "false"),
        ("core.hooksPath", "/dev/null"),
    ] {
        git(root, &["config", k, v])?;
    }
    let write = |p: &str, s: &str| std::fs::write(root.join(p), s).unwrap();
    let commit = |path: &str| {
        run(
            root,
            &Operation::Commit {
                paths: vec![Selected::read(
                    root,
                    path.into(),
                    Stamp::read(&root.join(path))?,
                )?],
                msg: "subject".into(),
                push: false,
                amend: false,
            },
        )
    };
    write("a [1].ts", "a\nb\n");
    commit("a [1].ts")?;
    write("a [1].ts", "a\nc\nd\n");
    write("keep", "staged");
    run(root, &Operation::Stage("keep".into()))?;
    let theme = gpui_component::highlighter::HighlightTheme::default_dark();
    let delta = diff(root, "a [1].ts", None, &theme)?;
    assert_eq!(delta.hunks, [1]);
    assert_eq!(
        delta.unified,
        [(0, false), (1, true), (1, false), (2, false)]
    );
    commit("a [1].ts")?;
    assert_eq!(
        git(root, &["diff", "--cached", "--name-only"])?.trim(),
        "keep"
    );
    let f = Filter {
        file: Some("a [1].ts".into()),
        lines: Some((2, 2)),
        ..Default::default()
    };
    let log = log(root, &f)?;
    assert_eq!(log.len(), 2);
    let h = &log[0].hash;
    assert_eq!(files(root, h)?[0].path, "a [1].ts");
    assert_eq!(
        diff(root, "a [1].ts", Some(&Revision::Commit(h.into())), &theme)?.hunks,
        [1]
    );
    assert!(blame(root, "a [1].ts", (2, 2))?.contains("Relay"));
    run(root, &Operation::Switch("topic".into(), true))?;
    run(root, &Operation::Switch("main".into(), false))?;
    assert!(status(root)?.recent.contains(&"topic".to_string()));
    run(root, &Operation::Rename("topic".into(), "another".into()))?;
    run(
        root,
        &Operation::CreateFrom("another".into(), "branch-test".into()),
    )?;
    run(root, &Operation::Delete("another".into()))?;
    assert_eq!(status(root)?.branch, "branch-test");
    assert!(working_files(root, "main")?.contains(&"keep".to_owned()));
    assert_eq!(
        diff(
            root,
            "keep",
            Some(&Revision::Against("main".into())),
            &theme
        )?
        .left,
        "main"
    );
    write("keep", "both");
    assert!(commit("keep").is_err());
    Ok(())
}
