mod diff;
mod history;
mod operation;
pub mod pulls;
pub mod review;
mod rollback;
mod selection;
pub use selection::{Selected, Stamp};
mod status;
#[cfg(test)]
mod tests;

pub use diff::{Diff, Revision, diff, render};
pub use history::{Commit, Filter, blame, files, log, working_files};
pub use operation::{Operation, Outcome, PushTarget, run};
pub use status::{Change, Repo, current_branch, status};

use anyhow::{Context, Result, bail};
use std::{
    path::Path,
    process::{Command, Stdio},
};

fn git(root: &Path, args: &[&str]) -> Result<String> {
    git_with_index(root, args, None)
}
fn git_with_index(root: &Path, args: &[&str], index: Option<&Path>) -> Result<String> {
    let mut command = Command::new("git");
    if let Some(index) = index {
        command.env("GIT_INDEX_FILE", index);
    }
    let out = command
        .current_dir(root)
        .env("GIT_TERMINAL_PROMPT", "0")
        .args([
            "--no-pager",
            "--literal-pathspecs",
            "--no-optional-locks",
            "-c",
            "color.ui=false",
        ])
        .args(args)
        .stdin(Stdio::null())
        .output()
        .context("Start Git")?;
    if !out.status.success() {
        bail!("{}", String::from_utf8_lossy(&out.stderr).trim())
    }
    let mut text = String::from_utf8(out.stdout).context("Not a UTF-8 text file")?;
    if matches!(args[0], "push" | "pull" | "fetch" | "switch" | "commit") {
        text.push_str(&String::from_utf8_lossy(&out.stderr))
    }
    Ok(text)
}
