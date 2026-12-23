use super::*;
use crate::git::pulls::Source;

pub struct Entry {
    pub path: String,
    pub previous: Option<String>,
    pub status: String,
    pub source: Result<Source>,
}

impl Job {
    // Consume each handle as we go. Only the six handles held by the ordinary
    // file browser and the budgeted source pairs survive the pass.
    pub fn pull(
        &self,
        root: &Path,
        entries: Vec<Entry>,
        rules: Rules,
        mut budget: Budget,
    ) -> Result<Snapshot> {
        let mut files = Vec::new();
        let mut paths = Vec::new();
        let mut example = None;
        for entry in entries {
            ensure!(!self.cancelled.load(Relaxed), "Cancelled");
            let source = budget.take(|| {
                let src = entry.source?;
                let pair = src.read(root)?;
                if example.is_none() {
                    example = Some(src)
                }
                Ok(pair)
            });
            if source.is_ok() && rules.syntax && rules.links {
                for path in entry.previous.iter().chain([&entry.path]) {
                    paths.push(Change {
                        path: path.clone(),
                        code: String::new(),
                    });
                }
            }
            files.push(File {
                path: entry.path,
                previous: entry.previous,
                status: entry.status,
                source: source.map_err(|e| e.to_string()),
            });
            self.done.fetch_add(1, Relaxed);
        }
        let mut cfg = Configs::default();
        if let Some(src) = example
            && !paths.is_empty()
        {
            let paths = configs(&paths).into_iter().take(128).collect::<Vec<_>>();
            let mut reader = Batch::new(root)?;
            for (side, rev) in [&src.base, &src.head].into_iter().enumerate() {
                if paths.is_empty() {
                    break;
                }
                if git(root, &["cat-file", "-e", rev]).is_ok() {
                    for path in &paths {
                        ensure!(!self.cancelled.load(Relaxed), "Cancelled");
                        if let Ok(text) = reader.read(&format!("{rev}:{path}"))
                            && text.len() <= 128_000
                        {
                            cfg[side].insert(path.clone(), text);
                        }
                    }
                } else {
                    for batch in paths.chunks(16) {
                        ensure!(!self.cancelled.load(Relaxed), "Cancelled");
                        if let Ok(found) = src.configs(root, rev, batch) {
                            cfg[side].extend(found)
                        }
                    }
                }
            }
        }
        ensure!(!self.cancelled.load(Relaxed), "Cancelled");
        Ok(Snapshot {
            outline: Outline::build(files, cfg, rules, &self.cancelled)?,
            local: None,
        })
    }
}

#[test]
fn unavailable_pull_file_never_falls_back_to_disk_or_an_empty_pair() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("file.ts"), "not the PR").unwrap();
    let job = Job::default();
    let entry = Entry {
        path: "file.ts".into(),
        previous: None,
        status: "modified".into(),
        source: Err(anyhow::anyhow!("Missing blob")),
    };
    let out = job
        .pull(
            dir.path(),
            vec![entry],
            Rules::default(),
            Budget {
                files: 10,
                bytes: 1024,
            },
        )
        .unwrap()
        .outline;
    assert!(out.files[0].source.is_err());
    assert_eq!(out.edits[0].target(), None);
    assert!(out.edits[0].reason.contains("Missing blob"));
}
