use anyhow::{Context, Result, bail, ensure};
use std::{
    path::Path,
    process::{Command, Stdio},
    time::Duration,
};

fn git(root: &Path, args: &[&str]) -> Result<String> {
    let out = Command::new("git")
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
#[derive(Clone, Debug)]
pub struct Change {
    pub path: String,
    pub code: String,
}
#[derive(Clone, Default)]
pub struct Commit {
    pub hash: String,
    pub refs: String,
    pub author: String,
    pub date: String,
    pub subject: String,
    pub body: String,
    pub parents: Vec<String>,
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
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Filter {
    pub branch: String,
    pub author: String,
    pub since: String,
    pub file: Option<String>,
    pub lines: Option<(usize, usize)>,
    pub limit: usize,
}
pub fn log(root: &Path, f: &Filter) -> Result<Vec<Commit>> {
    let mut args = vec![
        "log",
        "--no-patch",
        "--topo-order",
        "--date=format-local:%-d/%-m/%y, %-I:%M %p",
        "--format=%H%x00%P%x00%D%x00%an%x00%ad%x00%s%x00%b%x00",
    ];
    let limit = format!("-{}", f.limit.max(500));
    args.push(&limit);
    let user = format!("--author={}", f.author);
    let since = format!("--since={}", f.since);
    if !f.author.is_empty() {
        args.push(&user)
    }
    if !f.since.is_empty() {
        args.push(&since)
    }
    let lines;
    if let (Some(path), Some((a, b))) = (&f.file, f.lines) {
        lines = format!("{a},{b}:{path}");
        args.extend(["-L", &lines]);
    } else if f.branch.is_empty() && f.file.is_none() {
        args.push("--all");
    }
    if !f.branch.is_empty() {
        ensure!(!f.branch.starts_with('-'));
        args.push(&f.branch)
    }
    args.push("--");
    if let Some(path) = &f.file
        && f.lines.is_none()
    {
        args.push(path)
    }
    let raw = git(root, &args)?;
    Ok(raw
        .split('\0')
        .collect::<Vec<_>>()
        .as_chunks::<7>()
        .0
        .iter()
        .map(|p| Commit {
            hash: p[0].trim().into(),
            parents: p[1].split_whitespace().map(String::from).collect(),
            refs: p[2].replace("HEAD -> ", ""),
            author: p[3].into(),
            date: p[4].into(),
            subject: p[5].into(),
            body: p[6].trim().into(),
        })
        .collect())
}
pub fn files(root: &Path, hash: &str) -> Result<Vec<Change>> {
    let raw = git(
        root,
        &[
            "diff-tree",
            "--relative",
            "--root",
            "--first-parent",
            "-m",
            "--no-renames",
            "--name-status",
            "--no-commit-id",
            "-r",
            "-z",
            hash,
            "--",
            ".",
        ],
    )?;
    Ok(raw
        .split_terminator('\0')
        .collect::<Vec<_>>()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|a| Change {
            code: a[0].into(),
            path: a[1].into(),
        })
        .collect())
}
#[derive(Clone, PartialEq)]
pub enum Operation {
    Commit {
        paths: Vec<String>,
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
    Restore(String),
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
            Self::Restore(p) => format!("Discard all staged and unstaged changes to {p}"),
            Self::Stage(p) => format!("Add {p}"),
            Self::Unstage(p) => format!("Unstage {p}"),
            Self::Fetch => "Fetch".into(),
            Self::Pull => "Pull (fast-forward only)".into(),
            Self::Push => "Push current branch to upstream".into(),
        }
    }
}
pub fn run(root: &Path, op: &Operation) -> Result<String> {
    use Operation::*;
    match op {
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
            run(root, &Rebase(base.clone()))
        }
        SwitchUpdate(b) => {
            run(root, &Switch(b.clone(), false))?;
            run(root, &Pull)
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
        Push => git(root, &["push"]),
        Stage(p) => git(root, &["add", "--", p]),
        Unstage(p) => git(root, &["restore", "--staged", "--", p]),
        Restore(p) => git(
            root,
            &[
                "restore",
                "--source=HEAD",
                "--staged",
                "--worktree",
                "--",
                p,
            ],
        ),
        Commit {
            paths,
            msg,
            amend,
            push,
        } => {
            ensure!(!paths.is_empty() || *amend, "Select files to commit");
            ensure!(!msg.trim().is_empty(), "Enter a commit message");
            let repo = status(root)?;
            let mut add = vec!["add", "--intent-to-add", "--"];
            for path in paths {
                let c = repo
                    .changes
                    .iter()
                    .find(|c| &c.path == path)
                    .context("The file changed on disk. Refresh and review.")?;
                ensure!(
                    c.code == "??" || c.code.contains(' '),
                    "{} has staged and unstaged changes. Resolve the index first.",
                    path
                );
                if c.code == "??" {
                    add.push(path)
                }
            }
            if add.len() > 3 {
                git(root, &add)?;
            }
            let mut args = vec!["commit", "--only", "-m", msg];
            if *amend {
                args.push("--amend")
            }
            args.push("--");
            args.extend(paths.iter().map(String::as_str));
            let mut text = git(root, &args)?;
            if *push {
                match git(root, &["push"]) {
                    Ok(s) => text.push_str(&s),
                    Err(e) => text.push_str(&format!("Committed locally. Push failed: {e}")),
                }
            }
            Ok(text)
        }
    }
}
#[derive(Default)]
pub struct Diff {
    pub path: String,
    pub left: String,
    pub right: String,
    pub rows: Vec<Line>,
    pub unified: Vec<(usize, bool)>,
    pub unified_hunks: Vec<usize>,
    pub compact: Vec<(usize, usize)>,
    pub compact_unified: Vec<(usize, usize)>,
    pub max_width: usize,
    pub hunks: Vec<usize>,
    pub message: String,
}
// Keep three unchanged lines around each edit. The second value is
// the number of hidden lines represented by a fold marker.
fn compact_rows(changes: impl Iterator<Item = bool>) -> Vec<(usize, usize)> {
    let mut result = vec![];
    let mut start = 0;
    let mut n = 0;
    for (i, changed) in changes.enumerate() {
        n = i + 1;
        if !changed {
            continue;
        }
        let a = if start == 0 { 0 } else { (start + 3).min(i) };
        let b = i.saturating_sub(3);
        if a + 1 < b {
            result.extend((start..a).map(|p| (p, 0)));
            result.push((a, b - a));
            start = b;
        }
        result.extend((start..=i).map(|p| (p, 0)));
        start = i + 1;
    }
    let end = if start == 0 || start + 4 >= n {
        n
    } else {
        start + 3
    };
    result.extend((start..end).map(|p| (p, 0)));
    if end < n {
        result.push((end, n - end))
    }
    result
}
pub struct Line {
    pub a: Option<SourceLine>,
    pub b: Option<SourceLine>,
    pub changed: bool,
}
pub struct SourceLine {
    pub number: usize,
    pub text: String,
    pub styles: Vec<(std::ops::Range<usize>, gpui::HighlightStyle)>,
}
// Parse the entire revision once, so JSX, template literals and multiline
// comments keep their context even when only one hunk is visible.
fn highlighted(
    text: &str,
    path: &str,
    theme: &gpui_component::highlighter::HighlightTheme,
) -> Vec<Option<SourceLine>> {
    use gpui_component::{highlighter::SyntaxHighlighter, input::Rope};
    let text = text.replace('\t', "    ");
    let mut syntax = SyntaxHighlighter::new(crate::language::for_path(Path::new(path)).syntax);
    let source = Rope::from(text.as_str());
    syntax.update(None, &source);
    let runs = syntax.styles(&(0..source.len()), theme);
    let mut offset = 0;
    let mut first = 0;
    text.split_inclusive('\n')
        .enumerate()
        .map(|(i, raw)| {
            let text = raw.trim_end_matches(['\r', '\n']);
            let end = offset + text.len();
            while first < runs.len() && runs[first].0.end <= offset {
                first += 1
            }
            let mut styles = vec![];
            for (r, style) in &runs[first..] {
                if r.start >= end {
                    break;
                }
                let start = r.start.max(offset);
                let stop = r.end.min(end);
                if start < stop {
                    styles.push((start - offset..stop - offset, *style))
                }
            }
            offset += raw.len();
            Some(SourceLine {
                number: i + 1,
                text: text.to_owned(),
                styles,
            })
        })
        .collect()
}
pub fn working_files(root: &Path, base: &str) -> Result<Vec<String>> {
    ensure!(!base.starts_with('-'));
    Ok(git(
        root,
        &[
            "diff",
            "--relative",
            "--name-only",
            "--no-renames",
            "-z",
            base,
            "--",
            ".",
        ],
    )?
    .split_terminator('\0')
    .map(str::to_owned)
    .collect())
}

#[derive(Clone, PartialEq)]
pub enum Revision {
    Commit(String),
    Against(String),
}
pub fn diff(
    root: &Path,
    path: &str,
    revision: Option<&Revision>,
    theme: &gpui_component::highlighter::HighlightTheme,
) -> Result<Diff> {
    let mut d = Diff {
        path: path.to_owned(),
        ..Default::default()
    };
    let (a, b) = if let Some(Revision::Against(base)) = revision {
        d.left = base.clone();
        d.right = "Local".into();
        (base.clone(), String::new())
    } else if let Some(Revision::Commit(h)) = revision {
        let parent = git(root, &["log", "-1", "--format=%P", h])?
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_owned();
        d.right = h[..8].into();
        d.left = parent.chars().take(8).collect();
        (parent, h.to_owned())
    } else {
        d.left = "HEAD".into();
        d.right = "Local".into();
        ("HEAD".into(), String::new())
    };
    let blob = |rev: &str| -> Result<String> {
        if rev.is_empty() {
            return Ok(String::new());
        }
        let spec = format!("{rev}:./{path}");
        let Ok(sz) = git(root, &["cat-file", "-s", &spec]) else {
            return Ok(String::new());
        };
        ensure!(
            sz.trim().parse::<usize>()? <= 5_000_000,
            "File exceeds 5 MB"
        );
        git(root, &["cat-file", "blob", &spec])
    };
    let before = blob(&a)?;
    let file = root.join(path);
    let after = if b.is_empty() {
        if file.is_symlink() {
            file.read_link()?.to_string_lossy().to_string()
        } else if file.exists() {
            crate::project::read(&file)?
        } else {
            String::new()
        }
    } else {
        blob(&b)?
    };
    ensure!(
        !before.contains('\0') && !after.contains('\0'),
        "Binary files differ"
    );
    let mut old = highlighted(&before, path, theme);
    let mut new = highlighted(&after, path, theme);
    d.max_width = old
        .iter()
        .chain(&new)
        .flatten()
        .map(|v| v.text.len())
        .max()
        .unwrap_or(0);
    let delta = similar::TextDiff::configure()
        .timeout(Duration::from_millis(300))
        .diff_lines(&before, &after);
    for op in delta.ops() {
        let left = op.old_range();
        let right = op.new_range();
        let changed = op.tag() != similar::DiffTag::Equal;
        let base = d.rows.len();
        if changed {
            d.hunks.push(base);
            d.unified_hunks.push(d.unified.len());
            d.unified.extend((0..left.len()).map(|i| (base + i, true)));
        }
        d.unified
            .extend((0..right.len()).map(|i| (base + i, false)));
        for i in 0..left.len().max(right.len()) {
            d.rows.push(Line {
                a: if i < left.len() {
                    old[left.start + i].take()
                } else {
                    None
                },
                b: if i < right.len() {
                    new[right.start + i].take()
                } else {
                    None
                },
                changed,
            });
        }
    }
    d.compact = compact_rows(d.rows.iter().map(|l| l.changed));
    d.compact_unified = compact_rows(d.unified.iter().map(|(i, _)| d.rows[*i].changed));
    if d.hunks.is_empty() {
        d.message = "No text differences".into()
    }
    Ok(d)
}
pub fn blame(root: &Path, path: &str, (a, b): (usize, usize)) -> Result<String> {
    git(
        root,
        &[
            "blame",
            "--date=short",
            "-L",
            &format!("{a},{b}"),
            "--",
            path,
        ],
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn branch_actions_use_local_refs_without_forcing_changes() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        git(root, &["init", "-b", "main"])?;
        git(root, &["config", "core.hooksPath", "/dev/null"])?;
        git(
            root,
            &[
                "-c",
                "user.name=Relay",
                "-c",
                "user.email=test@example.invalid",
                "commit",
                "-m",
                "initial",
                "--allow-empty",
                "--no-gpg-sign",
            ],
        )?;
        run(
            root,
            &Operation::CreateFrom("main".into(), "ui/menus".into()),
        )?;
        run(
            root,
            &Operation::SwitchRebase("main".into(), "ui/menus".into()),
        )?;
        assert_eq!(current_branch(root), "main");
        let other = dir.path().join("preview");
        run(
            root,
            &Operation::Worktree("ui/menus".into(), other.display().to_string()),
        )?;
        assert_ne!(current_branch(&other), "main");
        assert!(run(root, &Operation::Rename("main".into(), "ui/menus".into())).is_err());
        Ok(())
    }
    #[test]
    fn selective_commit_and_history() -> Result<()> {
        let t = tempfile::tempdir()?;
        let root = t.path();
        git(root, &["init", "-b", "main"])?;
        for (k, v) in [
            ("user.email", "test@example.invalid"),
            ("user.name", "Relay"),
            ("commit.gpgsign", "false"),
            ("core.hooksPath", "/dev/null"),
        ] {
            git(root, &["config", k, v])?;
        }
        let write = |p: &str, s: &str| std::fs::write(root.join(p), s).unwrap();
        let commit = |path: &str| {
            run(
                root,
                &Operation::Commit {
                    paths: vec![path.into()],
                    msg: "subject".into(),
                    push: false,
                    amend: false,
                },
            )
        };
        write("a [1].ts", "a\nb\n");
        commit("a [1].ts")?;
        write("a [1].ts", "a\nc\nd\n");
        write("keep", "staged");
        run(root, &Operation::Stage("keep".into()))?;
        let theme = gpui_component::highlighter::HighlightTheme::default_dark();
        let delta = diff(root, "a [1].ts", None, &theme)?;
        assert_eq!(delta.hunks, [1]);
        assert_eq!(
            delta.unified,
            [(0, false), (1, true), (1, false), (2, false)]
        );
        commit("a [1].ts")?;
        assert_eq!(
            git(root, &["diff", "--cached", "--name-only"])?.trim(),
            "keep"
        );
        let f = Filter {
            file: Some("a [1].ts".into()),
            lines: Some((2, 2)),
            ..Default::default()
        };
        let log = log(root, &f)?;
        assert_eq!(log.len(), 2);
        let h = &log[0].hash;
        assert_eq!(files(root, h)?[0].path, "a [1].ts");
        assert_eq!(
            diff(root, "a [1].ts", Some(&Revision::Commit(h.into())), &theme)?.hunks,
            [1]
        );
        assert!(blame(root, "a [1].ts", (2, 2))?.contains("Relay"));
        run(root, &Operation::Switch("topic".into(), true))?;
        run(root, &Operation::Switch("main".into(), false))?;
        assert!(status(root)?.recent.contains(&"topic".to_string()));
        run(root, &Operation::Rename("topic".into(), "another".into()))?;
        run(
            root,
            &Operation::CreateFrom("another".into(), "branch-test".into()),
        )?;
        run(root, &Operation::Delete("another".into()))?;
        assert_eq!(status(root)?.branch, "branch-test");
        assert!(working_files(root, "main")?.contains(&"keep".to_owned()));
        assert_eq!(
            diff(
                root,
                "keep",
                Some(&Revision::Against("main".into())),
                &theme
            )?
            .left,
            "main"
        );
        write("keep", "both");
        assert!(commit("keep").is_err());
        Ok(())
    }
}

#[cfg(test)]
mod syntax_tests {
    use super::*;
    #[test]
    fn compact_diff_preserves_hunks() {
        let folded = compact_rows((0..40).map(|i| i == 3 || i == 30));
        assert_eq!(&folded[7..9], &[(7, 20), (27, 0)]);
        assert!(folded.contains(&(30, 0)));
        assert_eq!(folded.last(), Some(&(34, 6)));
    }
    #[test]
    fn both_revisions_have_token_colors() -> Result<()> {
        crate::language::register_syntax();
        let repo = tempfile::tempdir()?;
        let root = repo.path();
        git(root, &["init"])?;
        let p = "highlight.tsx";
        std::fs::write(root.join(p), "const café = 'old'\n/* hello\nthere */\n")?;
        git(root, &["add", p])?;
        git(
            root,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "core.hooksPath=/dev/null",
                "commit",
                "--no-gpg-sign",
                "-m",
                "init",
            ],
        )?;
        std::fs::write(root.join(p), "const café = 'new'\n/* hello\nthere */\n")?;
        let theme = gpui_component::highlighter::HighlightTheme::default_dark();
        let d = diff(root, p, None, &theme)?;
        for row in [&d.rows[0].a, &d.rows[0].b] {
            let l = row.as_ref().unwrap();
            for index in [0, l.text.find('\'').unwrap()] {
                assert!(
                    l.styles
                        .iter()
                        .any(|(r, s)| r.contains(&index) && s.color.is_some())
                );
            }
        }
        assert!(
            d.rows[2]
                .b
                .as_ref()
                .unwrap()
                .styles
                .iter()
                .any(|(_, s)| s.color.is_some())
        );
        Ok(())
    }
}
