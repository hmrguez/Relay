mod activity;
mod attachments;
mod composer;
mod controls;
mod history;
pub(super) use composer::Composer;
pub(super) use controls::ClaudePanel;
mod transcript;
mod usage;
use super::*;
#[derive(Default)]
pub(super) struct Sessions {
    history_dirty: bool,
    pub(super) usage: usage::Usage,
    pub(super) chats: Vec<Chat>,
    pub(super) last_agent: Option<String>,
    pub(super) show_archived: bool,
    pub(super) split: bool,
}
impl Sessions {
    pub(super) fn history<'a>(
        &'a self,
        prefs: &'a Preferences,
    ) -> impl Iterator<Item = (usize, &'a Chat)> {
        self.chats
            .iter()
            .enumerate()
            .filter(|(_, chat)| !chat.pending && prefs.agent_enabled(chat.info.agent))
    }

    pub(super) fn visible_rows(&self, settings: &Settings, prefs: &Preferences) -> Vec<usize> {
        self.history(prefs)
            .filter(|(_, chat)| settings.archived.contains(&chat.info.id) == self.show_archived)
            .map(|(i, _)| i)
            .collect()
    }

    pub(super) fn has_unread(&self, settings: &Settings, prefs: &Preferences) -> bool {
        self.history(prefs)
            .any(|(_, c)| settings.results.get(&c.info.id).is_some_and(|r| r.unread))
    }
}
pub(super) struct Chat {
    pub(super) info: Session,
    pub(super) terminal: Option<Entity<Terminal>>,
    pub(super) pending: bool,
    pub(super) composer: Option<Composer>,
    pub(super) activity: terminal::Activity,
    pub(super) transcript: transcript::Transcript,
    pub(super) thread_prefix: Option<String>,
}
impl Chat {
    pub(super) fn new(info: Session, pending: bool) -> Self {
        Self {
            info,
            pending,
            terminal: None,
            composer: None,
            activity: Default::default(),
            transcript: Default::default(),
            thread_prefix: None,
        }
    }
}
impl Ide {
    pub(super) fn scan_chats(&mut self, cx: &mut Cx) {
        let root = self.root.clone();
        let id = self.load_id;
        let only = cx.global::<Preferences>().only_agent;
        let task = cx
            .background_executor()
            .spawn(async move { project::sessions(&root, only) });
        cx.spawn(async move |weak, cx| {
            let list = task.await;
            let _ = weak.update(cx, |v, cx| {
                if id != v.load_id || only != cx.global::<Preferences>().only_agent {
                    return;
                }
                v.bind_threads(&list);
                v.sessions.merge(list);
                if v.sessions.history_dirty
                    && let Err(e) = v.sessions.save_history(&utils::config(), &v.root)
                {
                    v.status = format!("Could not save session history · {e}");
                }
                v.sort_chats();
                v.refresh_transcript(cx);
                cx.notify()
            });
        })
        .detach();
    }

    fn bind_threads(&mut self, list: &[Session]) {
        let mut changed = false;
        let chats = &mut self.sessions.chats;
        for i in (0..chats.len()).rev() {
            let chat = &chats[i];
            let Some(prefix) = chat.thread_prefix.as_deref() else {
                continue;
            };
            let mut matching = list.iter().filter(|s| {
                s.agent == Agent::Codex
                    && s.created >= chat.info.created
                    && s.id.starts_with(prefix)
            });
            let (Some(entry), None) = (matching.next(), matching.next()) else {
                continue;
            };
            // The index can be scanned before the title arrives. Keep the
            // live terminal and discard only a duplicate history-only row.
            let duplicate = chats.iter().position(|c| c.info.id == entry.id);
            if duplicate.is_some_and(|j| chats[j].terminal.is_some()) {
                continue;
            }
            let chat = &mut chats[i];
            let old = chat.info.id.clone();
            let new = entry.id.clone();
            if let Some(title) = self.settings.names.remove(&old) {
                self.settings.names.insert(new.clone(), title);
            }
            if let Some(result) = self.settings.results.remove(&old) {
                self.settings.results.insert(new.clone(), result);
            }
            if self.settings.pins.remove(&old) {
                self.settings.pins.insert(new.clone());
            }
            if self.settings.archived.remove(&old) {
                self.settings.archived.insert(new.clone());
            }
            if self.sessions.last_agent.as_ref() == Some(&old) {
                self.sessions.last_agent = Some(new.clone())
            }
            for page in std::iter::once(&mut self.page).chain(
                self.history
                    .iter_mut()
                    .chain(self.forward.iter_mut())
                    .map(|x| &mut x.0),
            ) {
                if let Page::Agent(id) = page
                    && *id == old
                {
                    *id = new.clone()
                }
            }

            chat.info = entry.clone();
            chat.pending = false;
            chat.thread_prefix = None;
            if let Some(j) = duplicate {
                chats.swap_remove(j);
            }
            changed = true;
        }
        if changed {
            self.sessions.history_dirty = true;
            self.persist();
        }
    }
    pub(super) fn sort_chats(&mut self) {
        self.sessions.chats.sort_by_key(|c| {
            (
                !self.settings.pins.contains(&c.info.id),
                std::cmp::Reverse(c.info.time),
            )
        })
    }
    pub(super) fn title(&self, id: &str) -> String {
        let info = self.sessions.chats.iter().find(|c| c.info.id == id);
        self.session_title(id, info.map(|c| &c.info.title))
    }
    pub(super) fn session_title(&self, id: &str, fallback: Option<&String>) -> String {
        self.settings
            .names
            .get(id)
            .or(fallback)
            .cloned()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "New Session".into())
    }
    pub(super) fn split_visible(&self) -> bool {
        self.sessions.split
            && self.sessions.last_agent.is_some()
            && matches!(self.page, Page::File(_) | Page::Review)
    }
    pub(super) fn terminal(&self, id: &str) -> Option<&Entity<Terminal>> {
        self.sessions
            .chats
            .iter()
            .find(|c| c.info.id == id)?
            .terminal
            .as_ref()
    }
    pub(super) fn session(&mut self, id: String, w: &mut Window, cx: &mut Cx) {
        let Some(chat) = self.sessions.chats.iter_mut().find(|c| c.info.id == id) else {
            return;
        };
        if !cx.global::<Preferences>().agent_enabled(chat.info.agent) {
            return;
        }
        if chat.terminal.as_ref().is_none_or(|t| t.read(cx).ended()) {
            if chat.pending {
                chat.info.created = utils::now();
            }
            let rich = cx.global::<Preferences>().behavior.agent_markdown;
            match Terminal::spawn_agent(&self.root, &chat.info, !chat.pending, rich, cx) {
                Ok(term) => {
                    cx.subscribe_in(&term, w, Self::agent_event).detach();
                    cx.subscribe(&term, |_, _, _: &terminal::Exited, cx| cx.notify())
                        .detach();
                    chat.activity = Default::default();
                    if let Some(draft) = &mut chat.composer {
                        draft.status(chat.activity);
                        draft.open(None);
                        draft.screen = Default::default();
                    }
                    chat.thread_prefix = None;
                    chat.terminal = Some(term);
                }
                Err(e) => {
                    self.status = format!("{} · {e}", chat.info.agent.label());
                    return;
                }
            }
        }
        if chat.info.agent == Agent::Claude && chat.composer.is_none() {
            chat.composer = Some(Composer::new(w, cx));
        }
        self.settings.agent = chat.info.agent;
        self.sessions.last_agent = Some(id.clone());
        if !(self.split_visible() && self.page == Page::Review) {
            self.panel = Panel::Agents;
        }
        if self.split_visible() {
            w.focus(&self.session_focus(&id, cx).unwrap())
        } else {
            self.visit(Page::Agent(id), cx);
            self.focus_page(w, cx)
        }
        self.refresh_transcript(cx);
        self.persist()
    }
}

#[cfg(test)]
mod composer_test;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod transcript_test;
