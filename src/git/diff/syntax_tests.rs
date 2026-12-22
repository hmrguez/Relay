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
    for (row, word) in [(&d.rows[0].a, "old"), (&d.rows[0].b, "new")] {
        let l = row.as_ref().unwrap();
        assert_eq!(marked(l), [word]);
        for index in [0, l.text.find('\'').unwrap(), l.text.find(word).unwrap()] {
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

fn marked(line: &SourceLine) -> Vec<&str> {
    line.styles
        .iter()
        .filter(|(_, style)| style.background_color.is_some())
        .map(|(range, _)| &line.text[range.clone()])
        .collect()
}

#[test]
fn word_diff_uses_display_offsets_and_keeps_code_punctuation_separate() -> Result<()> {
    let theme = gpui_component::highlighter::HighlightTheme::default_dark();
    let d = compare(
        Diff::for_path("example.txt", None),
        "\tcafé.user_name(42, '👩‍💻')\r\nkeep\nold line\nend\n",
        "\tcafé.user_id(7, '👩‍🔬')\r\nkeep\nend\nadded line\n",
        &theme,
    )?;
    let old = d.rows[0].a.as_ref().unwrap();
    let new = d.rows[0].b.as_ref().unwrap();
    assert_eq!(marked(old), ["user_name", "42", "👩‍💻"]);
    assert_eq!(marked(new), ["user_id", "7", "👩‍🔬"]);
    assert_ne!(
        old.styles.iter().find_map(|(_, s)| s.background_color),
        new.styles.iter().find_map(|(_, s)| s.background_color)
    );
    for row in &d.rows[1..] {
        for line in row.a.iter().chain(&row.b) {
            assert!(marked(line).is_empty());
        }
    }
    Ok(())
}

#[test]
fn word_diff_marks_only_the_affected_side_of_an_insertion_or_deletion() -> Result<()> {
    let theme = gpui_component::highlighter::HighlightTheme::default_dark();
    let d = compare(
        Diff::for_path("example.txt", None),
        "foo(x)\na != b\n",
        "foo(x, y)\na = b\n",
        &theme,
    )?;
    assert!(marked(d.rows[0].a.as_ref().unwrap()).is_empty());
    assert_eq!(marked(d.rows[0].b.as_ref().unwrap()), [", y"]);
    assert_eq!(marked(d.rows[1].a.as_ref().unwrap()), ["!"]);
    assert!(marked(d.rows[1].b.as_ref().unwrap()).is_empty());
    Ok(())
}
