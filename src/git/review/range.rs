use super::super::Revision;
use super::*;

#[derive(Clone, PartialEq)]
pub enum Range {
    Commit(String),
    Working(String),
}

fn resolve(root: &Path, name: &str) -> Result<String> {
    Ok(git(
        root,
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{name}^{{commit}}"),
        ],
    )?
    .trim()
    .to_owned())
}
fn files(root: &Path, base: &str, head: Option<&str>) -> Result<Vec<Change>> {
    let mut args = vec![
        "diff",
        "--relative",
        "--name-status",
        "--no-renames",
        "-z",
        base,
    ];
    args.extend(head);
    args.extend(["--", "."]);
    let raw = git(root, &args)?;
    let fields = raw.split_terminator('\0').collect::<Vec<_>>();
    ensure!(fields.len() % 2 == 0, "Invalid comparison manifest");
    Ok(fields
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| Change {
            code: p[0].into(),
            path: p[1].into(),
        })
        .collect())
}
impl Range {
    pub fn stamp(&self, root: &Path) -> Result<Stamp> {
        let Self::Working(name) = self else {
            anyhow::bail!("Immutable comparison")
        };
        let base = resolve(root, name)?;
        let mut stamp = Stamp::read(root, &files(root, &base, None)?);
        stamp.base = Some(base);
        Ok(stamp)
    }
}
impl Job {
    pub fn range(
        &self,
        root: &Path,
        range: &Range,
        rules: Rules,
        mut budget: Budget,
    ) -> Result<(Snapshot, Revision)> {
        let (base, head, changes, pinned) = match range {
            Range::Commit(name) => {
                let head = resolve(root, name)?;
                let parent = git(root, &["log", "-1", "--format=%P", &head])?
                    .split_whitespace()
                    .next()
                    .map(str::to_owned);
                let changes = if let Some(parent) = &parent {
                    files(root, parent, Some(&head))?
                } else {
                    super::super::files(root, &head)?
                };
                (parent, Some(head.clone()), changes, Revision::Commit(head))
            }
            Range::Working(name) => {
                let base = resolve(root, name)?;
                let changes = files(root, &base, None)?;
                (Some(base.clone()), None, changes, Revision::Against(base))
            }
        };
        let local = head.is_none().then(|| {
            let mut s = Stamp::read(root, &changes);
            s.base = base.clone();
            s
        });
        let mut batch = Batch::new(root)?;
        let mut captured = Vec::new();
        for change in &changes {
            ensure!(!self.cancelled.load(Relaxed), "Cancelled");
            let path = &change.path;
            let source = budget.take(|| {
                ensure!(
                    matches!(change.code.as_str(), "A" | "D" | "M"),
                    "Unmerged or unsupported file state"
                );
                let old = if change.code == "A" {
                    Arc::from("")
                } else {
                    let base = base
                        .as_ref()
                        .ok_or_else(|| anyhow::anyhow!("Missing parent"))?;
                    batch.read(&format!("{base}:./{path}"))?
                };
                let new = if change.code == "D" {
                    Arc::from("")
                } else if let Some(head) = &head {
                    batch.read(&format!("{head}:./{path}"))?
                } else {
                    disk(root, path)?
                };
                Ok((old, new))
            });
            captured.push(File {
                path: path.clone(),
                previous: None,
                status: change.code.clone(),
                source: source.map_err(|e| e.to_string()),
            });
            self.done.fetch_add(1, Relaxed);
        }
        let mut cfg = Configs::default();
        if rules.syntax && rules.links {
            for path in configs(&changes).into_iter().take(128) {
                ensure!(!self.cancelled.load(Relaxed), "Cancelled");
                for (side, rev) in [&base, &head].into_iter().enumerate() {
                    let result = if let Some(rev) = rev {
                        batch.read(&format!("{rev}:./{path}"))
                    } else if side == 1 {
                        disk(root, &path)
                    } else {
                        continue;
                    };
                    if let Ok(text) = result
                        && text.len() <= 128_000
                    {
                        cfg[side].insert(path.clone(), text);
                    }
                }
            }
        }
        let outline = Outline::build(captured, cfg, rules, &self.cancelled)?;
        if let Some(stamp) = &local {
            ensure!(
                &range.stamp(root)? == stamp,
                "Comparison changed during analysis · refresh to retry"
            );
        }
        Ok((Snapshot { outline, local }, pinned))
    }
}
