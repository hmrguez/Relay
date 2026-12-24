use super::*;
use project::SessionResult;
use terminal::{Activity, AgentEvent};
use ui::layout::Area;

#[cfg(test)]
use super::tests::play_completion_sound;

#[cfg(not(test))]
fn play_completion_sound() {
    #[cfg(target_os = "macos")]
    unsafe {
        unsafe extern "C" {
            fn relay_play_completion_sound();
        }
        // GPUI delivers session events on the AppKit main thread.
        relay_play_completion_sound();
    }
}

impl Ide {
    // A selected row can remain selected while its terminal is hidden.
    pub(in crate::app) fn visible_chat(&self) -> Option<&str> {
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

    fn latest_visible(&self, id: &str, cx: &Cx) -> bool {
        self.sessions
            .chats
            .iter()
            .find(|c| c.info.id == id)
            .is_some_and(|c| {
                c.terminal.as_ref().is_some_and(|t| t.read(cx).at_bottom())
                    && (!c.has_transcript(cx) || c.transcript.at_bottom())
            })
    }

    pub(in crate::app) fn mark_viewed(&mut self, cx: &mut Cx) {
        let Some(id) = self.visible_chat() else {
            return;
        };
        if self.settings.results.get(id).is_some_and(|r| r.unread) && self.latest_visible(id, cx) {
            let id = id.to_owned();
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
        let Some(index) = self
            .sessions
            .chats
            .iter()
            .position(|c| c.terminal.as_ref() == Some(term))
        else {
            return;
        };
        let preview = cx.global::<Preferences>().behavior.agent_markdown
            && self.visible_chat() == Some(&self.sessions.chats[index].info.id);
        let chat = &mut self.sessions.chats[index];
        let enabled = cx.global::<Preferences>().agent_enabled(chat.info.agent);
        match event {
            AgentEvent::Output => {
                if term.read(cx).ended() {
                    chat.transcript.clear_live();
                } else if preview
                    && !chat.transcript.terminal_only
                    && chat.activity == Activity::Working
                {
                    chat.transcript.preview(term, chat.info.agent, cx);
                }
            }
            AgentEvent::Thread(prefix) => {
                if chat.pending && chat.thread_prefix.is_none() {
                    chat.thread_prefix = Some(prefix.clone());
                    chat.watch_registration();
                    if enabled {
                        self.scan_chats(cx);
                    }
                }
            }
            AgentEvent::Status(status) => {
                if matches!(status, Activity::Working | Activity::Done | Activity::Error) {
                    chat.watch_registration();
                }
                chat.activity = *status;
                chat.transcript.status(*status);
                if let Some(draft) = &mut chat.composer {
                    draft.status(*status);
                }
                let id = chat.info.id.clone();
                let pending = chat.pending;
                match status {
                    Activity::Working => {
                        if self.settings.results.remove(&id).is_some() {
                            self.persist();
                        }
                    }
                    Activity::Done | Activity::Error => {
                        if chat.info.agent == Agent::Claude {
                            self.sessions.usage.turn_finished();
                        }
                        let viewed = w.is_window_active()
                            && self.visible_chat() == Some(&id)
                            && self.latest_visible(&id, cx);
                        let result = SessionResult {
                            unread: !viewed,
                            failed: *status == Activity::Error,
                        };
                        // Working clears the previous result, so repeating a
                        // completion report cannot play a second sound.
                        let previous = self.settings.results.insert(id, result);
                        if enabled
                            && result.unread
                            && previous.is_none()
                            && cx.global::<Preferences>().behavior.completion_sound
                        {
                            play_completion_sound();
                        }
                        self.persist();
                        if enabled && pending {
                            self.scan_chats(cx);
                        }
                        if preview {
                            self.refresh_transcript(cx);
                        }
                    }
                    _ => {}
                }
                cx.notify();
            }
        }
    }
}
