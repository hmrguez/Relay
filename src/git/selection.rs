use super::{git, git_with_index, status};
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, fs, os::unix::fs::MetadataExt, path::Path};

#[derive(Clone, Debug, PartialEq)]
pub struct Stamp(Option<FileIdentity>);
#[derive(Clone, Debug, PartialEq)]
struct FileIdentity {
    device: u64,
    inode: u64,
    changed: (i64, i64),
    mode: u32,
    bytes: u64,
}
impl Stamp {
    pub fn read(path: &Path) -> Result<Self> {
        match path.symlink_metadata() {
            Ok(m) => {
                ensure!(
                    m.is_file() || m.is_symlink(),
                    "Select ordinary files or links"
                );
                Ok(Self(Some(FileIdentity {
                    device: m.dev(),
                    inode: m.ino(),
                    changed: (m.ctime(), m.ctime_nsec()),
                    mode: m.mode(),
                    bytes: m.len(),
                })))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self(None)),
            Err(e) => Err(e.into()),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Selected {
    pub path: String,
    stamp: Stamp,
    digest: [u8; 32],
}
impl Selected {
    pub fn read(root: &Path, path: String, stamp: Stamp) -> Result<Self> {
        let file = root.join(&path);
        let mut hash = Sha256::new();
        if stamp.0.is_some() {
            if file.is_symlink() {
                hash.update(file.read_link()?.as_os_str().as_encoded_bytes());
            } else {
                std::io::copy(&mut fs::File::open(&file)?, &mut hash)?;
            }
        }
        let selected = Self {
            path,
            stamp,
            digest: hash.finalize().into(),
        };
        selected.check(root)?;
        Ok(selected)
    }
    fn check(&self, root: &Path) -> Result<()> {
        ensure!(
            Stamp::read(&root.join(&self.path))? == self.stamp,
            "{} changed. Review it and select it again.",
            self.path
        );
        Ok(())
    }
}

pub(super) fn commit(root: &Path, files: &[Selected], msg: &str, amend: bool) -> Result<String> {
    ensure!(!files.is_empty() || amend, "Select files to commit");
    ensure!(!msg.trim().is_empty(), "Enter a commit message");
    if files.is_empty() {
        return git(root, &["commit", "--only", "--amend", "-m", msg]);
    }
    let git_dir = git(root, &["rev-parse", "--absolute-git-dir"])?;
    let dir = Path::new(git_dir.trim_end_matches('\n'));
    ensure!(
        !["MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD"]
            .iter()
            .any(|name| dir.join(name).exists()),
        "Finish the Git operation before committing selected files."
    );
    let repo = status(root)?;
    let changes = repo
        .changes
        .iter()
        .map(|c| (c.path.as_str(), c.code.as_str()))
        .collect::<HashMap<_, _>>();
    let mut paths = Vec::new();
    for file in files {
        let path = file.path.as_str();
        let code = *changes
            .get(path)
            .context("The file changed on disk. Refresh and review.")?;
        ensure!(
            code == "??" || code.contains(' '),
            "{path} has staged and unstaged changes. Resolve the index first."
        );
        file.check(root)?;
        paths.push(path);
    }

    // Isolate the checked paths from unrelated staging. Once verified, commit
    // this index directly so Git never re-reads later worktree edits.
    let index = tempfile::tempdir()?;
    let file = index.path().join("index");
    let private = |args: &[&str]| git_with_index(root, args, Some(&file));
    let head = git(root, &["rev-parse", "--verify", "HEAD"]).ok();
    if let Some(h) = &head {
        private(&["read-tree", h.trim()])?;
    } else {
        private(&["read-tree", "--empty"])?;
    }
    let with_paths = |args: &[&str]| git(root, &[args, paths.as_slice()].concat());
    let staged = || with_paths(&["ls-files", "--stage", "-z", "--"]);
    let original = staged()?;
    let mut add = vec!["add", "-A", "--"];
    add.extend(paths.iter().copied());
    private(&add)?;
    for item in files {
        let now = Selected::read(root, item.path.clone(), item.stamp.clone())?;
        ensure!(
            now == *item,
            "{} changed. Review it and select it again.",
            item.path
        );
    }
    ensure!(
        staged()? == original && git(root, &["rev-parse", "--verify", "HEAD"]).ok() == head,
        "Git state changed. Refresh and review."
    );
    let mut args = vec!["commit", "-m", msg];
    if amend {
        args.push("--amend")
    }
    let mut output = private(&args)?;
    // Never reset new staging made by a hook or another Git client.
    if staged().as_ref().ok() != Some(&original) {
        output.push_str("\nCommitted locally. Index changed during commit. Check staged changes.");
    } else if let Err(e) = with_paths(&["reset", "-q", "HEAD", "--"]) {
        output.push_str(&format!("\nCommitted locally. Could not update index: {e}"));
    }
    Ok(output)
}
