use super::*;
use editor::markdown::{Block, Document};
use project::{LogCursor, MAX_MESSAGES};

pub(in crate::app) struct Turn {
    pub(in crate::app) message: project::Message,
    pub(in crate::app) blocks: Vec<Block>,
}

impl From<project::Message> for Turn {
    fn from(message: project::Message) -> Self {
        let blocks = Document::message(&message.text);
        Self { message, blocks }
    }
}

#[derive(Default)]
pub(in crate::app) struct Transcript {
    pub(in crate::app) terminal_only: bool,
    pub(in crate::app) messages: Vec<Turn>,
    pub(in crate::app) live: Option<Turn>,
    finished: Option<Instant>,
    logged_frame: Option<Arc<str>>,
    pub(in crate::app) list: Option<ListState>,
    cursor: LogCursor,
    path: Option<PathBuf>,
    loading: bool,
}

impl Transcript {
    pub(in crate::app) fn model(&self) -> Option<&str> {
        self.cursor.model.as_deref()
    }

    fn list(&mut self) -> ListState {
        self.list
            .get_or_insert_with(|| ListState::new(0, ListAlignment::Bottom, px(250.)))
            .clone()
    }

    pub(in crate::app) fn clear_live(&mut self) {
        self.finished = None;
        self.logged_frame = None;
        if self.live.take().is_some() {
            let i = self.messages.len();
            self.list().splice(i..i + 1, 0);
        }
    }

    pub(super) fn status(&mut self, status: terminal::Activity) {
        use terminal::Activity::*;
        match status {
            // The final screen and the log can arrive in either order.
            Done | Idle if self.live.is_some() => {
                self.finished.get_or_insert_with(Instant::now);
            }
            Working if self.finished.is_none() => {}
            _ => self.clear_live(),
        }
    }

    pub(super) fn preview(&mut self, term: &Entity<Terminal>, agent: Agent, cx: &mut Cx) {
        let previous = self.live.as_ref().map(|t| t.message.text.as_ref());
        let Some(text) = term.read(cx).live_reply(agent, previous) else {
            return;
        };
        if text.len() > 32 * 1024
            || previous == Some(&text)
            || self.logged_frame.as_deref() == Some(&text)
        {
            return;
        }
        // The CLI can keep repainting a saved message during tool use.
        // Formatting and line breaks may differ from the original Markdown.
        if let Some(last) = self.messages.last()
            && !last.message.user
            && same_reply(&last.message.text, &text)
        {
            return;
        }
        let i = self.messages.len();
        let list = self.list();
        let top = list.logical_scroll_top();
        let replace = self.live.is_some();
        self.live = Some(
            project::Message {
                offset: u64::MAX,
                user: false,
                text: text.into(),
            }
            .into(),
        );
        list.splice(i..i + usize::from(replace), 1);
        if replace && top.item_ix == i {
            list.scroll_to(top);
        }
        cx.notify();
    }

    fn append(&mut self, messages: Vec<Turn>, reset: bool) {
        let list = self.list();
        if let Some(last) = messages.last() {
            if last.message.user {
                self.logged_frame = None;
            } else {
                let frame = self.live.as_ref().map(|t| t.message.text.clone());
                self.clear_live();
                self.logged_frame = frame;
            }
        }
        if reset {
            self.messages.clear();
            list.reset(usize::from(self.live.is_some()));
        }
        let count = self.messages.len();
        list.splice(count..count, messages.len());
        self.messages.extend(messages);
        let excess = self.messages.len().saturating_sub(MAX_MESSAGES);
        if excess > 0 {
            self.messages.drain(..excess);
            list.splice(0..excess, 0);
        }
    }

    pub(super) fn at_bottom(&self) -> bool {
        self.terminal_only
            || self
                .list
                .as_ref()
                .is_none_or(|l| l.logical_scroll_top().item_ix == l.item_count())
    }
}

fn same_reply(source: &str, screen: &str) -> bool {
    let visible = |c: &char| c.is_alphanumeric();
    let mut saved = source.chars().filter(visible);
    let mut painted = screen.chars().filter(visible).peekable();
    painted.peek().is_some() && painted.all(|c| saved.next() == Some(c))
}

impl Chat {
    pub(in crate::app) fn has_transcript(&self, cx: &App) -> bool {
        cx.global::<Preferences>().behavior.agent_markdown
            && (self.composer.is_some()
                || !matches!(
                    self.activity,
                    terminal::Activity::Blocked | terminal::Activity::Error
                ) && (self.transcript.live.is_some()
                    || self.transcript.messages.iter().any(|m| !m.message.user)))
    }
}

impl Ide {
    pub(in crate::app) fn refresh_transcript(&mut self, cx: &mut Cx) {
        if !cx.global::<Preferences>().behavior.agent_markdown {
            return;
        }
        let Some(id) = self.visible_chat().map(str::to_owned) else {
            return;
        };
        let Some(chat) = self.sessions.chats.iter_mut().find(|c| c.info.id == id) else {
            return;
        };
        if chat
            .transcript
            .finished
            .is_some_and(|t| t.elapsed() >= Duration::from_secs(2))
        {
            chat.transcript.clear_live();
            cx.notify();
        }
        let Some(path) = chat.info.log.clone().or_else(|| {
            (chat.pending && chat.info.agent == Agent::Claude)
                .then(|| project::claude_dir(&self.root).join(format!("{id}.jsonl")))
        }) else {
            return;
        };
        let agent = chat.info.agent;
        let view = &mut chat.transcript;
        if view.loading || view.terminal_only {
            return;
        }
        if view.path.as_ref().is_some_and(|p| p != &path) {
            *view = Transcript::default();
        }
        view.path = Some(path.clone());
        view.loading = true;
        let cursor = view.cursor.clone();
        let project = self.load_id;
        let read = cx.background_executor().spawn(async move {
            cursor.read(&path, agent).map(|(cursor, reset, messages)| {
                let turns: Vec<_> = messages.into_iter().map(Turn::from).collect();
                (cursor, reset, turns)
            })
        });
        cx.spawn(async move |weak, cx| {
            let result = read.await;
            let _ = weak.update(cx, |v, cx| {
                if v.load_id != project {
                    return;
                }
                let Some(chat) = v
                    .sessions
                    .chats
                    .iter_mut()
                    .find(|c| c.info.id == id && c.info.agent == agent)
                else {
                    return;
                };
                let view = &mut chat.transcript;
                view.loading = false;
                match result {
                    Ok((cursor, reset, messages)) => {
                        let model_changed = cursor.model != view.cursor.model;
                        view.cursor = cursor;
                        if reset || !messages.is_empty() {
                            view.append(messages, reset);
                            cx.notify();
                        } else if model_changed {
                            cx.notify();
                        }
                    }
                    Err(_) if !view.messages.is_empty() => {
                        *view = Default::default();
                        cx.notify();
                    }
                    _ => {}
                }
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests;
