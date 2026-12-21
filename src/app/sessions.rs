mod activity;
use super::*;
#[derive(Default)]
pub(super) struct Sessions {
    pub(super) chats: Vec<Chat>,
    rows: std::cell::OnceCell<[Vec<usize>; 2]>,
    unread: std::cell::OnceCell<bool>,
    pub(super) last_agent: Option<String>,
    pub(super) show_archived: bool,
    pub(super) split: bool,
}
impl Sessions {
    pub(super) fn invalidate(&mut self) {
        self.rows.take();
        self.unread.take();
    }

    pub(super) fn history(&self) -> impl Iterator<Item = (usize, &Chat)> {
        self.chats
            .iter()
            .enumerate()
            .filter(|(_, chat)| !chat.pending)
    }

    pub(super) fn visible_rows(&self, settings: &Settings) -> &[usize] {
        let rows = self.rows.get_or_init(|| {
            let mut rows = [vec![], vec![]];
            for (i, chat) in self.history() {
                rows[settings.archived.contains(&chat.info.id) as usize].push(i);
            }
            rows
        });
        &rows[self.show_archived as usize]
    }

    pub(super) fn has_unread(&self, settings: &Settings) -> bool {
        *self.unread.get_or_init(|| {
            self.history()
                .any(|(_, c)| settings.results.get(&c.info.id).is_some_and(|r| r.unread))
        })
    }
}

pub(super) struct Chat {
    pub(super) info: Session,
    pub(super) terminal: Option<Entity<Terminal>>,
    pub(super) pending: bool,
    pub(super) activity: terminal::Activity,
    pub(super) thread_prefix: Option<String>,
}
impl Chat {
    pub(super) fn new(info: Session, pending: bool) -> Self {
        Self {
            info,
            pending,
            terminal: None,
            activity: Default::default(),
            thread_prefix: None,
        }
    }
}
impl Ide {
    pub(super) fn scan_chats(&mut self, cx: &mut Cx) {
        let root = self.root.clone();
        let id = self.load_id;
        let task = cx
            .background_executor()
            .spawn(async move { project::sessions(&root) });
        cx.spawn(async move |weak, cx| {
            let list = task.await;
            let _ = weak.update(cx, |v, cx| {
                if id != v.load_id {
                    return;
                }
                v.bind_threads(&list);
                let mut by_id: HashMap<_, _> = v
                    .sessions
                    .chats
                    .iter()
                    .enumerate()
                    .map(|(i, c)| (c.info.id.clone(), i))
                    .collect();
                for entry in list {
                    if let Some(&i) = by_id.get(&entry.id) {
                        let chat = &mut v.sessions.chats[i];
                        chat.info = entry;
                        chat.pending = false;
                    } else {
                        by_id.insert(entry.id.clone(), v.sessions.chats.len());
                        v.sessions.chats.push(Chat::new(entry, false))
                    }
                }
                v.sort_chats();
                if v.picker.mode == Some(Picker::Sessions) {
                    v.picker.cached.take();
                }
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
            self.persist();
        }
    }
    pub(super) fn sort_chats(&mut self) {
        self.sessions.invalidate();
        self.sessions.chats.sort_by_key(|c| {
            (
                !self.settings.pins.contains(&c.info.id),
                std::cmp::Reverse(c.info.time),
            )
        })
    }
    pub(super) fn chat_title(&self, chat: &Chat) -> String {
        let title = self
            .settings
            .names
            .get(&chat.info.id)
            .unwrap_or(&chat.info.title);
        if title.is_empty() {
            "New Session".into()
        } else {
            title.clone()
        }
    }

    pub(super) fn title(&self, id: &str) -> String {
        self.sessions
            .chats
            .iter()
            .find(|c| c.info.id == id)
            .map(|chat| self.chat_title(chat))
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
        if chat.terminal.as_ref().is_none_or(|t| t.read(cx).ended()) {
            if chat.pending {
                chat.info.created = utils::now();
            }
            match Terminal::spawn_agent(&self.root, chat.info.agent, &id, !chat.pending, cx) {
                Ok(term) => {
                    cx.subscribe_in(&term, w, Self::agent_event).detach();
                    cx.subscribe(&term, |_, _, _: &terminal::Exited, cx| cx.notify())
                        .detach();
                    chat.activity = Default::default();
                    chat.thread_prefix = None;
                    chat.terminal = Some(term);
                }
                Err(e) => {
                    self.status = format!("{} · {e}", chat.info.agent.label());
                    return;
                }
            }
        }
        self.settings.agent = chat.info.agent;
        self.sessions.last_agent = Some(id.clone());
        if !(self.split_visible() && self.page == Page::Review) {
            self.panel = Panel::Agents;
        }
        if self.split_visible() {
            w.focus(&self.terminal(&id).unwrap().read(cx).focus)
        } else {
            self.visit(Page::Agent(id), cx);
            self.focus_page(w, cx)
        }
        self.persist()
    }
}

#[cfg(test)]
mod tests;
