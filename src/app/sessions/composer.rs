use super::*;
use terminal::{Activity, ClaudeScreen};

pub(in crate::app) struct Composer {
    pub(in crate::app) input: Field,
    pub(in crate::app) screen: ClaudeScreen,
    pub(in crate::app) started: Option<Instant>,
    pub(in crate::app) panel: Option<&'static str>,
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
            screen: Default::default(),
            started: None,
            panel: None,
            waiting: false,
            elapsed: 0,
        }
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
        let screen = term.claude_screen();
        let elapsed = draft.started.map_or(0, |time| time.elapsed().as_secs());
        if draft.waiting && elapsed >= 3 {
            draft.waiting = false;
            draft.started = None;
        }
        if draft.panel == Some("Review request") && chat.activity != Activity::Blocked {
            draft.panel = None;
            if term.focus.is_focused(w) {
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
        let prompt = draft.input.read(cx).value();
        if prompt.trim().is_empty() {
            return;
        }
        let term = chat.terminal.as_ref().unwrap().read(cx);
        if let Err(e) = term.submit_claude(&prompt) {
            self.status = e.to_string();
            cx.notify();
            return;
        }
        self.status.clear();
        draft.started = Some(Instant::now());
        draft.waiting = true;
        draft.input.update(cx, |f, cx| f.set_value("", w, cx));
        w.focus(&draft.input.focus_handle(cx));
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

    pub(in crate::app) fn live_panel(
        &mut self,
        title: Option<&'static str>,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        let Some(id) = self.visible_chat().map(str::to_owned) else {
            return;
        };
        let Some(chat) = self.sessions.chats.iter_mut().find(|c| c.info.id == id) else {
            return;
        };
        if let Some(draft) = &mut chat.composer {
            draft.panel = title;
            if let Some(focus) = self.session_focus(&id, cx) {
                w.focus(&focus);
            }
            cx.notify();
        }
    }
}
