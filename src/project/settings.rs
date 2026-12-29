mod session_folders;
use super::Agent;
use crate::database::{DatabaseTarget, Relation};
use crate::utils::config;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{ErrorKind, Write};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionResult {
    pub unread: bool,
    pub failed: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct RecentTable {
    pub target: DatabaseTarget,
    pub relation: Relation,
    // Consecutive tables share one Data Source page in the window's back stack.
    #[serde(skip)]
    pub history_index: Option<usize>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    #[serde(skip)]
    pub(crate) load_error: Option<String>,
    pub runs: Vec<super::RunConfig>,
    pub run_keys: HashMap<String, String>,
    pub selected_run: Option<String>,
    pub names: HashMap<String, String>,
    pub session_folders: Vec<session_folders::SessionFolder>,
    pub pins: HashSet<String>,
    pub archived: HashSet<String>,
    pub results: HashMap<String, SessionResult>,
    pub agent: Agent,
    pub recent: Vec<PathBuf>,
    pub recent_tables: Vec<RecentTable>,
    pub databases: Vec<PathBuf>,
    pub sources: Vec<crate::sources::Source>,
    pub sidebar: f32,
    pub bottom: f32,
    pub git_height: f32,
    pub data_width: f32,
    pub session_width: f32,
    pub session_height: f32,
    pub branches_width: f32,
    pub details_width: f32,
    pub query_height: f32,
    pub review_groups: [bool; 2],
    pub commit_height: f32,
}
impl Settings {
    pub fn remember_table(&mut self, target: DatabaseTarget, relation: &Relation, index: usize) {
        self.recent_tables.retain(|t| {
            t.target != target
                || t.relation.schema != relation.schema
                || t.relation.name != relation.name
        });
        self.recent_tables.insert(
            0,
            RecentTable {
                target,
                relation: relation.clone(),
                history_index: Some(index),
            },
        );
        self.recent_tables.truncate(80);
    }

    pub fn remove_source(&mut self, i: usize) {
        self.sources.remove(i);
        self.recent_tables.retain_mut(|table| {
            if let DatabaseTarget::Postgres(index) = &mut table.target {
                if *index == i {
                    return false;
                }
                if *index > i {
                    *index -= 1;
                }
            }
            true
        });
    }

    // DefaultHasher and Path::hash are not stable across Rust releases.
    fn legacy_path(dir: &Path, root: &Path) -> PathBuf {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut h = DefaultHasher::new();
        root.hash(&mut h);
        dir.join(format!("{:x}.json", h.finish()))
    }

    pub fn load(root: &Path) -> Self {
        Self::load_from(&config(), root).unwrap_or_else(|e| Self {
            load_error: Some(format!("Could not read project settings · {e}")),
            ..Default::default()
        })
    }

    fn load_from(dir: &Path, root: &Path) -> Result<Self> {
        let bytes = fs::read(project_path(dir, root)).or_else(|e| {
            if e.kind() == ErrorKind::NotFound {
                fs::read(Self::legacy_path(dir, root))
            } else {
                Err(e)
            }
        });
        match bytes {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn save(&self, root: &Path) -> Result<()> {
        self.save_to(&config(), root)
    }

    fn save_to(&self, dir: &Path, root: &Path) -> Result<()> {
        // Opening a project automatically saves. Never replace unreadable settings with defaults.
        if let Some(error) = &self.load_error {
            anyhow::bail!("{error}");
        }
        // The project file is the commit point for newly staged Keychain items.
        write_atomic(&dir.join("last"), root.as_os_str().as_encoded_bytes())?;
        write_atomic(&project_path(dir, root), &serde_json::to_vec_pretty(self)?)
    }
}

pub(super) fn project_path(dir: &Path, root: &Path) -> PathBuf {
    let digest = Sha256::digest(root.as_os_str().as_encoded_bytes());
    dir.join(format!("{digest:x}.json"))
}

pub(super) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let dir = path.parent().unwrap();
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(bytes)?;
    tmp.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migrate_legacy_settings_once() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let dir = dir.path();
        let root = Path::new("/test project");
        fs::write(Settings::legacy_path(dir, root), br#"{"pins":["one"]}"#)?;
        let mut settings = Settings::load_from(dir, root)?;
        assert!(settings.pins.contains("one"));
        settings.archived.insert("two".into());
        settings.save_to(dir, root)?;
        let restored = Settings::load_from(dir, root)?;
        assert!(restored.pins.contains("one") && restored.archived.contains("two"));
        assert!(
            Settings::load_from(dir, Path::new("/other"))?
                .pins
                .is_empty()
        );
        fs::write(project_path(dir, root), b"{")?;
        assert!(Settings::load_from(dir, root).is_err());
        Ok(())
    }
}
