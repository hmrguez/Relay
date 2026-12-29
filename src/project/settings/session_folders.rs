use super::Settings;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct SessionFolder {
    pub name: String,
    pub collapsed: bool,
    pub members: HashSet<String>,
}

impl Settings {
    // Index once for the sidebar or a search, without persisting duplicate membership data.
    pub fn session_folder_indices(&self) -> HashMap<&str, usize> {
        self.session_folders
            .iter()
            .enumerate()
            .flat_map(|(i, f)| f.members.iter().map(move |id| (id.as_str(), i)))
            .collect()
    }

    pub fn session_folder(&self, id: &str) -> Option<&str> {
        self.session_folders
            .iter()
            .find(|f| f.members.contains(id))
            .map(|f| f.name.as_str())
    }

    pub fn name_session_folder(
        &mut self,
        old: Option<&str>,
        name: &str,
    ) -> Result<(), &'static str> {
        let name = name.trim();
        if name.is_empty() {
            return Err("Enter a folder name");
        }
        let key = name.to_lowercase();
        if self
            .session_folders
            .iter()
            .any(|f| Some(f.name.as_str()) != old && f.name.to_lowercase() == key)
        {
            return Err("A folder with that name already exists");
        }
        if let Some(old) = old {
            let folder = self
                .session_folders
                .iter_mut()
                .find(|f| f.name == old)
                .ok_or("Folder no longer exists")?;
            folder.name = name.into();
        } else {
            self.session_folders.push(SessionFolder {
                name: name.into(),
                ..Default::default()
            });
        }
        self.session_folders
            .sort_by_cached_key(|f| f.name.to_lowercase());
        Ok(())
    }

    pub fn move_session(&mut self, id: &str, destination: Option<&str>) {
        if destination.is_some_and(|name| !self.session_folders.iter().any(|f| f.name == name)) {
            return;
        }
        for folder in &mut self.session_folders {
            if Some(folder.name.as_str()) == destination {
                folder.members.insert(id.into());
                folder.collapsed = false;
            } else {
                folder.members.remove(id);
            }
        }
    }

    pub fn rebind_session_folder(&mut self, old: &str, new: &str) {
        if let Some(folder) = self.session_folder(old).map(str::to_owned) {
            for f in &mut self.session_folders {
                f.members.remove(old);
                if f.name == folder {
                    f.members.insert(new.into());
                } else {
                    f.members.remove(new);
                }
            }
        }
    }
}
