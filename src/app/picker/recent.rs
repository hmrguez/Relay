use super::*;

impl Ide {
    pub(super) fn session_choice(&self, info: &Session, show_agent: bool) -> Choice {
        (
            self.session_title(&info.id, Some(&info.title)),
            if show_agent {
                info.agent.label().into()
            } else {
                String::new()
            },
            IdeCommand::Sessions(SessionAction::Open(info.id.clone())),
        )
    }

    fn database_hint(&self, target: &DatabaseTarget) -> Option<String> {
        match target {
            DatabaseTarget::Sqlite(path) => {
                let mut label = name(path);
                if self
                    .settings
                    .databases
                    .iter()
                    .any(|other| other != path && other.file_name() == path.file_name())
                    && let Some(parent) = path.parent()
                {
                    label.push_str(&format!(" · {}", parent.display()));
                }
                Some(label)
            }
            DatabaseTarget::Postgres(index) => {
                let source = self.settings.sources.get(*index)?;
                Some(format!("{} · {}", source.name, source.database))
            }
        }
    }

    pub(super) fn recent_choices(
        &self,
        prefs: &Preferences,
        file: impl Fn(&PathBuf) -> Choice,
    ) -> Vec<Choice> {
        // Only this window's navigation history orders files, sessions and tables together.
        // Interleave older entries in their respective list order.
        let mut files = HashMap::new();
        let mut sessions = HashMap::new();
        if self.split_visible()
            && let Some(id) = &self.sessions.last_agent
        {
            sessions.insert(id, 0);
        }
        let pages = std::iter::once(&self.page).chain(self.history.iter().rev().map(|(p, _)| p));
        for (i, page) in pages.enumerate() {
            match page {
                Page::File(path) => {
                    files.entry(path).or_insert(i);
                }
                Page::Agent(id) => {
                    sessions.entry(id).or_insert(i);
                }
                _ => {}
            }
        }
        let older = self.history.len() + 1;
        let paths = self.settings.recent.iter().enumerate().map(|(i, path)| {
            let rank = files.get(path).copied().unwrap_or(older + 3 * i);
            (rank, file(path))
        });
        let chats = self
            .sessions
            .history(prefs)
            .filter(|(_, chat)| !self.settings.archived.contains(&chat.info.id))
            .enumerate()
            .map(|(i, (_, chat))| {
                let rank = sessions
                    .get(&chat.info.id)
                    .copied()
                    .unwrap_or(older + 3 * i + 1);
                (rank, self.session_choice(&chat.info, true))
            });
        let tables = self
            .settings
            .recent_tables
            .iter()
            .enumerate()
            .filter_map(|(i, table)| {
                let hint = self.database_hint(&table.target)?;
                let relation = &table.relation;
                let title = match &relation.schema {
                    Some(schema) => format!("{schema}.{}", relation.name),
                    None => relation.name.clone(),
                };
                let rank = table
                    .history_index
                    .and_then(|index| self.history.len().checked_sub(index))
                    .unwrap_or(older + 3 * i + 2);
                let action = DatabaseAction::OpenTable(table.target.clone(), relation.clone());
                Some((rank, (title, hint, IdeCommand::Sql(action))))
            });
        let mut rows: Vec<_> = paths.chain(chats).chain(tables).collect();
        rows.sort_by_key(|(rank, _)| *rank);
        rows.into_iter().map(|(_, row)| row).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Agent, DatabaseTarget, EditorAction, Ide, IdeCommand, Page, Picker, Preferences, Relation,
        RelationKind, Session, SessionAction,
    };
    use crate::app::sessions::Chat;
    use gpui::{AppContext, TestAppContext};

    #[gpui::test]
    fn cmd_e_searches_recent_files_sessions_and_tables(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            let mut prefs = Preferences::default();
            prefs.only_agent = Some(Agent::Codex);
            prefs.reduce_motion = true;
            cx.set_global(prefs);
        });
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("notes.md");
        let mut entity = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let ide = cx.new(|cx| {
                let mut v = Ide::new(root.path().to_owned(), w, cx);
                v.load_id += 1;
                v.ready = true;
                v.settings.recent = vec![path.clone(), root.path().join("other.md")];
                for id in ["pending", "archived", "disabled", "older", "thread"] {
                    let info = Session {
                        id: id.into(),
                        agent: if id == "disabled" {
                            Agent::Claude
                        } else {
                            Agent::Codex
                        },
                        title: id.into(),
                        time: 1,
                        created: 1,
                        log: None,
                    };
                    v.sessions.chats.push(Chat::new(info, id == "pending"));
                }
                v.settings.archived.insert("archived".into());
                v.settings
                    .names
                    .insert("thread".into(), "Review notes".into());
                v.history.push((Page::Agent("thread".into()), None));
                v.history.push((Page::File(path.clone()), None));
                let db = root.path().join("project.db");
                v.settings.databases.push(db.clone());
                v.settings.remember_table(
                    DatabaseTarget::Sqlite(db),
                    &Relation {
                        name: "items".into(),
                        schema: None,
                        kind: RelationKind::Table,
                    },
                    v.history.len(),
                );
                v.history.push((Page::DataSource, None));
                v.history.push((Page::Agent("thread".into()), None));
                v
            });
            entity = Some(ide.clone());
            gpui_component::Root::new(ide, w, cx)
        });
        let ide = entity.unwrap();
        cx.run_until_parked();
        cx.simulate_keystrokes("cmd-e");
        cx.update(|_, cx| {
            let v = ide.read(cx);
            assert!(v.picker.mode == Some(Picker::Recent));
            let rows = v.choices(cx);
            assert_eq!(
                rows.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(),
                ["Review notes", "items", "notes.md", "older", "other.md"]
            );
            assert_eq!(rows[0].1, "Codex");
        });
        cx.simulate_input("NTS");
        cx.update(|_, cx| {
            let rows = ide.read(cx).choices(cx);
            assert_eq!(rows.len(), 2);
            assert!(rows[0].2 == IdeCommand::Sessions(SessionAction::Open("thread".into())));
            assert!(rows[1].2 == IdeCommand::Editor(EditorAction::Open(path, None)));
        });
    }
}

#[cfg(test)]
mod table_tests;
