use super::git;
use anyhow::{Result, ensure};
use std::{fs, path::Path};

#[derive(Clone, Default, PartialEq)]
pub struct Rollback {
    pub path: String,
    head: String,
    index: String,
    local: Option<(u32, String)>,
}

fn read(path: &Path) -> Result<Option<(u32, String)>> {
    use std::os::unix::fs::PermissionsExt;
    let meta = match path.symlink_metadata() {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let text = if meta.is_symlink() {
        path.read_link()?
            .into_os_string()
            .into_string()
            .map_err(|_| anyhow::anyhow!("Invalid link target"))?
    } else {
        ensure!(meta.is_file(), "Expected an ordinary file");
        crate::project::read(path)?
    };
    Ok(Some((meta.permissions().mode(), text)))
}

impl Rollback {
    pub(super) fn capture(root: &Path, path: &str) -> Result<Self> {
        Ok(Self {
            path: path.into(),
            head: git(root, &["rev-parse", "--verify", "HEAD"])
                .unwrap_or_default()
                .trim()
                .into(),
            index: git(root, &["ls-files", "--stage", "-z", "--", path])?,
            local: read(&root.join(path))?,
        })
    }

    pub(super) fn before(&self) -> &str {
        &self.head
    }
    pub(super) fn after(&self) -> &str {
        self.local.as_ref().map_or("", |(_, s)| s)
    }

    pub fn verify(&self, root: &Path) -> Result<()> {
        ensure!(
            Self::capture(root, &self.path)? == *self,
            "{} changed. Refresh and review.",
            self.path
        );
        Ok(())
    }
    pub(super) fn run(&self, root: &Path) -> Result<String> {
        let path = &self.path;
        ensure!(
            !self.head.is_empty()
                && git(
                    root,
                    &["cat-file", "-t", &format!("{}:./{path}", self.head)]
                )?
                .trim()
                    == "blob",
            "Select a tracked file"
        );
        let dir = git(root, &["rev-parse", "--absolute-git-dir"])?;
        let backup = tempfile::Builder::new()
            .prefix("relay-rollback-")
            .tempdir_in(dir.trim_end_matches('\n'))?;
        fs::write(backup.path().join("index-entry"), &self.index)?;
        ensure!(
            Self::capture(root, path)? == *self,
            "{path} changed. Refresh and review before rollback."
        );
        // Move the original out of the way, then let checkout-index refuse any
        // new file written concurrently. Keep the original even on Git failure.
        let saved = backup.path().join("original");
        if self.local.is_some() {
            fs::rename(root.join(path), &saved)?;
        }
        let location = backup.keep();
        let recovery = format!("Rollback backup: {}", location.display());
        let restore = || -> Result<()> {
            ensure!(
                read(&saved)? == self.local,
                "{path} changed during rollback"
            );
            git(
                root,
                &[
                    "restore",
                    &format!("--source={}", self.head),
                    "--staged",
                    "--",
                    path,
                ],
            )?;
            git(root, &["checkout-index", "--", path])?;
            Ok(())
        };
        if let Err(error) = restore() {
            if self.local.is_some() {
                // Relink only if nobody recreated the path in the meantime.
                let _ = fs::hard_link(&saved, root.join(path));
            }
            anyhow::bail!("{error}. {recovery}");
        }
        Ok(recovery)
    }
}
