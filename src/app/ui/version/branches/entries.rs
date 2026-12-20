use super::commands::{prompt, run};
use super::*;
pub(super) fn entries(repo: &git::Repo, folded: &HashSet<String>, q: &str) -> Vec<Entry> {
    let mut rows = vec![
        Entry::quick("Update", "arrow-down", run(Op::Pull)),
        Entry::quick("Push", "arrow-up", run(Op::Push)),
        Entry::quick("Fetch", "refresh", A::Git(GitAction::Execute(Op::Fetch))),
        Entry::action("New Branch…".into(), "plus", A::Pick(Picker::NewBranch)).separated(),
        Entry::action(
            "New Worktree…".into(),
            "folder",
            prompt(Prompt::Worktree("HEAD".into())),
        ),
    ];
    rows.retain(|e| utils::fuzzy(&e.label, q).is_some());
    for (group, refs) in [
        ("Recent", &repo.recent),
        ("Local", &repo.locals),
        ("Remote", &repo.remotes),
        ("Tags", &repo.tags),
    ] {
        if refs.is_empty() || (group == "Recent" && !q.is_empty()) {
            continue;
        }
        let mut refs: Vec<_> = refs
            .iter()
            .filter(|r| utils::fuzzy(r, q).is_some())
            .collect();
        if refs.is_empty() {
            continue;
        }
        if group == "Local" {
            // Lift the whole namespace containing HEAD, preserving its tree.
            let prefix = repo.branch.split('/').next();
            refs.sort_by_key(|r| r.split('/').next() != prefix);
        }
        if q.is_empty() {
            rows.push(Entry::group(group, group.into(), 0));
            if folded.contains(group) {
                continue;
            }
        }
        // Keep namespace folders separate for local, remote and tag refs.
        let mut seen = HashSet::new();
        'refs: for b in refs {
            let mut level = 1;
            let mut label = b.as_str();
            if q.is_empty() && group != "Recent" {
                let mut key = group.to_string();
                while let Some((folder, rest)) = label.split_once('/') {
                    key.push('/');
                    key.push_str(folder);
                    if seen.insert(key.clone()) {
                        rows.push(Entry::group(folder, key.clone(), level));
                    }
                    if folded.contains(&key) {
                        continue 'refs;
                    }
                    level += 1;
                    label = rest;
                }
            }
            rows.push(Entry {
                label: label.into(),
                icon: if b == &repo.branch || group == "Tags" {
                    "tag"
                } else {
                    "branch"
                },
                kind: Kind::Ref(b.clone()),
                level: level.min(6),
                line: false,
                detail: repo.upstreams.get(b).cloned().unwrap_or_default(),
            });
        }
    }
    for e in [
        Entry::action("Stash Changes…".into(), "inbox", run(Op::Stash)).separated(),
        Entry::action("Apply Latest Stash…".into(), "arrow-up", run(Op::Apply)),
    ] {
        if utils::fuzzy(&e.label, q).is_some() {
            rows.push(e)
        }
    }
    rows
}
