use super::{Operation, git};
use anyhow::{Context, Result};
use std::path::Path;
#[derive(Clone, Debug)]
pub struct Change {
    pub path: String,
    pub code: String,
}
#[derive(Default)]
pub struct Repo {
    pub changes: Vec<Change>,
    pub locals: Vec<String>,
    pub recent: Vec<String>,
    pub upstreams: std::collections::HashMap<String, String>,
    pub remotes: Vec<String>,
    pub tags: Vec<String>,
    pub branches: Vec<String>,
    pub branch: String,
    pub last: String,
}
impl Repo {
    pub fn checkout(&self, branch: &str) -> Operation {
        if self.remotes.iter().any(|b| b == branch) {
            Operation::Track(branch.into())
        } else if self.tags.iter().any(|b| b == branch) {
            Operation::Detach(branch.into())
        } else {
            Operation::Switch(branch.into(), false)
        }
    }
}
pub fn current_branch(root: &Path) -> String {
    match git(root, &["branch", "--show-current"]) {
        Ok(b) if b.trim().is_empty() => git(root, &["rev-parse", "--short", "HEAD"])
            .unwrap_or_default()
            .trim()
            .into(),
        Ok(b) => b.trim().into(),
        Err(_) => String::new(),
    }
}
pub fn status(root: &Path) -> Result<Repo> {
    let raw = git(
        root,
        &[
            "-c",
            "status.relativePaths=true",
            "status",
            "--porcelain=v1",
            "-z",
            "-uall",
            "--no-renames",
            "--",
            ".",
        ],
    )?;
    // Porcelain v1 is always relative to the repository root.
    let prefix = git(root, &["rev-parse", "--show-prefix"])?;
    let prefix = prefix.strip_suffix('\n').unwrap_or(&prefix);
    let mut changes = vec![];
    for item in raw.split_terminator('\0') {
        let path = item[3..]
            .strip_prefix(prefix)
            .context("Outside project")?
            .to_owned();
        changes.push(Change {
            code: item[..2].to_owned(),
            path,
        });
    }
    let refs = |kind: &str| -> Result<Vec<String>> {
        Ok(
            git(root, &["for-each-ref", "--format=%(refname:short)", kind])?
                .lines()
                .map(String::from)
                .collect(),
        )
    };
    let locals = refs("refs/heads")?;
    let upstreams = git(
        root,
        &[
            "for-each-ref",
            "--format=%(refname:short)%09%(upstream:short)",
            "refs/heads",
        ],
    )?
    .lines()
    .filter_map(|s| s.split_once('\t'))
    .filter(|(_, r)| !r.is_empty())
    .map(|(b, r)| (b.to_owned(), r.to_owned()))
    .collect();
    let mut recent = Vec::new();
    for line in git(root, &["reflog", "-60", "--format=%gs", "HEAD"])
        .unwrap_or_default()
        .lines()
    {
        if let Some((from, to)) = line
            .strip_prefix("checkout: moving from ")
            .and_then(|s| s.split_once(" to "))
        {
            for b in [to, from] {
                if recent.len() < 5
                    && locals.iter().any(|l| l == b)
                    && !recent.iter().any(|l| l == b)
                {
                    recent.push(b.to_owned());
                }
            }
        }
    }
    let mut remotes = refs("refs/remotes")?;
    remotes.retain(|r| !r.ends_with("/HEAD"));
    let tags = refs("refs/tags")?;
    let branches = locals
        .iter()
        .chain(&remotes)
        .chain(&tags)
        .cloned()
        .collect();
    Ok(Repo {
        changes,
        recent,
        upstreams,
        locals,
        remotes,
        tags,
        branch: current_branch(root),
        branches,
        last: git(root, &["log", "-1", "--format=%B"])
            .unwrap_or_default()
            .trim_end()
            .to_owned(),
    })
}
