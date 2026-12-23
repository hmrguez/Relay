use super::*;
use terminal::{Activity, ClaudeScreen};

pub(in crate::app) struct Composer {
    pub(in crate::app) attachments: attachments::Attachments,
    pub(in crate::app) input: Field,
    pub(in crate::app) screen: ClaudeScreen,
    pub(in crate::app) started: Option<Instant>,
    pub(in crate::app) panel: Option<ClaudePanel>,
    entered_menu: bool,
    waiting: bool,
    elapsed: u64,
}

impl Composer {
    pub(super) fn new(w: &mut Window, cx: &mut Cx) -> Self {
        let input = cx.new(|cx| {
            InputState::new(w, cx)
                .auto_grow(2, 7)
                .soft_wrap(true)
                .placeholder("Ask Claude…")
        });
        cx.subscribe(&input, |_, _, _: &InputEvent, cx| cx.notify())
            .detach();
        Self {
            input,
            attachments: Default::default(),
            screen: Default::default(),
            started: None,
            panel: None,
            entered_menu: false,
            waiting: false,
            elapsed: 0,
        }
    }

    pub(super) fn open(&mut self, panel: Option<ClaudePanel>) {
        self.panel = panel;
        self.entered_menu = false;
    }

    pub(super) fn status(&mut self, status: Activity) {
        self.waiting = false;
        match status {
            Activity::Working => {
                self.started.get_or_insert_with(Instant::now);
            }
            _ => self.started = None,
        }
    }
}

impl Chat {
    pub(in crate::app) fn draft(&self, cx: &App) -> Option<&Composer> {
        (cx.global::<Preferences>().behavior.agent_markdown
            && !self.transcript.terminal_only
            && self.terminal.as_ref().is_some_and(|t| !t.read(cx).ended()))
        .then_some(self.composer.as_ref())
        .flatten()
    }
    pub(in crate::app) fn busy(&self) -> bool {
        if self.activity == Activity::Blocked {
            return false;
        }
        self.activity == Activity::Working
            || self
                .composer
                .as_ref()
                .is_some_and(|d| d.started.is_some() || d.screen.progress.is_some())
    }
}

impl Ide {
    pub(in crate::app) fn session_focus(&self, id: &str, cx: &App) -> Option<FocusHandle> {
        let chat = self.sessions.chats.iter().find(|c| c.info.id == id)?;
        if let Some(draft) = chat.draft(cx)
            && draft.panel.is_none()
        {
            return Some(draft.input.focus_handle(cx));
        }
        Some(chat.terminal.as_ref()?.read(cx).focus.clone())
    }

    pub(in crate::app) fn refresh_claude(&mut self, w: &mut Window, cx: &mut Cx) {
        let Some(id) = self.visible_chat().map(str::to_owned) else {
            return;
        };
        let Some(chat) = self.sessions.chats.iter_mut().find(|c| c.info.id == id) else {
            return;
        };
        if chat.draft(cx).is_none() {
            return;
        }
        let draft = chat.composer.as_mut().unwrap();
        let term = chat.terminal.as_ref().unwrap().read(cx);
        let terminal_focused = term.focus.is_focused(w);
        let mut screen = term.claude_screen();
        if draft.panel == Some(ClaudePanel::Usage) && !screen.ready {
            if let Some(reading) = term.claude_usage() {
                self.sessions.usage.observe(reading, cx);
            }
        } else if draft.panel.is_none()
            && screen.ready
            && screen.progress.is_none()
            && draft.started.is_none()
            && !matches!(chat.activity, Activity::Working | Activity::Blocked)
            && w.is_window_active()
        {
            self.sessions.usage.poll(&self.root, cx);
        }
        // Keep the session's choice when the banner scrolls out of view.
        if screen.model.is_none() {
            screen.model.clone_from(&draft.screen.model);
        }
        let elapsed = draft.started.map_or(0, |time| time.elapsed().as_secs());
        if draft.waiting && elapsed >= 3 {
            draft.waiting = false;
            draft.started = None;
        }
        // Claude's menus don't emit an activity transition. Wait for the
        // prompt to leave and return, so an initial idle frame can't close it.
        if draft.panel.and_then(ClaudePanel::command).is_some() && !screen.ready {
            draft.entered_menu = true;
        }
        if (draft.panel == Some(ClaudePanel::Request) && chat.activity != Activity::Blocked)
            || (draft.entered_menu && screen.ready)
        {
            draft.open(None);
            if terminal_focused {
                w.focus(&draft.input.focus_handle(cx));
            }
            cx.notify();
        }
        if draft.screen != screen || elapsed != draft.elapsed {
            draft.elapsed = elapsed;
            draft.screen = screen;
            cx.notify();
        }
    }

    pub(in crate::app) fn composer_key(
        &mut self,
        key: &Keystroke,
        w: &mut Window,
        cx: &mut Cx,
    ) -> bool {
        let Some(id) = self.visible_chat() else {
            return false;
        };
        let Some(chat) = self.sessions.chats.iter().find(|c| c.info.id == id) else {
            return false;
        };
        let Some(draft) = chat.draft(cx) else {
            return false;
        };
        if draft.panel.is_some() || !draft.input.focus_handle(cx).is_focused(w) {
            return false;
        }
        let m = key.modifiers;
        match key.key.as_str() {
            "enter" if !m.control && !(m.shift && m.alt) => {
                if draft
                    .input
                    .update(cx, |f, cx| f.marked_text_range(w, cx).is_some())
                {
                    return false;
                }
                if m.shift || m.alt {
                    draft.input.update(cx, |f, cx| f.replace("\n", w, cx));
                } else {
                    self.send_prompt(w, cx);
                }
            }
            "escape" if chat.busy() => self.interrupt_prompt(cx),
            _ => return false,
        }
        true
    }

    pub(in crate::app) fn send_prompt(&mut self, w: &mut Window, cx: &mut Cx) {
        let Some(id) = self.visible_chat().map(str::to_owned) else {
            return;
        };
        let Some(chat) = self.sessions.chats.iter_mut().find(|c| c.info.id == id) else {
            return;
        };
        if chat.draft(cx).is_none() || chat.busy() || chat.activity == Activity::Blocked {
            return;
        }
        let draft = chat.composer.as_mut().unwrap();
        if draft.panel.is_some() {
            return;
        }
        let text = draft.input.read(cx).value();
        let panel = ClaudePanel::from_prompt(&text);
        if text.trim().is_empty()
            && draft.attachments.files.is_empty()
            && draft.attachments.preparing == 0
        {
            return;
        }
        let term = chat.terminal.as_ref().unwrap();
        let prompt = match panel {
            Some(_) => Ok(text.trim().to_owned()),
            None => draft.attachments.prompt(&self.root, &text),
        };
        if let Err(e) = prompt.and_then(|prompt| term.read(cx).submit_claude(&prompt)) {
            self.status = e.to_string();
            cx.notify();
            return;
        }
        self.status.clear();
        draft.input.update(cx, |f, cx| f.set_value("", w, cx));
        if let Some(panel) = panel {
            draft.open(Some(panel));
            w.focus(&term.read(cx).focus);
        } else {
            draft.attachments.submitted();
            draft.started = Some(Instant::now());
            draft.waiting = true;
            w.focus(&draft.input.focus_handle(cx));
        }
        if let Some(list) = &chat.transcript.list {
            list.scroll_to(ListOffset {
                item_ix: list.item_count(),
                offset_in_item: px(0.),
            });
        }
        cx.notify();
    }

    pub(in crate::app) fn interrupt_prompt(&self, cx: &mut Cx) {
        if let Some(chat) = self
            .sessions
            .chats
            .iter()
            .find(|c| Some(c.info.id.as_str()) == self.visible_chat())
            && chat.busy()
            && chat.activity != Activity::Blocked
            && let Some(t) = &chat.terminal
        {
            t.read(cx).interrupt_claude();
        }
    }
}
