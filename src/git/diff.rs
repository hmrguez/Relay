mod highlight;
use super::git;
use anyhow::{Result, ensure};
use highlight::{SourceLine, highlighted};
use std::{path::Path, time::Duration};
#[derive(Default)]
pub struct Diff {
    pub path: String,
    pub left: String,
    pub right: String,
    pub rows: Vec<Line>,
    pub unified: Vec<(usize, bool)>,
    pub unified_hunks: Vec<usize>,
    pub compact: Vec<(usize, usize)>,
    pub compact_unified: Vec<(usize, usize)>,
    pub max_width: usize,
    pub hunks: Vec<usize>,
    pub message: String,
}
const CONTEXT_LINES: usize = 3;

// Each row records a source index and the number of lines hidden there.
fn compact_rows(changes: impl Iterator<Item = bool>) -> Vec<(usize, usize)> {
    let mut result = vec![];
    let mut start = 0;
    let mut n = 0;
    for (i, changed) in changes.enumerate() {
        n = i + 1;
        if !changed {
            continue;
        }
        let a = if start == 0 {
            0
        } else {
            (start + CONTEXT_LINES).min(i)
        };
        let b = i.saturating_sub(CONTEXT_LINES);
        if a + 1 < b {
            result.extend((start..a).map(|p| (p, 0)));
            result.push((a, b - a));
            start = b;
        }
        result.extend((start..=i).map(|p| (p, 0)));
        start = i + 1;
    }
    let end = if start == 0 || start + CONTEXT_LINES + 1 >= n {
        n
    } else {
        start + CONTEXT_LINES
    };
    result.extend((start..end).map(|p| (p, 0)));
    if end < n {
        result.push((end, n - end))
    }
    result
}
pub struct Line {
    pub a: Option<SourceLine>,
    pub b: Option<SourceLine>,
    pub changed: bool,
}
#[derive(Clone, PartialEq)]
pub enum Revision {
    Commit(String),
    Against(String),
}
pub fn diff(
    root: &Path,
    path: &str,
    revision: Option<&Revision>,
    theme: &gpui_component::highlighter::HighlightTheme,
) -> Result<Diff> {
    let mut d = Diff {
        path: path.to_owned(),
        ..Default::default()
    };
    let (a, b) = if let Some(Revision::Against(base)) = revision {
        d.left = base.clone();
        d.right = "Local".into();
        (base.clone(), String::new())
    } else if let Some(Revision::Commit(h)) = revision {
        let parent = git(root, &["log", "-1", "--format=%P", h])?
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_owned();
        d.right = h[..8].into();
        d.left = parent.chars().take(8).collect();
        (parent, h.to_owned())
    } else {
        d.left = "HEAD".into();
        d.right = "Local".into();
        ("HEAD".into(), String::new())
    };
    let blob = |rev: &str| -> Result<String> {
        if rev.is_empty() {
            return Ok(String::new());
        }
        let spec = format!("{rev}:./{path}");
        let Ok(sz) = git(root, &["cat-file", "-s", &spec]) else {
            return Ok(String::new());
        };
        ensure!(
            sz.trim().parse::<usize>()? <= 5_000_000,
            "File exceeds 5 MB"
        );
        git(root, &["cat-file", "blob", &spec])
    };
    let before = blob(&a)?;
    let file = root.join(path);
    let after = if b.is_empty() {
        if file.is_symlink() {
            file.read_link()?.to_string_lossy().to_string()
        } else if file.exists() {
            crate::project::read(&file)?
        } else {
            String::new()
        }
    } else {
        blob(&b)?
    };
    ensure!(
        !before.contains('\0') && !after.contains('\0'),
        "Binary files differ"
    );
    let mut old = highlighted(&before, path, theme);
    let mut new = highlighted(&after, path, theme);
    d.max_width = old
        .iter()
        .chain(&new)
        .flatten()
        .map(|v| v.text.len())
        .max()
        .unwrap_or(0);
    let delta = similar::TextDiff::configure()
        .timeout(Duration::from_millis(300))
        .diff_lines(&before, &after);
    for op in delta.ops() {
        let left = op.old_range();
        let right = op.new_range();
        let changed = op.tag() != similar::DiffTag::Equal;
        let base = d.rows.len();
        if changed {
            d.hunks.push(base);
            d.unified_hunks.push(d.unified.len());
            d.unified.extend((0..left.len()).map(|i| (base + i, true)));
        }
        d.unified
            .extend((0..right.len()).map(|i| (base + i, false)));
        for i in 0..left.len().max(right.len()) {
            d.rows.push(Line {
                a: if i < left.len() {
                    old[left.start + i].take()
                } else {
                    None
                },
                b: if i < right.len() {
                    new[right.start + i].take()
                } else {
                    None
                },
                changed,
            });
        }
    }
    d.compact = compact_rows(d.rows.iter().map(|l| l.changed));
    d.compact_unified = compact_rows(d.unified.iter().map(|(i, _)| d.rows[*i].changed));
    if d.hunks.is_empty() {
        d.message = "No text differences".into()
    }
    Ok(d)
}
#[cfg(test)]
mod syntax_tests {
    use super::*;
    #[test]
    fn compact_diff_preserves_hunks() {
        let folded = compact_rows((0..40).map(|i| i == 3 || i == 30));
        assert_eq!(&folded[7..9], &[(7, 20), (27, 0)]);
        assert!(folded.contains(&(30, 0)));
        assert_eq!(folded.last(), Some(&(34, 6)));
    }
    #[test]
    fn avoid_folding_a_single_line_between_edits() {
        let between = |gap| compact_rows((0..gap + 2).map(|i| i == 0 || i == gap + 1));
        let single = between(7);
        assert_eq!(single, (0..9).map(|i| (i, 0)).collect::<Vec<_>>());

        let separated = between(8);
        assert_eq!(&separated[3..6], &[(3, 0), (4, 2), (6, 0)]);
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
}
