use super::{Chat, Session, Sessions};
use std::{collections::HashMap, path::Path};

impl Sessions {
    pub(in crate::app) fn restore(dir: &Path, root: &Path) -> Self {
        let mut sessions = Self::default();
        sessions.merge(Session::load_history(dir, root));
        sessions.history_dirty = false;
        sessions
    }

    // An empty or partial provider scan can reflect an unavailable index,
    // a disabled agent, or an older thread beyond the provider's limit.
    pub(super) fn merge(&mut self, list: Vec<Session>) {
        if list.is_empty() {
            return;
        }
        let mut positions = self
            .chats
            .iter()
            .enumerate()
            .map(|(i, c)| (c.info.id.clone(), i))
            .collect::<HashMap<_, _>>();
        for mut entry in list {
            if let Some(&i) = positions.get(&entry.id) {
                let chat = &mut self.chats[i];
                if entry.log.is_none() {
                    entry.log.clone_from(&chat.info.log);
                }
                self.history_dirty |= chat.pending || chat.info != entry;
                chat.info = entry;
                chat.pending = false;
            } else {
                positions.insert(entry.id.clone(), self.chats.len());
                self.chats.push(Chat::new(entry, false));
                self.history_dirty = true;
            }
        }
    }

    pub(super) fn save_history(&mut self, dir: &Path, root: &Path) -> anyhow::Result<()> {
        let entries = self
            .chats
            .iter()
            .filter(|c| !c.pending)
            .map(|c| &c.info)
            .collect::<Vec<_>>();
        Session::save_history(dir, root, &entries)?;
        self.history_dirty = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Agent;

    fn session(agent: Agent) -> Session {
        Session {
            id: uuid::Uuid::new_v4().to_string(),
            title: "Find the bug".into(),
            agent,
            log: Some("/logs/chat.jsonl".into()),
            created: 1,
            time: 2,
        }
    }

    #[test]
    fn history_survives_restart_and_partial_scans() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let dir = dir.path();
        let root = Path::new("/project");
        let mut codex = session(Agent::Codex);
        let claude = session(Agent::Claude);
        let mut sessions = Sessions::default();
        sessions.chats.push(Chat::new(session(Agent::Codex), true));
        sessions.chats.push(Chat::new(claude.clone(), true));
        sessions.merge(vec![claude.clone(), codex.clone()]);
        assert!(sessions.history_dirty);
        sessions.save_history(dir, root)?;
        assert!(Sessions::restore(dir, Path::new("/other")).chats.is_empty());

        let mut restored = Sessions::restore(dir, root);
        restored.merge(vec![]);
        assert!(!restored.history_dirty);
        assert_eq!(restored.chats.len(), 2);
        assert!(
            restored
                .chats
                .iter()
                .all(|c| !c.pending && c.terminal.is_none())
        );
        assert!(restored.chats[0].info == claude);
        assert!(restored.chats[1].info == codex);
        codex.time += 1;
        codex.title = "Updated".into();
        codex.log = None;
        restored.merge(vec![codex.clone()]);
        assert!(restored.history_dirty);
        restored.save_history(dir, root)?;
        let mut reopened = Sessions::restore(dir, root);
        reopened.merge(vec![codex]);
        assert!(!reopened.history_dirty);
        assert_eq!(reopened.chats.len(), 2);
        assert!(reopened.chats[0].info == claude);
        assert_eq!(reopened.chats[1].info.title, "Updated");
        assert_eq!(
            reopened.chats[1].info.log.as_deref(),
            Some(Path::new("/logs/chat.jsonl"))
        );
        Ok(())
    }
}
