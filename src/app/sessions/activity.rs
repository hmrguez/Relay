use super::*;
use project::SessionResult;
use terminal::{Activity, AgentEvent};
use ui::layout::Area;

impl Ide {
    // A selected row can remain selected while its terminal is hidden.
    fn visible_chat(&self) -> Option<&str> {
        if self.overlay_active() {
            return None;
        }
        match (&self.page, self.zoom) {
            (Page::Agent(id), None | Some(Area::Workspace)) => Some(id),
            (_, None | Some(Area::Session)) if self.split_visible() => {
                self.sessions.last_agent.as_deref()
            }
            _ => None,
        }
    }

    pub(in crate::app) fn mark_viewed(&mut self, cx: &mut Cx) {
        let Some(id) = self.visible_chat() else {
            return;
        };
        if self.settings.results.get(id).is_some_and(|r| r.unread)
            && self.terminal(id).is_some_and(|t| t.read(cx).at_bottom())
        {
            let id = id.to_owned();
            self.sessions.unread.take();
            self.settings.results.get_mut(&id).unwrap().unread = false;
            self.persist();
            cx.notify();
        }
    }

    pub(super) fn agent_event(
        &mut self,
        term: &Entity<Terminal>,
        event: &AgentEvent,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        // Find by entity, since a pending Codex chat changes IDs when indexed.
        let Some(chat) = self
            .sessions
            .chats
            .iter_mut()
            .find(|c| c.terminal.as_ref() == Some(term))
        else {
            return;
        };
        match event {
            AgentEvent::Thread(prefix) => {
                if chat.pending && chat.thread_prefix.is_none() {
                    chat.thread_prefix = Some(prefix.clone());
                    self.scan_chats(cx);
                }
            }
            AgentEvent::Status(status) => {
                self.sessions.unread.take();
                chat.activity = *status;
                let id = chat.info.id.clone();
                let pending = chat.pending;
                match status {
                    Activity::Working => {
                        if self.settings.results.remove(&id).is_some() {
                            self.persist();
                        }
                    }
                    Activity::Done | Activity::Error => {
                        let viewed = w.is_window_active()
                            && self.visible_chat() == Some(&id)
                            && term.read(cx).at_bottom();
                        self.settings.results.insert(
                            id,
                            SessionResult {
                                unread: !viewed,
                                failed: *status == Activity::Error,
                            },
                        );
                        self.persist();
                        if pending {
                            self.scan_chats(cx);
                        }
                    }
                    _ => {}
                }
                cx.notify();
            }
        }
    }
}
