use super::commands::{prompt, run};
use super::*;

pub(super) fn entries(repo: &git::Repo, folded: &HashSet<String>, q: &str) -> Vec<Entry> {
    let mut rows = if q.is_empty() {
        Vec::new()
    } else {
        search(repo, q)
    };
    for e in [
        Entry::quick("Update", "pull", run(Op::Pull)),
        Entry::quick("Push", "push", run(Op::Push)),
        Entry::quick("Fetch", "fetch", A::Git(GitAction::Execute(Op::Fetch))),
        Entry::action(
            "New Branch…".into(),
            "new-branch",
            A::Pick(Picker::NewBranch),
        ),
        Entry::action(
            "New Worktree…".into(),
            "worktree",
            prompt(Prompt::Worktree("HEAD".into())),
        ),
    ] {
        if q.is_empty() || utils::fuzzy(&e.label, q).is_some() {
            rows.push(e);
        }
    }
    if q.is_empty() {
        append_tree(&mut rows, repo, folded);
    }
    for e in [
        Entry::action("Stash Changes…".into(), "stash", run(Op::Stash)),
        Entry::action("Apply Latest Stash…".into(), "unstash", run(Op::Apply)),
    ] {
        if q.is_empty() || utils::fuzzy(&e.label, q).is_some() {
            rows.push(e)
        }
    }
    rows
}

fn match_rank(label: &str, q: &str) -> Option<u8> {
    let name = label.to_lowercase();
    if name == q {
        Some(0)
    } else if name.starts_with(q) {
        Some(1)
    } else if name.split('/').any(|part| part.starts_with(q)) {
        Some(2)
    } else if name.contains(q) {
        Some(3)
    } else {
        let mut chars = name.chars();
        q.chars().all(|c| chars.any(|ch| ch == c)).then_some(4)
    }
}

fn search(repo: &git::Repo, q: &str) -> Vec<Entry> {
    let locals: HashSet<_> = repo.locals.iter().map(String::as_str).collect();
    let mut hits = Vec::new();
    for (remote, refs) in [(false, &repo.locals), (true, &repo.remotes)] {
        for b in refs {
            let label = if remote {
                let name = b.split_once('/').map_or(b.as_str(), |(_, name)| name);
                if locals.contains(name) {
                    continue;
                }
                b.strip_prefix("origin/").unwrap_or(b)
            } else {
                b.as_str()
            };
            if let Some(rank) = match_rank(label, q) {
                hits.push((rank, remote, label.len(), label, b));
            }
        }
    }
    // Match quality first, then local before remote, shorter names, and alphabetical ties.
    hits.sort_unstable();
    let mut rows = Vec::with_capacity(hits.len());
    for (_, remote, _, label, b) in hits {
        let icon = if remote { "globe" } else { "branch" };
        rows.push(Entry::new(label.into(), icon, Kind::Ref(b.clone())));
    }
    for tag in &repo.tags {
        if utils::fuzzy(tag, q).is_some() {
            rows.push(Entry::new(tag.clone(), "tag", Kind::Ref(tag.clone())));
        }
    }
    rows
}

fn append_tree(rows: &mut Vec<Entry>, repo: &git::Repo, folded: &HashSet<String>) {
    for (group, refs) in [
        ("Recent", &repo.recent),
        ("Local", &repo.locals),
        ("Remote", &repo.remotes),
        ("Tags", &repo.tags),
    ] {
        if refs.is_empty() {
            continue;
        }
        rows.push(Entry::group(group, group.into(), 0));
        if folded.contains(group) {
            continue;
        }
        let mut refs: Vec<_> = refs.iter().collect();
        if group == "Local" {
            // Lift the whole namespace containing HEAD, preserving its tree.
            let prefix = repo.branch.split('/').next();
            refs.sort_by_key(|r| r.split('/').next() != prefix);
        }
        // Keep namespace folders separate for local, remote and tag refs.
        let mut seen = HashSet::new();
        'refs: for b in refs {
            let mut level = 1;
            let mut label = b.as_str();
            if group != "Recent" {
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
                icon: match group {
                    "Tags" => "tag",
                    "Remote" => "globe",
                    _ => "branch",
                },
                kind: Kind::Ref(b.clone()),
                level: level.min(6),
                detail: if group == "Recent" {
                    String::new()
                } else {
                    repo.upstreams.get(b).cloned().unwrap_or_default()
                },
            });
        }
    }
}
