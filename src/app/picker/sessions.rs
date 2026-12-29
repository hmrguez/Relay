use super::*;
use IdeCommand::{Pick, Sessions};

impl Ide {
    pub(super) fn session_search(&self, prefs: &Preferences) -> Vec<Choice> {
        let membership = self.settings.session_folder_indices();
        self.sessions
            .history(prefs)
            .map(|(_, c)| {
                let mut item = self.session_choice(&c.info, prefs.only_agent.is_none());
                if let Some(&index) = membership.get(c.info.id.as_str()) {
                    let name = &self.settings.session_folders[index].name;
                    item.1 = if item.1.is_empty() {
                        name.clone()
                    } else {
                        format!("{name} · {}", item.1)
                    };
                }
                item
            })
            .collect()
    }

    pub(super) fn session_actions(&self, id: &str) -> Vec<Choice> {
        let mut rows = vec![
            choice("Rename…", "", Pick(Picker::Name(id.into()))),
            choice(
                if self.settings.pins.contains(id) {
                    "Unpin"
                } else {
                    "Pin to top"
                },
                "",
                Sessions(SessionAction::Pin(id.into())),
            ),
            choice(
                "Move to folder…",
                "",
                Pick(if self.settings.session_folders.is_empty() {
                    Picker::NewSessionFolder(Some(id.into()))
                } else {
                    Picker::MoveSession(id.into())
                }),
            ),
        ];
        if self.settings.session_folder(id).is_some() {
            rows.push(choice(
                "Remove from folder",
                "",
                Sessions(SessionAction::MoveToFolder(id.into(), None)),
            ));
        }
        rows.push(choice(
            if self.settings.archived.contains(id) {
                "Restore session"
            } else {
                "Archive in Relay"
            },
            "",
            Sessions(SessionAction::Archive(id.into())),
        ));
        if self.terminal(id).is_some() {
            rows.push(choice(
                "Stop terminal",
                "",
                Sessions(SessionAction::Stop(id.into())),
            ));
        }
        rows
    }

    pub(super) fn folder_destinations(&self, id: &str) -> Vec<Choice> {
        let mut rows: Vec<_> = self
            .settings
            .session_folders
            .iter()
            .filter(|f| !f.members.contains(id))
            .map(|f| {
                choice(
                    &f.name,
                    "",
                    Sessions(SessionAction::MoveToFolder(id.into(), Some(f.name.clone()))),
                )
            })
            .collect();
        rows.push(choice(
            "New folder…",
            "",
            Pick(Picker::NewSessionFolder(Some(id.into()))),
        ));
        rows
    }

    pub(super) fn save_session_folder(
        &mut self,
        mode: Picker,
        name: &str,
    ) -> Result<(), &'static str> {
        let (old, session) = match &mode {
            Picker::RenameSessionFolder(old) => (Some(old.as_str()), None),
            Picker::NewSessionFolder(id) => (None, id.as_deref()),
            _ => unreachable!(),
        };
        self.settings.name_session_folder(old, name)?;
        if let Some(id) = session {
            self.settings.move_session(id, Some(name));
        } else if old.is_none() {
            if self.zoom != Some(ui::layout::Area::Sidebar) {
                self.zoom = None;
            }
            self.panel = Panel::Agents;
            self.sessions.show_archived = false;
        }
        self.status.clear();
        self.persist();
        Ok(())
    }
}
