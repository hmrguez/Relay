mod live;
use super::*;
use editor::markdown::{Block, Document};
use live::Live;
use project::{LogCursor, MAX_MESSAGES};

pub(in crate::app) struct Turn {
    pub(in crate::app) message: project::Message,
    pub(in crate::app) blocks: Vec<Block>,
    pub(in crate::app) start: usize,
}

impl From<project::Message> for Turn {
    fn from(message: project::Message) -> Self {
        let blocks = Document::message(&message.text);
        Self {
            message,
            blocks,
            start: 0,
        }
    }
}

impl Turn {
    pub(in crate::app) fn rows(&self) -> usize {
        // Keep prompts and short answers together for compact bubble layout.
        if self.message.user || self.blocks.len() <= 8 {
            1
        } else {
            self.blocks.len()
        }
    }
}

#[derive(Default)]
pub(in crate::app) struct Transcript {
    pub(in crate::app) selection: Rc<ui::markdown::Selection>,
    pub(in crate::app) terminal_only: bool,
    pub(in crate::app) messages: Vec<Turn>,
    pub(in crate::app) live: Option<Live>,
    pending: Option<(Arc<str>, Task<()>)>,
    finished: Option<Instant>,
    logged_frame: Option<Arc<str>>,
    pub(in crate::app) list: Option<ListState>,
    cursor: LogCursor,
    path: Option<PathBuf>,
    loading: bool,
}

impl Transcript {
    pub(in crate::app) fn saved_rows(&self) -> usize {
        self.messages.last().map_or(0, |t| t.start + t.rows())
    }

    pub(in crate::app) fn saved_at(&self, row: usize) -> Option<(usize, &Turn)> {
        let i = self.messages.partition_point(|t| t.start + t.rows() <= row);
        Some((i, self.messages.get(i)?))
    }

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
        self.pending = None;
        if let Some(live) = self.live.take() {
            self.selection.invalidate_from(self.messages.len(), 0);
            let i = self.saved_rows();
            self.list().splice(i..i + live.blocks.len(), 0);
        }
    }

    pub(super) fn status(&mut self, status: terminal::Activity) {
        use terminal::Activity::*;
        match status {
            // The final screen and the log can arrive in either order.
            Done | Idle if self.live.is_some() || self.pending.is_some() => {
                self.finished.get_or_insert_with(Instant::now);
            }
            Working if self.finished.is_none() => {}
            _ => self.clear_live(),
        }
    }

    fn append(&mut self, mut messages: Vec<Turn>, reset: bool) {
        let list = self.list();
        let mut top = list.logical_scroll_top();
        let reading_live = (self.saved_rows()..list.item_count()).contains(&top.item_ix);
        let mut anchor = None;
        if let Some(last) = messages.last() {
            if last.message.user {
                self.logged_frame = None;
            } else {
                if reading_live {
                    anchor = Some(top.item_ix - self.saved_rows());
                }
                let frame = self.latest().cloned();
                self.clear_live();
                self.logged_frame = frame;
            }
        }
        if reset || self.messages.len() + messages.len() > MAX_MESSAGES {
            self.selection.invalidate_from(0, 0);
        } else if self.live.is_some() && !messages.is_empty() {
            self.selection.invalidate_from(self.messages.len(), 0);
        }
        if reset {
            self.messages.clear();
            list.reset(self.live.as_ref().map_or(0, |t| t.blocks.len()));
        }
        let count = self.saved_rows();
        let mut end = count;
        for turn in &mut messages {
            turn.start = end;
            end += turn.rows();
        }
        list.splice(count..count, end - count);
        self.messages.extend(messages);
        let excess = self.messages.len().saturating_sub(MAX_MESSAGES);
        if excess > 0 {
            let removed = self.messages[excess].start;
            self.messages.drain(..excess);
            for turn in &mut self.messages {
                turn.start -= removed;
            }
            list.splice(0..removed, 0);
        }
        if let Some(block) = anchor
            && let Some(last) = self.messages.last()
        {
            top.item_ix = last.start + block.min(last.rows() - 1);
            list.scroll_to(top);
        }
    }

    pub(in crate::app) fn at_bottom(&self) -> bool {
        self.terminal_only
            || self
                .list
                .as_ref()
                .is_none_or(|l| l.logical_scroll_top().item_ix == l.item_count())
    }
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
            (chat.pending && chat.info.agent == Agent::Claude && chat.running(cx))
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
