use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::app) enum ClaudePanel {
    Terminal,
    Activity,
    Request,
    Model,
    Usage,
}

impl ClaudePanel {
    pub(in crate::app) fn button_label(self, chat: &Chat) -> &str {
        if self == Self::Model {
            return chat
                .composer
                .as_ref()
                .and_then(|draft| draft.screen.model.as_deref())
                .or_else(|| chat.transcript.model())
                .unwrap_or(self.title());
        }
        self.title()
    }

    pub(in crate::app) fn title(self) -> &'static str {
        match self {
            Self::Terminal => "Claude Code",
            Self::Activity => "Live activity",
            Self::Request => "Review request",
            Self::Model => "Model",
            Self::Usage => "Usage",
        }
    }

    pub(in crate::app) fn command(self) -> Option<&'static str> {
        match self {
            Self::Model => Some("/model"),
            Self::Usage => Some("/usage"),
            _ => None,
        }
    }

    pub(super) fn from_prompt(text: &str) -> Option<Self> {
        [Self::Model, Self::Usage]
            .into_iter()
            .find(|panel| panel.command() == Some(text.trim()))
    }
}

impl Ide {
    pub(in crate::app) fn live_panel(
        &mut self,
        panel: Option<ClaudePanel>,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        let Some(id) = self.visible_chat().map(str::to_owned) else {
            return;
        };
        let Some(chat) = self.sessions.chats.iter_mut().find(|c| c.info.id == id) else {
            return;
        };
        let busy = chat.busy() || chat.activity == terminal::Activity::Blocked;
        let (Some(draft), Some(term)) = (&mut chat.composer, &chat.terminal) else {
            return;
        };
        if let Some(command) = panel.and_then(ClaudePanel::command) {
            if busy || draft.panel.is_some() {
                return;
            }
            if let Err(e) = term.read(cx).submit_claude(command) {
                self.status = e.to_string();
                cx.notify();
                return;
            }
        } else if panel.is_none()
            && draft.panel.and_then(ClaudePanel::command).is_some()
            && !term.read(cx).claude_screen().ready
            && !busy
        {
            term.read(cx).interrupt_claude();
        }
        draft.open(panel);
        if let Some(focus) = self.session_focus(&id, cx) {
            w.focus(&focus);
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::ClaudePanel;
    #[test]
    fn only_complete_interactive_commands_open_a_control() {
        assert_eq!(
            ClaudePanel::from_prompt(" /model\n"),
            Some(ClaudePanel::Model)
        );
        assert_eq!(ClaudePanel::from_prompt("/usage"), Some(ClaudePanel::Usage));
        for text in ["/model opus", "/usage\nmore", "Explain /model"] {
            assert_eq!(ClaudePanel::from_prompt(text), None);
        }
    }
}
