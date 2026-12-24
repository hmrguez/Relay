use super::git;
use anyhow::{Result, ensure};
use std::path::Path;
pub enum Outcome {
    Complete(String),
    PushFailed {
        commit: String,
        error: anyhow::Error,
        retry: Option<PushTarget>,
    },
}

#[derive(Clone, PartialEq)]
pub struct PushTarget {
    branch: String,
    head: String,
}

impl PushTarget {
    fn current(root: &Path) -> Result<Self> {
        let head = git(root, &["rev-parse", "--verify", "HEAD"])?;
        let branch = git(root, &["symbolic-ref", "--short", "HEAD"])?;
        Ok(Self {
            branch: branch.trim().into(),
            head: head.trim().into(),
        })
    }
}

#[derive(Clone, PartialEq)]
pub enum Operation {
    Commit {
        paths: Vec<super::Selected>,
        msg: String,
        amend: bool,
        push: bool,
    },
    Switch(String, bool),
    CreateFrom(String, String),
    Rename(String, String),
    Delete(String),
    Worktree(String, String),
    Rebase(String),
    SwitchRebase(String, String),
    SwitchUpdate(String),
    PushBranch(String),
    Track(String),
    Detach(String),
    Merge(String),
    CherryPick(String),
    Revert(String),
    Stash,
    Apply,
    Fetch,
    Pull,
    Push,
    RetryPush(PushTarget),
    Restore(std::sync::Arc<super::rollback::Rollback>),
    Stage(String),
    Unstage(String),
}
impl Operation {
    pub fn label(&self) -> String {
        match self {
            Self::Commit {
                paths, amend, push, ..
            } => format!(
                "{} {} files{}",
                if *amend { "Amend with" } else { "Commit" },
                paths.len(),
                if *push { " and push" } else { "" }
            ),
            Self::CreateFrom(base, name) => format!("Create and switch to {name} from {base}"),
            Self::Rename(old, new) => format!("Rename {old} to {new}"),
            Self::Delete(b) => format!("Delete merged local branch {b}"),
            Self::Worktree(b, path) => format!("Create a detached worktree from {b} at {path}"),
            Self::Rebase(b) => format!("Rebase the current branch onto {b}"),
            Self::SwitchRebase(b, base) => format!("Switch to {b} and rebase onto {base}"),
            Self::SwitchUpdate(b) => format!("Switch to {b} and pull fast-forward only"),
            Self::PushBranch(b) => format!("Push {b} to its configured upstream"),
            Self::Track(b) => format!("Track remote branch {b}"),
            Self::Detach(b) => format!("Checkout {b} in detached HEAD mode"),
            Self::Merge(b) => format!("Merge {b} into current branch"),
            Self::CherryPick(h) => format!("Cherry-pick {h}"),
            Self::Revert(h) => format!("Create a commit reverting {h}"),
            Self::Stash => "Stash tracked changes".into(),
            Self::Apply => "Apply latest stash".into(),
            Self::Switch(b, new) => format!(
                "{} {b}",
                if *new {
                    "Create and switch to"
                } else {
                    "Checkout"
                }
            ),
            Self::Restore(p) => format!("Discard all staged and unstaged changes to {}", p.path),
            Self::Stage(p) => format!("Add {p}"),
            Self::Unstage(p) => format!("Unstage {p}"),
            Self::Fetch => "Fetch".into(),
            Self::Pull => "Pull (fast-forward only)".into(),
            Self::RetryPush(target) => {
                format!("Retry push of {} at {:.8}", target.branch, target.head)
            }
            Self::Push => "Push current branch to upstream".into(),
        }
    }
}
pub fn run(root: &Path, op: &Operation) -> Result<Outcome> {
    use Operation::*;
    let output = match op {
        Switch(b, new) => {
            git(root, &["check-ref-format", "--branch", b])?;
            if *new {
                git(root, &["switch", "-c", b])
            } else {
                git(root, &["switch", "--", b])
            }
        }
        CreateFrom(base, name) => {
            git(root, &["check-ref-format", "--branch", name])?;
            git(root, &["switch", "-c", name, "--", base])
        }
        Rename(old, new) => {
            git(root, &["check-ref-format", "--branch", new])?;
            git(root, &["branch", "-m", "--", old, new])
        }
        Delete(b) => git(root, &["branch", "-d", "--", b]),
        Worktree(b, path) => {
            ensure!(
                Path::new(path).is_absolute(),
                "Enter an absolute worktree path"
            );
            git(root, &["worktree", "add", "--detach", "--", path, b])
        }
        Rebase(b) => git(root, &["rebase", "--", b]),
        SwitchRebase(b, base) => {
            run(root, &Switch(b.clone(), false))?;
            return run(root, &Rebase(base.clone()));
        }
        SwitchUpdate(b) => {
            run(root, &Switch(b.clone(), false))?;
            return run(root, &Pull);
        }
        PushBranch(b) => {
            let remote = git(root, &["config", "--get", &format!("branch.{b}.remote")])?;
            let dest = git(root, &["config", "--get", &format!("branch.{b}.merge")])?;
            ensure!(dest.trim().starts_with("refs/heads/"), "No upstream branch");
            git(
                root,
                &[
                    "push",
                    "--",
                    remote.trim(),
                    &format!("refs/heads/{b}:{}", dest.trim()),
                ],
            )
        }
        Track(b) => git(root, &["switch", "--track", "--", b]),
        Detach(b) => git(root, &["switch", "--detach", "--", b]),
        Merge(b) => git(root, &["merge", "--no-edit", "--", b]),
        CherryPick(h) => git(root, &["cherry-pick", h]),
        Revert(h) => git(root, &["revert", "--no-edit", h]),
        Stash => git(root, &["stash", "push", "--", "."]),
        Apply => git(root, &["stash", "apply"]),
        Fetch => git(root, &["fetch"]),
        Pull => git(root, &["pull", "--ff-only"]),
        RetryPush(target) => {
            ensure!(
                PushTarget::current(root)? == *target,
                "Branch or commit changed. Review the current branch before pushing."
            );
            git(root, &["push"])
        }
        Push => git(root, &["push"]),
        Stage(p) => git(root, &["add", "--", p]),
        Unstage(p) => git(root, &["restore", "--staged", "--", p]),
        Restore(p) => p.run(root),
        Commit {
            paths,
            msg,
            amend,
            push,
        } => {
            let mut text = super::selection::commit(root, paths, msg, *amend)?;
            if *push {
                // A failed push must never make an already successful commit look retryable.
                let retry = PushTarget::current(root).ok();
                match git(root, &["push"]) {
                    Ok(s) => text.push_str(&s),
                    Err(error) => {
                        return Ok(Outcome::PushFailed {
                            commit: text,
                            error,
                            retry,
                        });
                    }
                }
            }
            Ok(text)
        }
    }?;
    Ok(Outcome::Complete(output))
}
