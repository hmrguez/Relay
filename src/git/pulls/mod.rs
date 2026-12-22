use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

mod discussion;
mod files;
mod stack;
mod submit;
pub use discussion::read as discussion;
pub use discussion::{Comment, Discussion, Thread};
pub use files::Source;
pub use stack::Stack;
pub use submit::{Anchor, Decision, Submission};

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Scope {
    #[default]
    All,
    Mine,
    Assigned,
    Requested,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pull {
    #[serde(default)]
    id: String,
    #[serde(default)]
    is_cross_repository: bool,
    #[serde(skip)]
    pub stack: Option<Stack>,
    pub number: u64,
    pub title: String,
    pub is_draft: bool,
    pub author: Option<Author>,
    pub url: String,
    pub base_ref_oid: String,
    pub head_ref_oid: String,
    pub base_ref_name: String,
    pub head_ref_name: String,
}

#[derive(Clone, Deserialize)]
pub struct Author {
    pub login: String,
}

#[derive(Deserialize)]
pub struct File {
    pub filename: String,
    pub previous_filename: Option<String>,
    pub status: String,
    pub additions: usize,
    pub deletions: usize,
}

pub struct Review {
    pub pull: Pull,
    pub base: String,
    pub files: Vec<File>,
    pub discussion: Discussion,
}

fn gh(root: &Path, args: &[&str], input: Option<Value>) -> Result<Vec<u8>> {
    let mut command = Command::new("gh");
    command
        .current_dir(root)
        .args(args)
        .env_remove("GH_REPO")
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if input.is_some() {
        command.args(["--input", "-"]).stdin(Stdio::piped());
    }
    let mut child = command
        .spawn()
        .context("Install GitHub CLI (gh) and run gh auth login")?;
    if let Some(data) = input {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(data.to_string().as_bytes())?;
    }
    let out = child.wait_with_output()?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr);
        bail!("{}", msg.trim().chars().take(500).collect::<String>())
    }
    Ok(out.stdout)
}

pub fn list(root: &Path, scope: Scope, limit: usize) -> Result<Vec<Pull>> {
    let count = limit.to_string();
    let mut args = vec![
        "pr",
        "list",
        "--state",
        "open",
        "--limit",
        &count,
        "--json",
        "id,number,title,author,isDraft,url,baseRefOid,headRefOid,baseRefName,headRefName,isCrossRepository",
    ];
    match scope {
        Scope::All => (),
        Scope::Mine => args.extend(["--author", "@me"]),
        Scope::Assigned => args.extend(["--assignee", "@me"]),
        Scope::Requested => args.extend(["--search", "review-requested:@me"]),
    }
    let mut rows: Vec<Pull> = serde_json::from_slice(&gh(root, &args, None)?)?;
    stack::populate(root, &mut rows);
    Ok(rows)
}

impl Pull {
    // Pin follow-up calls to the selected repository, even if the remote changes.
    pub fn repo(&self) -> Result<&str> {
        self.url
            .strip_prefix("https://github.com/")
            .and_then(|s| s.strip_suffix(&format!("/pull/{}", self.number)))
            .filter(|s| s.split('/').count() == 2)
            .context("Pull request reviews require a github.com repository")
    }
}

fn graphql(root: &Path, repo: &str, query: &str, mut vars: Value) -> Result<Value> {
    let (owner, name) = repo.split_once('/').context("Missing repository owner")?;
    vars["owner"] = json!(owner);
    vars["name"] = json!(name);
    let response: Value = serde_json::from_slice(&gh(
        root,
        &["api", "graphql", "--hostname", "github.com"],
        Some(json!({"query":query,"variables":vars})),
    )?)?;
    Ok(response["data"]["repository"].clone())
}

pub fn load(root: &Path, mut pull: Pull) -> Result<Review> {
    // Start both requests together. A push since listing invalidates the comparison.
    let (discussion, comparison) = std::thread::scope(|s| {
        let task = s.spawn(|| files::compare(root, &pull));
        let discussion = discussion::read(root, &pull);
        (discussion, task.join().unwrap())
    });
    let discussion = discussion?;
    pull.title.clone_from(&discussion.title);
    pull.is_draft = discussion.is_draft;
    pull.head_ref_name.clone_from(&discussion.head_ref_name);
    pull.base_ref_name.clone_from(&discussion.base_ref_name);
    let (base, files) = if discussion.head_ref_oid == pull.head_ref_oid
        && discussion.base_ref_oid == pull.base_ref_oid
    {
        comparison?
    } else {
        pull.head_ref_oid.clone_from(&discussion.head_ref_oid);
        pull.base_ref_oid.clone_from(&discussion.base_ref_oid);
        files::compare(root, &pull)?
    };
    ensure!(
        files.len() == discussion.changed_files,
        "GitHub returned {} of {} files. Refresh or open the full comparison on GitHub.",
        files.len(),
        discussion.changed_files
    );
    Ok(Review {
        pull,
        base,
        files,
        discussion,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires an authenticated gh and a repository with an open PR"]
    fn live_review() -> Result<()> {
        let root = Path::new(".");
        let pull = list(root, Scope::All, 10)?
            .into_iter()
            .next()
            .context("No open PR")?;
        let review = load(root, pull)?;
        for file in review.files.iter().take(3) {
            let source = review.source(file)?;
            let (a, b) = source.read(root)?;
            println!("{}: {} → {} bytes", file.filename, a.len(), b.len());
        }
        Ok(())
    }
}
