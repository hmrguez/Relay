use super::*;

impl Behavior {
    pub fn terminal_style(self) -> terminal::TerminalStyle {
        terminal::TerminalStyle {
            font_size: self.terminal_size.into(),
            line_height: (self.terminal_size + self.terminal_leading).into(),
            inactive_cursor: self.inactive_cursor,
        }
    }
}

impl Ide {
    pub(super) fn apply_agents(&mut self, cx: &mut Cx) {
        // Keep live terminals and session metadata intact for re-enabling.
        let prefs = cx.global::<Preferences>();
        let hidden = self
            .sessions
            .chats
            .iter()
            .filter(|chat| !prefs.agent_enabled(chat.info.agent))
            .map(|chat| chat.info.id.as_str())
            .collect::<HashSet<_>>();
        let visible =
            |page: &Page| !matches!(page, Page::Agent(id) if hidden.contains(id.as_str()));
        self.history.retain(|(page, _)| visible(page));
        self.forward.retain(|(page, _)| visible(page));
        if !visible(&self.page) {
            self.page = Page::Empty;
        }
        if self
            .sessions
            .last_agent
            .as_deref()
            .is_some_and(|id| hidden.contains(id))
        {
            self.sessions.last_agent = None;
            self.sessions.split = false;
            if self.zoom == Some(ui::layout::Area::Session) {
                self.zoom = None;
            }
        }
        self.scan_chats(cx);
    }

    pub(super) fn apply_behavior(&mut self, old: Behavior, w: &mut Window, cx: &mut Cx) {
        let new = cx.global::<Preferences>().behavior;
        if old == new {
            return;
        }
        #[cfg(target_os = "macos")]
        if old.automatic_updates != new.automatic_updates {
            unsafe { startup::relay_automatic_updates(new.automatic_updates) }
        }
        if old.soft_wrap != new.soft_wrap || old.line_numbers != new.line_numbers {
            for field in self
                .editor
                .buffers
                .values()
                .map(|b| &b.input)
                .chain([&self.console.sql, &self.options.color.sample])
            {
                field.update(cx, |input, cx| {
                    if old.line_numbers != new.line_numbers {
                        input.set_line_number(new.line_numbers, w, cx);
                    }
                    if old.soft_wrap != new.soft_wrap {
                        input.set_soft_wrap(new.soft_wrap, w, cx);
                    }
                });
            }
        }
        if old.show_git_folder != new.show_git_folder {
            self.files.motion = None;
            let previous = self.files.entries.get(self.files.index).map(|e| &e.0);
            let entries = self.project_tree(cx);
            self.files.index = entries
                .iter()
                .position(|e| Some(&e.0) == previous)
                .unwrap_or_default();
            self.files.entries = entries;
        }
        if old.page_size != new.page_size {
            self.console.page_size = new.page_size.into();
        }
        self.vcs.apply_defaults(old, new);
        cx.set_global(new.terminal_style());
        cx.refresh_windows();
    }
}
