use super::*;
impl Ide {
    pub(in crate::app::vcs) fn group_action(
        &mut self,
        action: Action,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        let prefs = cx.global::<Preferences>().behavior;
        let pull = self.panel == Panel::Pulls;
        let i = usize::from(pull);
        if !prefs.groups(pull)
            || (!pull && self.panel != Panel::Commit)
            || (pull
                && (self.vcs.pulls.browsing
                    || self.vcs.pulls.busy
                    || self.vcs.pulls.review.is_none()))
            || self.vcs.pulls.editor.is_some()
        {
            return;
        }
        self.vcs.queues[i].comparing = action == Action::Compare(true);
        if let Action::FileEdits(file) = action {
            let q = &mut self.vcs.queues[i];
            if !q.ready || q.stale || q.job.is_some() {
                return;
            }
            let Some(id) = q.outline.edits.iter().position(|e| e.file == file) else {
                return;
            };
            if !q.current.is_some_and(|id| q.outline.edits[id].file == file) {
                q.current = Some(id);
                q.anchor = None;
            }
            q.level = Level::File(file);
            return self.group_action(Action::Show(true), w, cx);
        }
        if let Action::Show(on) = action {
            if pull {
                self.vcs.pulls.tab = if on {
                    pulls::Tab::Groups
                } else {
                    pulls::Tab::Files
                };
                self.vcs.pulls.thread = None;
            }
            self.vcs.queues[i].active = on;
            if prefs.group_remember && self.settings.review_groups[i] != on {
                self.settings.review_groups[i] = on;
                self.persist()
            }
            if on {
                self.visit(Page::Review, cx);
                if self.vcs.queues[i].ready {
                    self.jump_group(i, true, cx);
                } else {
                    self.index_groups(i, cx);
                }
            } else if !pull && self.vcs.queues[i].stale && self.page == Page::Review {
                self.git_refresh(true, cx)
            }
            self.focus_page(w, cx);
            return;
        }
        if self.group_mode() != Some(i) {
            return;
        }
        let q = &mut self.vcs.queues[i];
        if action == Action::Refresh {
            if pull {
                pulls::Action::Refresh.perform(self, w, cx)
            } else {
                self.index_groups(i, cx);
                self.git_refresh(false, cx);
            }
            return;
        }
        if !q.ready || q.job.is_some() {
            return;
        }
        match action {
            Action::Compare(_) => (),
            Action::Check(id) => q.check(id),
            Action::ToggleCheck => {
                if let Some(id) = q.current {
                    q.check(id)
                }
            }
            Action::Select(id) if id < q.outline.edits.len() => {
                if matches!(
                    q.level,
                    Level::Overview | Level::Links(_) | Level::Search | Level::File(_)
                ) || matches!(q.level, Level::Group(n) if n != q.outline.owners[id])
                {
                    q.level = Level::Group(q.outline.owners[id]);
                }
                q.current = Some(id);
                q.anchor = None;
                self.jump_group(i, false, cx)
            }
            Action::Search => {
                let field = q.search.get_or_insert_with(|| {
                    let input =
                        cx.new(|cx| InputState::new(w, cx).placeholder("Symbol, file or reason"));
                    cx.subscribe(&input, move |v, field, event: &InputEvent, cx| {
                        let q = &mut v.vcs.queues[i];
                        if matches!(event, InputEvent::Change) && q.search.as_ref() == Some(&field)
                        {
                            q.query = field.read(cx).value().trim().to_lowercase();
                            q.scroll = Default::default();
                            cx.notify()
                        }
                    })
                    .detach();
                    input
                });
                q.level = Level::Search;
                q.scroll = Default::default();
                w.focus(&field.focus_handle(cx));
                return;
            }
            Action::Inspect
            | Action::Overview
            | Action::File
            | Action::Unchecked
            | Action::Related => {
                if let Some(id) = q.current {
                    q.level = match action {
                        Action::Related => Level::Links(id),
                        Action::File => Level::File(q.outline.edits[id].file),
                        Action::Unchecked => Level::Unchecked,
                        Action::Overview => Level::Overview,
                        _ => Level::Group(q.outline.owners[id]),
                    };
                    q.scroll = Default::default();
                    q.reveal();
                }
            }
            _ => return,
        }
        self.focus_page(w, cx);
    }
    pub(in crate::app::vcs) fn step_group(&mut self, i: usize, next: bool, cx: &mut Cx) {
        if i == 1 && self.vcs.pulls.busy {
            return;
        }
        let q = &mut self.vcs.queues[i];
        if q.job.is_some() {
            return;
        }
        let ids = q.ids();
        let pos = ids.iter().position(|id| Some(*id) == q.selected());
        let target = match (pos, next) {
            (Some(p), true) => ids.get(p + 1),
            (Some(p), false) => p.checked_sub(1).and_then(|p| ids.get(p)),
            (None, true) => ids.first(),
            (None, false) => ids.last(),
        };
        if let Some(&id) = target {
            q.comparing = false;
            q.current = Some(id);
            q.anchor = None;
            self.jump_group(i, false, cx)
        }
    }

    pub(in crate::app) fn group_key(
        &mut self,
        key: &Keystroke,
        w: &mut Window,
        cx: &mut Cx,
    ) -> bool {
        let Some(i) = self.group_mode() else {
            return false;
        };
        let prefs = cx.global::<Preferences>().behavior;
        let q = &self.vcs.queues[i];
        if q.level == Level::Search
            && !key.modifiers.modified()
            && q.search
                .as_ref()
                .is_some_and(|s| s.focus_handle(cx).is_focused(w))
        {
            let action = match key.key.as_str() {
                "enter" => q.ids().first().copied().map(Action::Select),
                "escape" => Some(Action::Overview),
                _ => return false,
            };
            if let Some(action) = action {
                self.act(IdeCommand::Git(GitAction::Guided(action)), w, cx)
            }
            return true;
        }
        if !prefs.groups(i == 1)
            || !prefs.group_keys
            || key.modifiers.modified()
            || self.page != Page::Review
            || !(self.workspace_focus.is_focused(w) || self.sidebar_focus.is_focused(w))
        {
            return false;
        }
        let action = match key.key.as_str() {
            "j" | "k" => GitAction::Next(key.key == "j"),
            "enter" => GitAction::Guided(Action::Inspect),
            "escape" if q.comparing => GitAction::Guided(Action::Compare(false)),
            "escape" => GitAction::Guided(if self.vcs.queues[i].level == Level::Overview {
                Action::Show(false)
            } else {
                Action::Overview
            }),
            _ => return false,
        };
        self.act(IdeCommand::Git(action), w, cx);
        true
    }

    pub(in crate::app) fn select_review_line(&mut self, left: bool, line: usize, cx: &mut Cx) {
        let Some(i) = self.group_mode() else { return };
        if self.active_groups().is_none() {
            return;
        }
        let q = &mut self.vcs.queues[i];
        let file = q.outline.edits[q.current.unwrap()].file;
        if let Some(id) = q
            .outline
            .edits
            .iter()
            .position(|e| e.file == file && e.spans[usize::from(!left)].lines.contains(&line))
        {
            q.current = Some(id);
            q.anchor = Some((left, line));
            if let Level::Group(_) = q.level {
                q.level = Level::Group(q.outline.owners[id])
            }
            q.reveal();
            self.vcs.finish_jump(Some(pulls::Target::Line(left, line)));
            cx.notify()
        }
    }
}
