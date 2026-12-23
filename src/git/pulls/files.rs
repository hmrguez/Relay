use super::*;
use crate::git::git;

#[derive(Deserialize)]
struct Comparison {
    merge_base_commit: Commit,
    files: Vec<File>,
}
#[derive(Deserialize)]
struct Commit {
    sha: String,
}

pub(super) fn compare(root: &Path, pull: &Pull) -> Result<(String, Vec<File>)> {
    let repo = pull.repo()?;
    let path = format!(
        "repos/{repo}/compare/{}...{}?per_page=1",
        pull.base_ref_oid, pull.head_ref_oid
    );
    let cmp: Comparison = serde_json::from_slice(&gh(
        root,
        &["api", &path, "--hostname", "github.com"],
        None,
    )?)?;
    let files = if cmp.files.len() < 300 {
        cmp.files
    } else {
        let path = format!("repos/{repo}/pulls/{}/files?per_page=100", pull.number);
        let pages: Vec<Vec<File>> = serde_json::from_slice(&gh(
            root,
            &[
                "api",
                &path,
                "--hostname",
                "github.com",
                "--paginate",
                "--slurp",
            ],
            None,
        )?)?;
        let current: Value = serde_json::from_slice(&gh(
            root,
            &[
                "api",
                &format!("repos/{repo}/pulls/{}", pull.number),
                "--hostname",
                "github.com",
            ],
            None,
        )?)?;
        ensure!(
            current["head"]["sha"] == pull.head_ref_oid
                && current["base"]["sha"] == pull.base_ref_oid,
            "Pull request changed. Refresh to continue."
        );
        pages.into_iter().flatten().collect()
    };
    Ok((cmp.merge_base_commit.sha, files))
}

use std::sync::{Arc, Mutex};
type Pair = (Arc<str>, Arc<str>);
#[derive(Clone)]
pub struct Source {
    cached: Arc<Mutex<Option<Pair>>>,
    pub repo: String,
    pub number: u64,
    pub head: String,
    pub base: String,
    before: Option<String>,
    after: Option<String>,
}

impl Review {
    pub fn source(&self, file: &File) -> Result<Source> {
        let old = file.previous_filename.as_ref().unwrap_or(&file.filename);
        Ok(Source {
            cached: Default::default(),
            repo: self.pull.repo()?.into(),
            number: self.pull.number,
            base: self.base.clone(),
            head: self.pull.head_ref_oid.clone(),
            before: (file.status != "added").then(|| format!("{}:{old}", self.base)),
            after: (file.status != "removed")
                .then(|| format!("{}:{}", self.pull.head_ref_oid, file.filename)),
        })
    }
}

// Read immutable objects, never the worktree. Fetch missing blobs in one round trip.
impl Source {
    pub fn read(&self, root: &Path) -> Result<Pair> {
        let mut cached = self.cached.lock().unwrap();
        if let Some(pair) = cached.as_ref() {
            return Ok(pair.clone());
        }
        let (a, b) = self.fetch(root)?;
        let pair: Pair = (a.into(), b.into());
        *cached = Some(pair.clone());
        Ok(pair)
    }
    fn fetch(&self, root: &Path) -> Result<(String, String)> {
        let local = |spec: &Option<String>| -> Result<Option<String>> {
            let Some(spec) = spec else {
                return Ok(Some(String::new()));
            };
            let Ok(size) = git(root, &["cat-file", "-s", spec]) else {
                return Ok(None);
            };
            ensure!(
                size.trim().parse::<usize>()? <= 5_000_000,
                "File exceeds 5 MB"
            );
            Ok(Some(git(root, &["cat-file", "blob", spec])?))
        };
        let mut before = local(&self.before)?;
        let mut after = local(&self.after)?;
        if before.is_some() && after.is_some() {
            return Ok((before.take().unwrap(), after.take().unwrap()));
        }
        let query = r#"query($owner:String!,$name:String!,$old:String,$new:String,$left:Boolean!,$right:Boolean!){
            repository(owner:$owner,name:$name){
                old:object(expression:$old) @include(if:$left){...blob}
                new:object(expression:$new) @include(if:$right){...blob}
            }
        } fragment blob on Blob { byteSize isBinary isTruncated text }"#;
        let result = graphql(
            root,
            &self.repo,
            query,
            json!({
                "old":self.before,"new":self.after,"left":before.is_none(),"right":after.is_none()
            }),
        )?;
        let resolve = |key: &str, cached: Option<String>| -> Result<String> {
            if let Some(text) = cached {
                return Ok(text);
            }
            let blob = &result[key];
            ensure!(blob["isBinary"] != true, "Binary files differ");
            ensure!(
                blob["isTruncated"] != true && blob["byteSize"].as_u64().unwrap_or(0) <= 5_000_000,
                "File exceeds GitHub's text preview limit"
            );
            Ok(blob["text"]
                .as_str()
                .context("GitHub could not display this file as text")?
                .into())
        };
        Ok((resolve("old", before)?, resolve("new", after)?))
    }
}

impl Source {
    // Query only data files at the pinned revision. Keep user-controlled paths
    // in GraphQL variables, including for forks and monorepos.
    pub(crate) fn configs(
        &self,
        root: &Path,
        rev: &str,
        paths: &[String],
    ) -> Result<Vec<(String, Arc<str>)>> {
        let mut variables = json!({});
        let mut args = String::new();
        let mut fields = String::new();
        for (i, path) in paths.iter().enumerate() {
            args.push_str(&format!(",$p{i}:String!"));
            fields.push_str(&format!(
                " p{i}:object(expression:$p{i}){{... on Blob{{byteSize isTruncated text}}}}"
            ));
            variables[format!("p{i}")] = json!(format!("{rev}:{path}"));
        }
        let query = format!(
            "query($owner:String!,$name:String!{args}){{repository(owner:$owner,name:$name){{{fields}}}}}"
        );
        let data = graphql(root, &self.repo, &query, variables)?;
        Ok(paths
            .iter()
            .enumerate()
            .filter_map(|(i, path)| {
                let value = &data[format!("p{i}")];
                if value["isTruncated"] == true || value["byteSize"].as_u64()? > 128_000 {
                    return None;
                }
                Some((path.clone(), Arc::from(value["text"].as_str()?)))
            })
            .collect())
    }
}
