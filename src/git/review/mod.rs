use super::{Change, git};
use crate::review::{Comparison, Configs, File, Outline, Rules};
use anyhow::{Result, ensure};
use std::{
    collections::BTreeSet,
    fs,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
    },
    time::SystemTime,
};
mod batch;
use batch::Batch;

#[derive(Default)]
pub struct Job {
    pub cancelled: AtomicBool,
    pub done: AtomicUsize,
}
pub struct Snapshot {
    pub outline: Outline,
    pub local: Option<Stamp>,
}
type FileStamp = (String, String, Option<(SystemTime, u64, bool)>);
#[derive(PartialEq, Eq)]
pub struct Stamp {
    base: Option<String>,
    files: Vec<FileStamp>,
}
fn configs(changes: &[Change]) -> BTreeSet<String> {
    changes
        .iter()
        .filter(|c| c.path.ends_with(".ts") || c.path.ends_with(".tsx"))
        .flat_map(|c| Path::new(&c.path).ancestors().skip(1))
        .flat_map(|p| {
            ["tsconfig.json", "package.json"].map(|f| p.join(f).to_string_lossy().into_owned())
        })
        .take(4000)
        .collect()
}
impl Stamp {
    pub fn read(root: &Path, changes: &[Change]) -> Self {
        let base = git(root, &["rev-parse", "--verify", "HEAD"])
            .ok()
            .map(|s| s.trim().into());
        let files = changes
            .iter()
            .cloned()
            .chain(configs(changes).into_iter().map(|path| Change {
                path,
                code: String::new(),
            }))
            .map(|c| {
                let info = fs::symlink_metadata(root.join(&c.path))
                    .ok()
                    .and_then(|m| Some((m.modified().ok()?, m.len(), m.is_symlink())));
                (c.path, c.code, info)
            })
            .collect();
        Self { base, files }
    }
}
fn disk(root: &Path, path: &str) -> Result<Arc<str>> {
    let file = root.join(path);
    let meta = file.symlink_metadata()?;
    ensure!(meta.is_file(), "Symlink or non-regular file");
    ensure!(
        file.canonicalize()?.starts_with(root.canonicalize()?),
        "Outside project"
    );
    Ok(crate::project::read(&file)?.into())
}

pub struct Budget {
    pub bytes: usize,
    pub files: usize,
}
impl Budget {
    pub fn take(
        &mut self,
        read: impl FnOnce() -> Result<(Arc<str>, Arc<str>)>,
    ) -> Result<Arc<Comparison>> {
        ensure!(
            self.files > 0 && self.bytes > 0,
            "Analysis limit reached · open in Files"
        );
        self.files -= 1;
        let (a, b) = read()?;
        let size = a.len() + b.len();
        ensure!(size <= self.bytes, "Source budget exceeded · open in Files");
        ensure!(
            a.lines().count() + b.lines().count() <= 200_000,
            "Line limit reached · open in Files"
        );
        self.bytes -= size;
        Ok(Arc::new(Comparison::new(a, b)?))
    }
}
impl Job {
    pub fn local(&self, root: &Path, rules: Rules, mut budget: Budget) -> Result<Snapshot> {
        let changes = super::status(root)?.changes;
        let stamp = Stamp::read(root, &changes);
        let mut batch = Batch::new(root)?;
        let mut files = Vec::new();
        for change in &changes {
            ensure!(!self.cancelled.load(Relaxed), "Cancelled");
            let path = &change.path;
            let source = budget.take(|| {
                let code = change.code.as_str();
                ensure!(
                    !matches!(code, "UU" | "AA" | "DD" | "AU" | "UA" | "UD" | "DU"),
                    "Unmerged change"
                );
                ensure!(!code.contains('T'), "File type changed");
                let old = if code == "??" || code.starts_with('A') || code == " A" {
                    Arc::from("")
                } else {
                    let base = stamp
                        .base
                        .as_deref()
                        .ok_or_else(|| anyhow::anyhow!("Missing HEAD"))?;
                    batch.read(&format!("{base}:./{path}"))?
                };
                let after = if code.ends_with('D')
                    || (code.starts_with('D') && !root.join(path).try_exists()?)
                {
                    Arc::from("")
                } else {
                    disk(root, path)?
                };
                Ok((old, after))
            });
            files.push(File {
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
                if let Some(base) = &stamp.base
                    && let Ok(text) = batch.read(&format!("{base}:./{path}"))
                    && text.len() <= 128_000
                {
                    cfg[0].insert(path.clone(), text);
                }
                if let Ok(text) = disk(root, &path)
                    && text.len() <= 128_000
                {
                    cfg[1].insert(path, text);
                }
            }
        }
        ensure!(!self.cancelled.load(Relaxed), "Cancelled");
        let outline = Outline::build(files, cfg, rules, &self.cancelled)?;
        ensure!(
            Stamp::read(root, &super::status(root)?.changes) == stamp,
            "Changes during analysis · refresh to retry"
        );
        Ok(Snapshot {
            outline,
            local: Some(stamp),
        })
    }
}
mod pull;
#[cfg(test)]
mod tests;
pub use pull::Entry;
mod range;
pub use range::Range;
