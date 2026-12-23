use super::Agent;
use crate::database::{DatabaseTarget, Relation};
use crate::utils::config;
use anyhow::Result;
use serde::{Deserialize, Serialize};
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

#[derive(Serialize, Deserialize)]
pub struct RecentTable {
    pub target: DatabaseTarget,
    pub relation: Relation,
    // Consecutive tables share one Data Source page in the window's back stack.
    #[serde(skip)]
    pub history_index: Option<usize>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub runs: Vec<super::RunConfig>,
    pub run_keys: HashMap<String, String>,
    pub selected_run: Option<String>,
    pub names: HashMap<String, String>,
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

    fn path(root: &Path) -> PathBuf {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut h = DefaultHasher::new();
        root.hash(&mut h);
        config().join(format!("{:x}.json", h.finish()))
    }
    pub fn load(root: &Path) -> Self {
        fs::read(Self::path(root))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }
    pub fn save(&self, root: &Path) -> Result<()> {
        fs::create_dir_all(config())?;
        fs::write(Self::path(root), serde_json::to_vec_pretty(self)?)?;
        fs::write(config().join("last"), root.as_os_str().as_encoded_bytes())?;
        Ok(())
    }
}
