use super::{Change, git};
use anyhow::{Result, ensure};
use std::path::Path;
#[derive(Clone, Default)]
pub struct Commit {
    pub hash: String,
    pub refs: String,
    pub author: String,
    pub date: String,
    pub subject: String,
    pub body: String,
    pub parents: Vec<String>,
}
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Filter {
    pub branch: String,
    pub author: String,
    pub since: String,
    pub file: Option<String>,
    pub lines: Option<(usize, usize)>,
    pub limit: usize,
}
pub fn log(root: &Path, f: &Filter) -> Result<Vec<Commit>> {
    let mut args = vec![
        "log",
        "--no-patch",
        "--topo-order",
        "--date=format-local:%-d/%-m/%y, %-I:%M %p",
        "--format=%H%x00%P%x00%D%x00%an%x00%ad%x00%s%x00%b%x00",
    ];
    let limit = format!("-{}", f.limit.max(500));
    args.push(&limit);
    let user = format!("--author={}", f.author);
    let since = format!("--since={}", f.since);
    if !f.author.is_empty() {
        args.push(&user)
    }
    if !f.since.is_empty() {
        args.push(&since)
    }
    let lines;
    if let (Some(path), Some((a, b))) = (&f.file, f.lines) {
        lines = format!("{a},{b}:{path}");
        args.extend(["-L", &lines]);
    } else if f.branch.is_empty() && f.file.is_none() {
        args.push("--all");
    }
    if !f.branch.is_empty() {
        ensure!(!f.branch.starts_with('-'));
        args.push(&f.branch)
    }
    args.push("--");
    if let Some(path) = &f.file
        && f.lines.is_none()
    {
        args.push(path)
    }
    let raw = git(root, &args)?;
    Ok(raw
        .split('\0')
        .collect::<Vec<_>>()
        .as_chunks::<7>()
        .0
        .iter()
        .map(|p| Commit {
            hash: p[0].trim().into(),
            parents: p[1].split_whitespace().map(String::from).collect(),
            refs: p[2].replace("HEAD -> ", ""),
            author: p[3].into(),
            date: p[4].into(),
            subject: p[5].into(),
            body: p[6].trim().into(),
        })
        .collect())
}
pub fn files(root: &Path, hash: &str) -> Result<Vec<Change>> {
    let raw = git(
        root,
        &[
            "diff-tree",
            "--relative",
            "--root",
            "--first-parent",
            "-m",
            "--no-renames",
            "--name-status",
            "--no-commit-id",
            "-r",
            "-z",
            hash,
            "--",
            ".",
        ],
    )?;
    Ok(raw
        .split_terminator('\0')
        .collect::<Vec<_>>()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|a| Change {
            code: a[0].into(),
            path: a[1].into(),
        })
        .collect())
}
pub fn working_files(root: &Path, base: &str) -> Result<Vec<String>> {
    ensure!(!base.starts_with('-'));
    Ok(git(
        root,
        &[
            "diff",
            "--relative",
            "--name-only",
            "--no-renames",
            "-z",
            base,
            "--",
            ".",
        ],
    )?
    .split_terminator('\0')
    .map(str::to_owned)
    .collect())
}

pub fn blame(root: &Path, path: &str, (a, b): (usize, usize)) -> Result<String> {
    git(
        root,
        &[
            "blame",
            "--date=short",
            "-L",
            &format!("{a},{b}"),
            "--",
            path,
        ],
    )
}
