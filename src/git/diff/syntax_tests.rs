use super::*;
#[test]
fn compact_diff_preserves_hunks() {
    let folded = compact_rows((0..40).map(|i| i == 3 || i == 30));
    assert_eq!(&folded[7..9], &[(7, 20), (27, 0)]);
    assert!(folded.contains(&(30, 0)));
    assert_eq!(folded.last(), Some(&(34, 6)));
}
#[test]
fn both_revisions_have_token_colors() -> Result<()> {
    crate::language::register_syntax();
    let repo = tempfile::tempdir()?;
    let root = repo.path();
    git(root, &["init"])?;
    let p = "highlight.tsx";
    std::fs::write(root.join(p), "const café = 'old'\n/* hello\nthere */\n")?;
    git(root, &["add", p])?;
    git(
        root,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "core.hooksPath=/dev/null",
            "commit",
            "--no-gpg-sign",
            "-m",
            "init",
        ],
    )?;
    std::fs::write(root.join(p), "const café = 'new'\n/* hello\nthere */\n")?;
    let theme = gpui_component::highlighter::HighlightTheme::default_dark();
    let d = diff(root, p, None, &theme)?;
    for row in [&d.rows[0].a, &d.rows[0].b] {
        let l = row.as_ref().unwrap();
        for index in [0, l.text.find('\'').unwrap()] {
            assert!(
                l.styles
                    .iter()
                    .any(|(r, s)| r.contains(&index) && s.color.is_some())
            );
        }
    }
    assert!(
        d.rows[2]
            .b
            .as_ref()
            .unwrap()
            .styles
            .iter()
            .any(|(_, s)| s.color.is_some())
    );
    Ok(())
}
