mod highlight;
mod words;
use super::git;
use crate::review::Comparison;
use anyhow::{Result, ensure};
use highlight::{SourceLine, highlighted};
use std::{path::Path, sync::Arc};
#[derive(Default)]
pub struct Diff {
    pub path: String,
    pub left: String,
    pub right: String,
    pub rollback: Option<Arc<super::rollback::Rollback>>,
    pub comparison: Option<Arc<Comparison>>,
    pub rows: Vec<Line>,
    pub unified: Vec<(usize, bool)>,
    pub unified_hunks: Vec<usize>,
    pub compact: Vec<(usize, usize)>,
    pub compact_unified: Vec<(usize, usize)>,
    pub hunks: Vec<usize>,
    pub loading: bool,
    pub message: String,
}
impl Diff {
    // Use the same revision labels while the file contents are in flight.
    pub fn for_path(path: &str, revision: Option<&Revision>) -> Self {
        let short = |sha: &str| sha.chars().take(8).collect::<String>();
        let (left, right) = match revision {
            Some(Revision::Pull(source)) => (short(&source.base), short(&source.head)),
            Some(Revision::Against(base)) => (base.clone(), "Local".into()),
            Some(Revision::Commit(h)) => ("Before".into(), short(h)),
            None => ("HEAD".into(), "Local".into()),
        };
        Self {
            path: path.to_owned(),
            left,
            right,
            ..Self::default()
        }
    }

    // Split and unified modes show the same text, in a different order.
    pub fn visible_lines(&self, expanded: bool) -> impl Iterator<Item = &str> {
        let count = if expanded {
            self.rows.len()
        } else {
            self.compact.len()
        };
        (0..count)
            .filter_map(move |i| {
                let (index, hidden) = if expanded { (i, 0) } else { self.compact[i] };
                (hidden == 0).then(|| &self.rows[index])
            })
            .flat_map(|row| row.a.iter().chain(row.b.iter().filter(|_| row.changed)))
            .map(|line| line.text.as_str())
    }
}
// Keep three unchanged lines around each edit. The second value is
// the number of hidden lines represented by a fold marker.
fn compact_rows(changes: impl Iterator<Item = bool>) -> Vec<(usize, usize)> {
    let mut result = vec![];
    let mut start = 0;
    let mut n = 0;
    for (i, changed) in changes.enumerate() {
        n = i + 1;
        if !changed {
            continue;
        }
        let a = if start == 0 { 0 } else { (start + 3).min(i) };
        let b = i.saturating_sub(3);
        if a + 1 < b {
            result.extend((start..a).map(|p| (p, 0)));
            result.push((a, b - a));
            start = b;
        }
        result.extend((start..=i).map(|p| (p, 0)));
        start = i + 1;
    }
    let end = if start == 0 || start + 4 >= n {
        n
    } else {
        start + 3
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
#[derive(Clone)]
pub enum Revision {
    Pull(super::pulls::Source),
    Commit(String),
    Against(String),
}
pub fn diff(
    root: &Path,
    path: &str,
    revision: Option<&Revision>,
    theme: &gpui_component::highlighter::HighlightTheme,
) -> Result<Diff> {
    let mut d = Diff::for_path(path, revision);
    if let Some(Revision::Pull(source)) = revision {
        let (before, after) = source.read(root)?;
        return compare(d, &before, &after, theme);
    }
    let (a, b) = if let Some(Revision::Against(base)) = revision {
        (base.clone(), String::new())
    } else if let Some(Revision::Commit(h)) = revision {
        let parent = git(root, &["log", "-1", "--format=%P", h])?
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_owned();
        d.left = parent.chars().take(8).collect();
        (parent, h.to_owned())
    } else {
        let rollback = Arc::new(super::rollback::Rollback::capture(root, path)?);
        let head = rollback.before().to_owned();
        d.rollback = Some(rollback);
        (head, String::new())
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
    if let Some(local) = d.rollback.clone() {
        return compare(d, &before, local.after(), theme);
    }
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
    compare(d, &before, &after, theme)
}
fn compare(
    d: Diff,
    before: &str,
    after: &str,
    theme: &gpui_component::highlighter::HighlightTheme,
) -> Result<Diff> {
    let ops = crate::review::line_ops(before, after)?;
    Ok(rows(d, before, after, &ops, theme))
}
pub fn render(
    d: Diff,
    comparison: Arc<Comparison>,
    theme: &gpui_component::highlighter::HighlightTheme,
) -> Result<Diff> {
    let [before, after] = &comparison.text;
    let mut d = rows(d, before, after, &comparison.ops, theme);
    d.comparison = Some(comparison);
    Ok(d)
}
fn rows(
    mut d: Diff,
    before: &str,
    after: &str,
    ops: &[similar::DiffOp],
    theme: &gpui_component::highlighter::HighlightTheme,
) -> Diff {
    let path = &d.path;
    let mut old = highlighted(before, path, theme);
    let mut new = highlighted(after, path, theme);
    for op in ops {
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

    words::highlight(&mut d.rows);
    d.compact = compact_rows(d.rows.iter().map(|l| l.changed));
    d.compact_unified = compact_rows(d.unified.iter().map(|(i, _)| d.rows[*i].changed));
    if d.hunks.is_empty() {
        d.message = "No text differences".into()
    }
    d
}
#[cfg(test)]
mod syntax_tests;
