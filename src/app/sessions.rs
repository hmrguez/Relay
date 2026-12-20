use super::*;
#[derive(Default)]
pub(super) struct Sessions {
    pub(super) chats: Vec<Chat>,
    pub(super) last_agent: Option<String>,
    pub(super) show_archived: bool,
    pub(super) split: bool,
}
pub(super) struct Chat {
    pub(super) info: Session,
    pub(super) terminal: Option<Entity<Terminal>>,
    pub(super) pending: bool,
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
                for entry in list {
                    if let Some(chat) = v.sessions.chats.iter_mut().find(|c| c.info.id == entry.id)
                    {
                        chat.info = entry;
                        chat.pending = false;
                    } else if entry.agent == Agent::Codex
                        && let Some(chat) = v
                            .sessions
                            .chats
                            .iter_mut()
                            .filter(|c| {
                                c.pending
                                    && c.terminal.is_some()
                                    && entry.created.saturating_sub(c.info.created) < 86400
                                    && c.info.agent == Agent::Codex
                                    && c.info.created <= entry.created
                            })
                            .max_by_key(|c| c.info.created)
                    {
                        let old = chat.info.id.clone();
                        let new = entry.id.clone();
                        if let Some(title) = v.settings.names.remove(&old) {
                            v.settings.names.insert(new.clone(), title);
                        }
                        if v.settings.pins.remove(&old) {
                            v.settings.pins.insert(new.clone());
                        }
                        if v.settings.archived.remove(&old) {
                            v.settings.archived.insert(new.clone());
                        }
                        if v.sessions.last_agent.as_ref() == Some(&old) {
                            v.sessions.last_agent = Some(new.clone())
                        }
                        for page in std::iter::once(&mut v.page).chain(
                            v.history
                                .iter_mut()
                                .chain(v.forward.iter_mut())
                                .map(|x| &mut x.0),
                        ) {
                            if *page == Page::Agent(old.clone()) {
                                *page = Page::Agent(new.clone())
                            }
                        }
                        chat.info = entry;
                        chat.pending = false;
                        v.persist()
                    } else {
                        v.sessions.chats.push(Chat {
                            info: entry,
                            terminal: None,
                            pending: false,
                        })
                    }
                }
                v.sort_chats();
                cx.notify()
            });
        })
        .detach();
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
        self.settings
            .names
            .get(id)
            .cloned()
            .or_else(|| {
                self.sessions
                    .chats
                    .iter()
                    .find(|c| c.info.id == id)
                    .map(|c| c.info.title.clone())
            })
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
        if chat.terminal.as_ref().is_none_or(|t| t.read(cx).ended()) {
            let (program, args) = chat.info.agent.command(&id, !chat.pending);
            if chat.pending {
                chat.info.created = utils::now();
            }
            match Terminal::spawn(&self.root, &program, &args, cx) {
                Ok(term) => chat.terminal = Some(term),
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
