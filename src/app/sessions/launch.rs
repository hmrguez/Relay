use super::*;

impl Chat {
    pub(super) fn registered(&mut self) {
        self.pending = false;
        self.registration = None;
    }

    pub(in crate::app) fn stop(&mut self) {
        self.transcript.clear_live();
        self.terminal = None;
        self.registration = None;
    }

    pub(super) fn watch_registration(&mut self) {
        if self.pending {
            self.registration = Some(Instant::now());
        }
    }

    pub(super) fn running(&self, cx: &App) -> bool {
        self.terminal.as_ref().is_some_and(|t| !t.read(cx).ended())
    }

    pub(in crate::app) fn registering(&self, cx: &App) -> bool {
        // A CLI can sit at a sign-in prompt indefinitely. Later activity
        // restarts the watch, and opening Sessions always scans history.
        self.registration
            .is_some_and(|start| start.elapsed() < Duration::from_secs(60))
            && self.running(cx)
            && cx.global::<Preferences>().agent_enabled(self.info.agent)
    }

    fn launch(&mut self, root: &Path, w: &mut Window, cx: &mut Cx) -> anyhow::Result<()> {
        let rich = cx.global::<Preferences>().behavior.agent_markdown;
        let created = utils::now();
        let term = Terminal::spawn_agent(root, &self.info, !self.pending, rich, cx)?;
        cx.subscribe_in(&term, w, Ide::agent_event).detach();
        cx.subscribe(&term, |ide, term, _: &terminal::Exited, cx| {
            if let Some(chat) = ide
                .sessions
                .chats
                .iter_mut()
                .find(|c| c.terminal.as_ref() == Some(&term))
            {
                chat.registration = None;
            }
            cx.notify()
        })
        .detach();
        self.activity = Default::default();
        if let Some(draft) = &mut self.composer {
            draft.status(self.activity);
            draft.open(None);
            draft.screen = Default::default();
        }
        if self.pending {
            self.info.created = created;
            self.watch_registration();
        }
        self.thread_prefix = None;
        self.terminal = Some(term);
        Ok(())
    }
}

impl Ide {
    pub(in crate::app) fn new_session(&mut self, agent: Agent, w: &mut Window, cx: &mut Cx) {
        let time = utils::now();
        let mut chat = Chat::new(
            Session {
                id: uuid::Uuid::new_v4().to_string(),
                title: format!("New {} Session", agent.label()),
                agent,
                time,
                created: time,
                log: None,
            },
            true,
        );
        if let Err(e) = chat.launch(&self.root, w, cx) {
            self.show_dialog(
                ui::dialogs::Body::RetrySession(
                    SessionAction::New(agent),
                    format!("{} · {e}", agent.label()),
                ),
                w,
                cx,
            );
            return;
        }
        self.sessions.chats.insert(0, chat);
        self.sessions.show_archived = false;
        self.show_session(0, w, cx);
    }

    pub(in crate::app) fn session(&mut self, id: String, w: &mut Window, cx: &mut Cx) {
        let Some(index) = self.sessions.chats.iter().position(|c| c.info.id == id) else {
            return;
        };
        let chat = &mut self.sessions.chats[index];
        let agent = chat.info.agent;
        if !cx.global::<Preferences>().agent_enabled(agent) {
            return;
        }
        if !chat.running(cx)
            && let Err(e) = chat.launch(&self.root, w, cx)
        {
            self.show_dialog(
                ui::dialogs::Body::RetrySession(
                    SessionAction::Open(id),
                    format!("{} · {e}", agent.label()),
                ),
                w,
                cx,
            );
            return;
        }
        self.show_session(index, w, cx);
    }

    fn show_session(&mut self, index: usize, w: &mut Window, cx: &mut Cx) {
        let chat = &mut self.sessions.chats[index];
        let id = chat.info.id.clone();
        if chat.info.agent == Agent::Claude && chat.composer.is_none() {
            chat.composer = Some(Composer::new(w, cx));
        }
        self.settings.agent = chat.info.agent;
        self.sessions.last_agent = Some(id.clone());
        // A search result can belong to a collapsed folder on either tab.
        if let Some(folder) = self
            .settings
            .session_folders
            .iter_mut()
            .find(|f| f.members.contains(&id))
        {
            folder.collapsed = false;
            self.sessions.show_archived = self.settings.archived.contains(&id);
        }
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
