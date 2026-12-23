use super::*;
#[test]
fn disk_capture_handles_staging_deletion_untracked_and_limits() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    git(root, &["init"])?;
    fs::write(root.join("a\nb.ts"), "const a=0")?;
    fs::write(root.join("deleted"), "old\n")?;
    git(root, &["add", "."])?;
    git(
        root,
        &[
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "user.name=Test",
            "-c",
            "core.hooksPath=/dev/null",
            "commit",
            "-m",
            "base",
            "--no-gpg-sign",
        ],
    )?;
    fs::write(root.join("a\nb.ts"), "const a=1")?;
    git(root, &["add", "."])?;
    fs::write(root.join("a\nb.ts"), "const a=2")?;
    fs::remove_file(root.join("deleted"))?;
    fs::write(root.join("empty"), "")?;
    fs::write(root.join("binary"), [0, 1])?;
    std::os::unix::fs::symlink("empty", root.join("link"))?;
    let job = Job::default();
    let snapshot = job.local(
        root,
        Rules::default(),
        Budget {
            files: 10,
            bytes: 1000,
        },
    )?;
    let f = &snapshot.outline.files;
    let get = |p: &str| &f.iter().find(|f| f.path == p).unwrap().source;
    assert_eq!(f.len(), 5);
    assert_eq!(
        get("a\nb.ts").as_ref().unwrap().text,
        [Arc::from("const a=0"), Arc::from("const a=2")]
    );
    assert!(get("binary").is_err() && get("link").is_err());
    assert_eq!(
        get("deleted").as_ref().unwrap().text,
        [Arc::from("old\n"), Arc::from("")]
    );
    assert!(get("empty").as_ref().unwrap().ops.is_empty());
    assert_eq!(git(root, &["show", ":a\nb.ts"])?, "const a=1");
    let limited = job.local(
        root,
        Rules::default(),
        Budget {
            files: 1,
            bytes: 1000,
        },
    )?;
    assert_eq!(limited.outline.files.len(), 5);
    assert!(limited.outline.files[1..].iter().all(|f| f.source.is_err()));
    Ok(())
}

#[test]
fn commit_groups_use_first_parent_and_working_groups_pin_the_branch() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    git(root, &["init"])?;
    let commit = || -> Result<()> {
        git(root, &["add", "."])?;
        git(
            root,
            &[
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
            ],
        )?;
        Ok(())
    };
    fs::write(root.join("file.ts"), "const a=1;")?;
    fs::write(root.join("gone"), "deleted")?;
    commit()?;
    git(root, &["branch", "base"])?;
    fs::remove_file(root.join("gone"))?;
    fs::write(root.join("file.ts"), "const a=2;")?;
    commit()?;
    fs::write(root.join("file.ts"), "const a=3;")?;
    let read = |range| {
        Job::default().range(
            root,
            &range,
            Rules::default(),
            Budget {
                files: 10,
                bytes: 1024,
            },
        )
    };
    let (first, _) = read(Range::Commit("base".into()))?;
    assert_eq!(first.outline.files.len(), 2);
    assert!(first.outline.files.iter().all(|f| f.status == "A"));
    let (commit, _) = read(Range::Commit("HEAD".into()))?;
    let (work, pinned) = read(Range::Working("base".into()))?;
    for (snapshot, expected) in [(&commit, "const a=2;"), (&work, "const a=3;")] {
        let f = &snapshot.outline.files;
        assert_eq!(
            f[0].source.as_ref().unwrap().text,
            [Arc::from("const a=1;"), Arc::from(expected)]
        );
        assert_eq!(f[1].status, "D");
    }
    assert!(
        matches!(pinned,super::super::Revision::Against(h) if h==git(root,&["rev-parse","base"])?.trim())
    );
    fs::write(root.join("file.ts"), "another edit")?;
    assert!(work.local.unwrap() != Range::Working("base".into()).stamp(root)?);
    Ok(())
}
