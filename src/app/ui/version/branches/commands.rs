use super::*;
pub(super) fn run(op: Op) -> A {
    A::Git(match op {
        Op::Switch(..) | Op::CreateFrom(..) | Op::Rename(..) | Op::Track(_) => {
            GitAction::Execute(op)
        }
        _ => GitAction::Run(op),
    })
}
pub(super) fn prompt(p: Prompt) -> A {
    A::Pick(Picker::BranchPrompt(p))
}
fn log(branch: String) -> A {
    A::Git(GitAction::Filter(git::Filter {
        branch,
        ..Default::default()
    }))
}
pub(super) fn actions(repo: &git::Repo, b: &str) -> Vec<Entry> {
    let current = &repo.branch;
    let active = b == current;
    let local = repo.locals.iter().any(|r| r == b);
    let tracks = repo.upstreams.contains_key(b);
    let item = Entry::action;
    let mut list = Vec::new();
    if !active {
        list.push(item("Checkout".into(), "branch", run(repo.checkout(b))));
    }
    list.push(item(
        format!("New Branch from {b}…"),
        "plus",
        prompt(Prompt::Create(b.into())),
    ));
    if local && !active {
        if !current.is_empty() {
            list.push(item(
                format!("Checkout and Rebase onto {current}"),
                "arrow-up",
                run(Op::SwitchRebase(b.into(), current.clone())),
            ));
        }
        if tracks {
            list.push(item(
                "Checkout and Update".into(),
                "arrow-down",
                run(Op::SwitchUpdate(b.into())),
            ));
        }
    }
    if !active {
        list.push(
            item(
                format!(
                    "Compare with {}",
                    if current.is_empty() { "HEAD" } else { current }
                ),
                "history",
                log(format!("HEAD...{b}")),
            )
            .separated(),
        );
    }
    list.push(item(
        "Show Diff with Working Tree".into(),
        "split",
        A::Pick(Picker::WorkingFiles(b.into())),
    ));
    list.push(item("Show in Git Log".into(), "branch", log(b.into())));
    if !active {
        list.push(
            item(
                format!("Rebase Current onto {b}"),
                "arrow-up",
                run(Op::Rebase(b.into())),
            )
            .separated(),
        );
        list.push(item(
            format!("Merge {b} into Current"),
            "arrow-down",
            run(Op::Merge(b.into())),
        ));
    }
    list.push(
        item(
            "New Worktree…".into(),
            "folder",
            prompt(Prompt::Worktree(b.into())),
        )
        .separated(),
    );
    if active {
        list.push(item("Update Project…".into(), "arrow-down", run(Op::Pull)));
        list.push(item("Push…".into(), "arrow-up", run(Op::Push)));
    } else if tracks {
        list.push(item(
            "Push…".into(),
            "arrow-up",
            run(Op::PushBranch(b.into())),
        ));
    }
    list.push(
        item(
            "Copy Name".into(),
            "copy",
            A::Git(GitAction::Copy(b.into())),
        )
        .separated(),
    );
    if local {
        list.push(item(
            "Rename…".into(),
            "compose",
            prompt(Prompt::Rename(b.into())),
        ));
        if !active {
            list.push(item("Delete…".into(), "delete", run(Op::Delete(b.into()))));
        }
    }
    list
}
