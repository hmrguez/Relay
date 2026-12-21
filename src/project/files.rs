use anyhow::{Result, bail};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use uuid::Uuid;
pub struct SearchOptions {
    pub match_case: bool,
    pub max_bytes: u64,
    pub limit: usize,
    pub snippet: usize,
}
pub fn search(paths: &[PathBuf], q: &str, options: SearchOptions) -> Vec<(PathBuf, usize, String)> {
    let mut hits = vec![];
    if q.is_empty() {
        return hits;
    }
    let q = if options.match_case {
        q.to_owned()
    } else {
        q.to_lowercase()
    };
    for path in paths {
        if path
            .metadata()
            .map_or(true, |m| m.len() > options.max_bytes)
        {
            continue;
        }
        if let Ok(text) = fs::read_to_string(path) {
            for (i, line) in text.lines().enumerate() {
                let found = if options.match_case {
                    line.contains(&q)
                } else {
                    line.to_lowercase().contains(&q)
                };
                if found {
                    hits.push((
                        path.clone(),
                        i,
                        line.trim().chars().take(options.snippet).collect(),
                    ));
                    if hits.len() >= options.limit {
                        return hits;
                    }
                }
            }
        }
    }
    hits
}
pub fn read(path: &Path) -> Result<String> {
    if path.metadata()?.len() > 5_000_000 {
        bail!("File is larger than 5 MB")
    }
    let text = fs::read_to_string(path)?;
    if text.contains('\0') {
        bail!("Binary file")
    }
    Ok(text)
}
pub fn save(path: &Path, expected: &str, value: &str) -> Result<()> {
    let path = path.canonicalize()?;
    if fs::read_to_string(&path)? != expected {
        bail!("File changed on disk. Save a copy or reload before editing.")
    }
    let tmp = path.with_file_name(format!(".relay-{}", Uuid::new_v4()));
    let mut f = fs::File::create_new(&tmp)?;
    let result = (|| -> Result<()> {
        f.set_permissions(path.metadata()?.permissions())?;
        f.write_all(value.as_bytes())?;
        f.sync_all()?;
        if fs::read_to_string(&path)? != expected {
            bail!("File changed while saving")
        }
        fs::rename(&tmp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_search_respects_case_limits_and_unicode_snippets() {
        let dir = tempfile::tempdir().unwrap();
        let paths = [dir.path().join("notes")];
        fs::write(&paths[0], "One🍒a\none🍏b\nOne🍒c").unwrap();
        let options = || SearchOptions {
            match_case: false,
            max_bytes: 100,
            limit: 2,
            snippet: 4,
        };
        let hits = search(&paths, "one", options());
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].2, "One🍒");
        let hits = search(
            &paths,
            "one",
            SearchOptions {
                match_case: true,
                ..options()
            },
        );
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].1, 1);
        assert!(
            search(
                &paths,
                "one",
                SearchOptions {
                    max_bytes: 4,
                    ..options()
                }
            )
            .is_empty()
        );
    }
    #[test]
    fn protects_agent_edits() {
        let p = std::env::temp_dir().join(Uuid::new_v4().to_string());
        fs::write(&p, "one").unwrap();
        save(&p, "one", "two").unwrap();
        assert!(save(&p, "one", "three").is_err());
        assert_eq!(read(&p).unwrap(), "two");
        fs::remove_file(p).unwrap();
    }
}
