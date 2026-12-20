use anyhow::{Result, bail};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use uuid::Uuid;
pub fn search(paths: &[PathBuf], q: &str) -> Vec<(PathBuf, usize, String)> {
    let mut hits = vec![];
    if q.is_empty() {
        return hits;
    }
    let q = q.to_lowercase();
    for path in paths {
        if path.metadata().map_or(true, |m| m.len() > 2_000_000) {
            continue;
        }
        if let Ok(text) = fs::read_to_string(path) {
            for (i, line) in text.lines().enumerate() {
                if line.to_lowercase().contains(&q) {
                    hits.push((path.clone(), i, line.trim().chars().take(150).collect()));
                    if hits.len() >= 100 {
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
    fn protects_agent_edits() {
        let p = std::env::temp_dir().join(Uuid::new_v4().to_string());
        fs::write(&p, "one").unwrap();
        save(&p, "one", "two").unwrap();
        assert!(save(&p, "one", "three").is_err());
        assert_eq!(read(&p).unwrap(), "two");
        fs::remove_file(p).unwrap();
    }
}
