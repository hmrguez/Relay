use super::{
    Session,
    settings::{project_path, write_atomic},
};
use anyhow::Result;
use std::{fs, path::Path};

impl Session {
    // Keep the index separate from frequently saved layout and connection settings.
    pub fn load_history(dir: &Path, root: &Path) -> Vec<Self> {
        let path = project_path(dir, root).with_extension("sessions.json");
        let Ok(bytes) = fs::read(path) else {
            return vec![];
        };
        let Ok(entries) = serde_json::from_slice::<Vec<serde_json::Value>>(&bytes) else {
            return vec![];
        };
        entries
            .into_iter()
            .filter_map(|row| serde_json::from_value::<Self>(row).ok())
            .filter(|s| uuid::Uuid::parse_str(&s.id).is_ok())
            .collect()
    }

    pub fn save_history(dir: &Path, root: &Path, sessions: &[&Self]) -> Result<()> {
        let path = project_path(dir, root).with_extension("sessions.json");
        write_atomic(&path, &serde_json::to_vec(sessions)?)
    }
}
